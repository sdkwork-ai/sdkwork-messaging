//! axum router and handlers for the messaging backend API.

use std::sync::Arc;

use axum::extract::{FromRequestParts, Path, Query, State};
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use sdkwork_utils_rust::uuid;
use sdkwork_web_core::WebRequestContext;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::ports::{
    CreateEmailAccountCommand, CreateEmailSenderCommand, CreateNotificationCommand,
    CreateSmsAccountCommand, CreateSmsSignatureCommand, CreateTemplateCommand, MessagingAdminStore,
    MessagingAdminSubject, PublishAnnouncementCommand, SendOutboundMessageCommand,
    SendPushMessageCommand, SendRecordFilter, StoreError, SyncTemplateProvidersCommand,
    UpdateEmailAccountCommand, UpdateEmailSendRuleCommand, UpdateEmailSenderCommand,
    UpdateSmsAccountCommand, UpdateSmsSendRuleCommand, UpdateSmsSignatureCommand,
    UpdateTemplateCommand, UpdateTemplateProviderCommand, UpdateVerificationPolicyCommand,
};

#[derive(Clone)]
pub struct MessagingRouterState {
    pub store: Arc<dyn MessagingAdminStore + Send + Sync>,
    pub push: Option<Arc<sdkwork_messaging_push_service::PushService>>,
}

// ------------------------------------------------------------------ subjects

impl<S: Send + Sync> FromRequestParts<S> for MessagingAdminSubject {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let context = parts.extensions.get::<WebRequestContext>().ok_or_else(|| {
            problem_response(
                StatusCode::UNAUTHORIZED,
                "Unauthorized",
                "authenticated request context is required",
            )
        })?;
        let tenant_id = context
            .tenant_id()
            .ok_or_else(|| {
                problem_response(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized",
                    "authenticated request context is missing tenant scope",
                )
            })?
            .parse::<i64>()
            .map_err(|_| {
                problem_response(
                    StatusCode::UNAUTHORIZED,
                    "Unauthorized",
                    "tenant scope is not numeric",
                )
            })?;
        // Canonical numeric organization scope: string-plane enterprise
        // ids project deterministically instead of collapsing to 0.
        let organization_id = sdkwork_utils_rust::organization_scope_id(context.organization_id())
            .and_then(|value| i64::try_from(value).ok())
            .unwrap_or(0);
        let operator_id = context
            .user_id()
            .and_then(|value| value.parse::<i64>().ok());
        Ok(MessagingAdminSubject {
            tenant_id,
            organization_id,
            operator_id,
        })
    }
}

// ------------------------------------------------------------------ envelope

pub fn success_response(status: StatusCode, data: Value) -> Response {
    let mut response = Json(json!({
        "code": 0,
        "data": data,
        "traceId": uuid(),
    }))
    .into_response();
    *response.status_mut() = status;
    response
}

/// Numeric platform error code (API_SPEC §15.3) for a problem status.
fn problem_code(status: StatusCode) -> i64 {
    match status.as_u16() {
        400 => 40003,
        401 => 40101,
        403 => 40301,
        404 => 40401,
        409 => 40901,
        429 => 42901,
        _ => 50001,
    }
}

pub fn problem_response(status: StatusCode, title: &str, detail: impl Into<String>) -> Response {
    let mut response = Json(json!({
        "type": "about:blank",
        "title": title,
        "status": status.as_u16(),
        "code": problem_code(status),
        "detail": detail.into(),
        "traceId": uuid(),
    }))
    .into_response();
    *response.status_mut() = status;
    response.headers_mut().insert(
        axum::http::header::CONTENT_TYPE,
        axum::http::HeaderValue::from_static("application/problem+json"),
    );
    response
}

fn page_info(page: i64, page_size: i64, total_items: i64) -> Value {
    let total_pages = if total_items == 0 {
        0
    } else {
        (total_items + page_size - 1) / page_size
    };
    json!({
        "mode": "offset",
        "page": page,
        "pageSize": page_size,
        "totalItems": total_items.to_string(),
        "totalPages": total_pages,
        "nextCursor": null,
        "hasMore": page < total_pages,
    })
}

fn resource_response(status: StatusCode, item: Value) -> Response {
    success_response(status, json!({ "item": item, "requestId": uuid() }))
}

fn list_response(items: Vec<Value>, page: i64, page_size: i64, total_items: i64) -> Response {
    success_response(
        StatusCode::OK,
        json!({
            "items": items,
            "pageInfo": page_info(page, page_size, total_items),
        }),
    )
}

fn store_error_response(error: StoreError) -> Response {
    match error {
        StoreError::NotFound(detail) => {
            problem_response(StatusCode::NOT_FOUND, "Not Found", detail)
        }
        StoreError::Conflict(detail) => problem_response(StatusCode::CONFLICT, "Conflict", detail),
        StoreError::Invalid(detail) => {
            problem_response(StatusCode::BAD_REQUEST, "Bad Request", detail)
        }
        StoreError::Unavailable(detail) => problem_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal Server Error",
            detail,
        ),
    }
}

// Axum handler helpers return `Result<_, Response>` so handlers can bubble a
// rendered problem response; `Response` is internally boxed, so the large-err
// lint is a false cost signal here.
#[allow(clippy::result_large_err)]
fn idempotency_key(headers: &axum::http::HeaderMap) -> Result<String, Response> {
    match headers.get("Idempotency-Key") {
        Some(value) => {
            let value = value.to_str().map_err(|_| {
                problem_response(
                    StatusCode::BAD_REQUEST,
                    "Bad Request",
                    "Idempotency-Key must be a valid header value",
                )
            })?;
            if value.len() < 8 || value.len() > 256 {
                return Err(problem_response(
                    StatusCode::BAD_REQUEST,
                    "Bad Request",
                    "Idempotency-Key must be between 8 and 256 characters",
                ));
            }
            Ok(value.to_owned())
        }
        None => Err(problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "Idempotency-Key header is required for this operation",
        )),
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct PageQuery {
    page: Option<i64>,
    page_size: Option<i64>,
}

/// §16.2: reject out-of-range pagination input with 40003 instead of
/// silently clamping; pre-launch authorities also reject unknown aliases
/// via `deny_unknown_fields`.
#[allow(clippy::result_large_err)]
fn page_bounds(query: &PageQuery) -> Result<(i64, i64), Response> {
    let page = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);
    if page < 1 {
        return Err(problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "page must be at least 1",
        ));
    }
    if !(1..=200).contains(&page_size) {
        return Err(problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "page_size must be between 1 and 200",
        ));
    }
    Ok((page, page_size))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TemplateListQuery {
    channel: Option<String>,
    status: Option<String>,
    q: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

// -------------------------------------------------------------------- router

pub fn admin_messaging_router_with_store(
    store: Arc<dyn MessagingAdminStore + Send + Sync>,
) -> Router {
    build_admin_router(store, None)
}

/// Builds the backend router with the cloud push service mounted.
pub fn admin_messaging_router_with_store_and_push(
    store: Arc<dyn MessagingAdminStore + Send + Sync>,
    push: Arc<sdkwork_messaging_push_service::PushService>,
) -> Router {
    build_admin_router(store, Some(push))
}

fn build_admin_router(
    store: Arc<dyn MessagingAdminStore + Send + Sync>,
    push: Option<Arc<sdkwork_messaging_push_service::PushService>>,
) -> Router {
    let router = Router::new()
        .route(
            "/backend/v3/api/messaging/notifications",
            get(list_notifications).post(create_notification),
        )
        .route(
            "/backend/v3/api/messaging/announcements",
            get(list_announcements).post(publish_announcement),
        )
        .route(
            "/backend/v3/api/messaging/push_messages",
            get(list_push_messages).post(send_push_message),
        )
        .route(
            "/backend/v3/api/messaging/outbound_messages",
            get(list_outbound_messages).post(send_outbound_message),
        )
        .route(
            "/backend/v3/api/messaging/email/send_records",
            get(list_email_send_records),
        )
        .route(
            "/backend/v3/api/messaging/email/send_records/{recordId}",
            get(retrieve_email_send_record),
        )
        .route(
            "/backend/v3/api/messaging/email/send_records/{recordId}/resend",
            post(redispatch_email_send_record),
        )
        .route(
            "/backend/v3/api/messaging/sms/send_records",
            get(list_sms_send_records),
        )
        .route(
            "/backend/v3/api/messaging/sms/send_records/{recordId}",
            get(retrieve_sms_send_record),
        )
        .route(
            "/backend/v3/api/messaging/sms/send_records/{recordId}/resend",
            post(redispatch_sms_send_record),
        )
        .route(
            "/backend/v3/api/messaging/dashboard",
            get(notification_dashboard),
        )
        .route(
            "/backend/v3/api/messaging/verification_policies",
            get(list_verification_policies),
        )
        .route(
            "/backend/v3/api/messaging/verification_policies/{policyId}",
            put(update_verification_policy),
        )
        .route(
            "/backend/v3/api/messaging/email/accounts",
            get(list_email_accounts).post(create_email_account),
        )
        .route(
            "/backend/v3/api/messaging/email/accounts/{accountId}",
            get(retrieve_email_account)
                .put(update_email_account)
                .delete(delete_email_account),
        )
        .route(
            "/backend/v3/api/messaging/email/providers/{provider}/initialize",
            post(initialize_email_provider),
        )
        .route(
            "/backend/v3/api/messaging/email/senders",
            get(list_email_senders).post(create_email_sender),
        )
        .route(
            "/backend/v3/api/messaging/email/senders/{senderId}",
            get(retrieve_email_sender)
                .put(update_email_sender)
                .delete(delete_email_sender),
        )
        .route(
            "/backend/v3/api/messaging/email/send_rules",
            get(list_email_send_rules),
        )
        .route(
            "/backend/v3/api/messaging/email/send_rules/{scenario}",
            put(update_email_send_rule),
        )
        .route(
            "/backend/v3/api/messaging/sms/accounts",
            get(list_sms_accounts).post(create_sms_account),
        )
        .route(
            "/backend/v3/api/messaging/sms/accounts/{accountId}",
            get(retrieve_sms_account)
                .put(update_sms_account)
                .delete(delete_sms_account),
        )
        .route(
            "/backend/v3/api/messaging/sms/providers/{provider}/initialize",
            post(initialize_sms_provider),
        )
        .route(
            "/backend/v3/api/messaging/sms/signatures",
            get(list_sms_signatures).post(create_sms_signature),
        )
        .route(
            "/backend/v3/api/messaging/sms/signatures/{signatureId}",
            get(retrieve_sms_signature)
                .put(update_sms_signature)
                .delete(delete_sms_signature),
        )
        .route(
            "/backend/v3/api/messaging/sms/send_rules",
            get(list_sms_send_rules),
        )
        .route(
            "/backend/v3/api/messaging/sms/send_rules/{scenario}",
            put(update_sms_send_rule),
        )
        .route(
            "/backend/v3/api/messaging/templates",
            get(list_templates).post(create_template),
        )
        .route(
            "/backend/v3/api/messaging/templates/{templateId}",
            get(retrieve_template)
                .put(update_template)
                .delete(delete_template),
        )
        .route(
            "/backend/v3/api/messaging/templates/{templateId}/providers",
            get(list_template_providers),
        )
        .route(
            "/backend/v3/api/messaging/templates/{templateId}/providers/sync",
            post(sync_template_providers),
        )
        .route(
            "/backend/v3/api/messaging/templates/{templateId}/providers/{provider}",
            put(update_template_provider),
        );
    let router = crate::push_routes::mount_push_routes(router);
    router.with_state(MessagingRouterState { store, push })
}

#[allow(clippy::result_large_err)]
async fn parse_body<T: for<'de> Deserialize<'de>>(body: axum::body::Bytes) -> Result<T, Response> {
    serde_json::from_slice(&body).map_err(|error| {
        problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            format!("invalid request body: {error}"),
        )
    })
}

// ------------------------------------------------------------ notifications

async fn list_notifications(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<PageQuery>,
) -> Response {
    let (page, page_size) = match page_bounds(&query) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    match state
        .store
        .list_notifications(&subject, page, page_size)
        .await
    {
        Ok(result) => {
            let items = result
                .items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(items, result.page, result.page_size, result.total_items)
        }
        Err(error) => store_error_response(error),
    }
}

async fn create_notification(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: CreateNotificationCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    match state
        .store
        .create_notification(&subject, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::CREATED, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize notification",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

// ------------------------------------------------------------ announcements

async fn list_announcements(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<PageQuery>,
) -> Response {
    let (page, page_size) = match page_bounds(&query) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    match state
        .store
        .list_announcements(&subject, page, page_size)
        .await
    {
        Ok(result) => {
            let items = result
                .items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(items, result.page, result.page_size, result.total_items)
        }
        Err(error) => store_error_response(error),
    }
}

async fn publish_announcement(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: PublishAnnouncementCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    if command.audiences.is_empty() {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "audiences must not be empty",
        );
    }
    for audience in &command.audiences {
        if let Err(error) = crate::ports::parse_audience_kind(&audience.kind) {
            return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
        }
    }
    if let Err(error) = crate::ports::parse_announcement_severity(command.severity.as_deref()) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .publish_announcement(&subject, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::CREATED, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize announcement",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

// ------------------------------------------------------------- push messages

async fn list_push_messages(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<PageQuery>,
) -> Response {
    let (page, page_size) = match page_bounds(&query) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    match state
        .store
        .list_push_messages(&subject, page, page_size)
        .await
    {
        Ok(result) => {
            let items = result
                .items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(items, result.page, result.page_size, result.total_items)
        }
        Err(error) => store_error_response(error),
    }
}

async fn send_push_message(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: SendPushMessageCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    match state
        .store
        .send_push_message(&subject, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::CREATED, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize push message",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

// ---------------------------------------------------------- outbound messages

async fn list_outbound_messages(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<PageQuery>,
) -> Response {
    let (page, page_size) = match page_bounds(&query) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    match state
        .store
        .list_outbound_messages(&subject, page, page_size)
        .await
    {
        Ok(result) => {
            let items = result
                .items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(items, result.page, result.page_size, result.total_items)
        }
        Err(error) => store_error_response(error),
    }
}

async fn send_outbound_message(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: SendOutboundMessageCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_channel(&command.channel) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .send_outbound_message(&subject, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::CREATED, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize outbound message",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

// ------------------------------------------------------------- send records

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SendRecordListQuery {
    status: Option<String>,
    q: Option<String>,
    from: Option<String>,
    to: Option<String>,
    page: Option<String>,
    page_size: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DashboardQuery {
    range: Option<String>,
}

/// Parses an optional integer query value. Typed extraction would turn a
/// malformed value into axum's plain-text rejection before the handler can
/// produce a `ProblemDetail`; parsing here keeps every 400 on the API contract.
#[allow(clippy::result_large_err)]
fn parse_query_i64(raw: Option<&str>, field: &str) -> Result<Option<i64>, Response> {
    let Some(raw) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    raw.parse::<i64>().map(Some).map_err(|_| {
        problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            format!("{field} must be an integer"),
        )
    })
}

/// Parses a list filter date bound. Accepts RFC3339 timestamps and bare
/// `YYYY-MM-DD` dates; a bare `to` date covers the whole day (exclusive next
/// midnight).
#[allow(clippy::result_large_err)]
fn parse_date_bound(
    raw: Option<&str>,
    field: &str,
    end_exclusive: bool,
) -> Result<Option<chrono::DateTime<chrono::Utc>>, Response> {
    let Some(raw) = raw.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if let Ok(value) = chrono::DateTime::parse_from_rfc3339(raw) {
        return Ok(Some(value.with_timezone(&chrono::Utc)));
    }
    let date = chrono::NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| {
        problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            format!("{field} must be an RFC3339 timestamp or YYYY-MM-DD date"),
        )
    })?;
    let date = if end_exclusive {
        date.checked_add_signed(chrono::Duration::days(1))
            .ok_or_else(|| {
                problem_response(
                    StatusCode::BAD_REQUEST,
                    "Bad Request",
                    format!("{field} is out of range"),
                )
            })?
    } else {
        date
    };
    let naive = date.and_hms_opt(0, 0, 0).ok_or_else(|| {
        problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            format!("{field} is out of range"),
        )
    })?;
    Ok(Some(
        chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(naive, chrono::Utc),
    ))
}

#[allow(clippy::result_large_err)]
async fn send_records_response(
    state: &MessagingRouterState,
    subject: &MessagingAdminSubject,
    channel: &'static str,
    query: SendRecordListQuery,
) -> Response {
    let page = match parse_query_i64(query.page.as_deref(), "page") {
        Ok(value) => value,
        Err(response) => return response,
    };
    let page_size = match parse_query_i64(query.page_size.as_deref(), "page_size") {
        Ok(value) => value,
        Err(response) => return response,
    };
    let (page, page_size) = match page_bounds(&PageQuery { page, page_size }) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    let from = match parse_date_bound(query.from.as_deref(), "from", false) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let to = match parse_date_bound(query.to.as_deref(), "to", true) {
        Ok(value) => value,
        Err(response) => return response,
    };
    if let (Some(from), Some(to)) = (from, to) {
        if from >= to {
            return problem_response(
                StatusCode::BAD_REQUEST,
                "Bad Request",
                "from must be earlier than to",
            );
        }
    }
    let filter = SendRecordFilter {
        status: query.status,
        q: query.q,
        from,
        to,
        page,
        page_size,
    };
    match state
        .store
        .list_send_records(subject, channel, &filter)
        .await
    {
        Ok(result) => {
            let items = result
                .items
                .into_iter()
                .filter_map(|item| serde_json::to_value(item).ok())
                .collect();
            list_response(items, result.page, result.page_size, result.total_items)
        }
        Err(error) => store_error_response(error),
    }
}

#[allow(clippy::result_large_err)]
async fn send_record_detail_response(
    state: &MessagingRouterState,
    subject: &MessagingAdminSubject,
    channel: &'static str,
    record_id: String,
) -> Response {
    let record_id = match record_id.trim().parse::<i64>() {
        Ok(value) if value > 0 => value,
        _ => {
            return problem_response(
                StatusCode::BAD_REQUEST,
                "Bad Request",
                "recordId must be a positive numeric id",
            );
        }
    };
    match state
        .store
        .retrieve_send_record(subject, channel, record_id)
        .await
    {
        Ok(detail) => match serde_json::to_value(detail) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize send record",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn list_email_send_records(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<SendRecordListQuery>,
) -> Response {
    send_records_response(&state, &subject, "email", query).await
}

async fn list_sms_send_records(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<SendRecordListQuery>,
) -> Response {
    send_records_response(&state, &subject, "sms", query).await
}

async fn retrieve_email_send_record(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(record_id): Path<String>,
) -> Response {
    send_record_detail_response(&state, &subject, "email", record_id).await
}

async fn retrieve_sms_send_record(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(record_id): Path<String>,
) -> Response {
    send_record_detail_response(&state, &subject, "sms", record_id).await
}

async fn redispatch_send_record_response(
    state: &MessagingRouterState,
    subject: &MessagingAdminSubject,
    headers: &axum::http::HeaderMap,
    channel: &str,
    record_id: String,
) -> Response {
    if let Err(response) = idempotency_key(headers) {
        return response;
    }
    let record_id = match record_id.trim().parse::<i64>() {
        Ok(value) if value > 0 => value,
        _ => {
            return problem_response(
                StatusCode::BAD_REQUEST,
                "Bad Request",
                "recordId must be a positive numeric id",
            );
        }
    };
    match state
        .store
        .redispatch_send_record(subject, channel, record_id)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize redispatch result",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn redispatch_email_send_record(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    headers: axum::http::HeaderMap,
    Path(record_id): Path<String>,
) -> Response {
    redispatch_send_record_response(&state, &subject, &headers, "email", record_id).await
}

async fn redispatch_sms_send_record(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    headers: axum::http::HeaderMap,
    Path(record_id): Path<String>,
) -> Response {
    redispatch_send_record_response(&state, &subject, &headers, "sms", record_id).await
}

// --------------------------------------------------------------- dashboard

async fn notification_dashboard(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<DashboardQuery>,
) -> Response {
    let range = match parse_query_i64(query.range.as_deref(), "range") {
        Ok(Some(value)) => value,
        Ok(None) => 30,
        Err(response) => return response,
    };
    if !(1..=365).contains(&range) {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "range must be between 1 and 365 days",
        );
    }
    match state
        .store
        .notification_dashboard(&subject, range, chrono::Utc::now())
        .await
    {
        Ok(summary) => match serde_json::to_value(summary) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize notification dashboard",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

// --------------------------------------------------------- verification policy

async fn list_verification_policies(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<PageQuery>,
) -> Response {
    let (page, page_size) = match page_bounds(&query) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    match state
        .store
        .list_verification_policies(&subject, page, page_size)
        .await
    {
        Ok(result) => {
            let items = result
                .items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(items, result.page, result.page_size, result.total_items)
        }
        Err(error) => store_error_response(error),
    }
}

async fn update_verification_policy(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(policy_id): Path<i64>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: UpdateVerificationPolicyCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    match state
        .store
        .update_verification_policy(&subject, policy_id, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize verification policy",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

// -------------------------------------------------------------- email accounts

async fn list_email_accounts(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<PageQuery>,
) -> Response {
    let (page, page_size) = match page_bounds(&query) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    match state
        .store
        .list_email_accounts(&subject, page, page_size)
        .await
    {
        Ok(result) => {
            let items = result
                .items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(items, result.page, result.page_size, result.total_items)
        }
        Err(error) => store_error_response(error),
    }
}

async fn create_email_account(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: CreateEmailAccountCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_email_provider(&command.provider) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .create_email_account(&subject, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::CREATED, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize email account",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn retrieve_email_account(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(account_id): Path<i64>,
) -> Response {
    match state
        .store
        .retrieve_email_account(&subject, account_id)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize email account",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn update_email_account(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(account_id): Path<i64>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: UpdateEmailAccountCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_email_provider(&command.provider) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .update_email_account(&subject, account_id, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize email account",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn delete_email_account(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(account_id): Path<i64>,
    headers: axum::http::HeaderMap,
    _body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    match state
        .store
        .delete_email_account(&subject, account_id, &idempotency_key)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => store_error_response(error),
    }
}

// --------------------------------------------------------- email initialize

/// Idempotently initializes one email provider's console configuration:
/// account preset, sender identity, and scenario routing steps. Missing config
/// keys are merged; existing values and credentials are preserved.
async fn initialize_email_provider(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(provider): Path<String>,
    headers: axum::http::HeaderMap,
    _body: axum::body::Bytes,
) -> Response {
    let _idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_email_provider(&provider) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .initialize_email_provider(&subject, &provider)
        .await
    {
        Ok(result) => resource_response(
            StatusCode::OK,
            json!({
                "accepted": true,
                "resourceId": result.account_id.to_string(),
                "status": if result.created_account { "created" } else { "initialized" },
                "identityId": result.identity_id.to_string(),
                "rulesEnsured": result.rules_ensured,
            }),
        ),
        Err(error) => store_error_response(error),
    }
}

// --------------------------------------------------------------- email senders

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EmailSenderListQuery {
    account_id: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

async fn list_email_senders(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<EmailSenderListQuery>,
) -> Response {
    let (page, page_size) = match page_bounds(&PageQuery {
        page: query.page,
        page_size: query.page_size,
    }) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    let account_id = match query.account_id.as_deref() {
        Some(raw) => match raw.parse::<i64>() {
            Ok(value) if value > 0 => Some(value),
            _ => {
                return problem_response(
                    StatusCode::BAD_REQUEST,
                    "Bad Request",
                    "accountId must be a positive numeric id",
                );
            }
        },
        None => None,
    };
    match state
        .store
        .list_email_senders(&subject, account_id, page, page_size)
        .await
    {
        Ok(result) => {
            let items = result
                .items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(items, result.page, result.page_size, result.total_items)
        }
        Err(error) => store_error_response(error),
    }
}

async fn create_email_sender(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: CreateEmailSenderCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_email_address(&command.from_address) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .create_email_sender(&subject, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::CREATED, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize email sender",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn retrieve_email_sender(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(sender_id): Path<i64>,
) -> Response {
    match state.store.retrieve_email_sender(&subject, sender_id).await {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize email sender",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn update_email_sender(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(sender_id): Path<i64>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: UpdateEmailSenderCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_email_address(&command.from_address) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .update_email_sender(&subject, sender_id, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize email sender",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn delete_email_sender(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(sender_id): Path<i64>,
    headers: axum::http::HeaderMap,
    _body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    match state
        .store
        .delete_email_sender(&subject, sender_id, &idempotency_key)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => store_error_response(error),
    }
}

// ------------------------------------------------------------- email send rules

async fn list_email_send_rules(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
) -> Response {
    match state.store.list_email_send_rules(&subject).await {
        Ok(items) => {
            let total = items.len() as i64;
            let values = items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(values, 1, 20, total)
        }
        Err(error) => store_error_response(error),
    }
}

async fn update_email_send_rule(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(scenario): Path<String>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_send_rule_scenario(&scenario) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    let command: UpdateEmailSendRuleCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    match state
        .store
        .update_email_send_rule(&subject, &scenario, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize email send rule",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

// ---------------------------------------------------------------- sms accounts

async fn list_sms_accounts(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<PageQuery>,
) -> Response {
    let (page, page_size) = match page_bounds(&query) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    match state
        .store
        .list_sms_accounts(&subject, page, page_size)
        .await
    {
        Ok(result) => {
            let items = result
                .items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(items, result.page, result.page_size, result.total_items)
        }
        Err(error) => store_error_response(error),
    }
}

async fn create_sms_account(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: CreateSmsAccountCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_sms_provider(&command.provider) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .create_sms_account(&subject, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::CREATED, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize sms account",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn retrieve_sms_account(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(account_id): Path<i64>,
) -> Response {
    match state.store.retrieve_sms_account(&subject, account_id).await {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize sms account",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn update_sms_account(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(account_id): Path<i64>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: UpdateSmsAccountCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_sms_provider(&command.provider) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .update_sms_account(&subject, account_id, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize sms account",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn delete_sms_account(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(account_id): Path<i64>,
    headers: axum::http::HeaderMap,
    _body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    match state
        .store
        .delete_sms_account(&subject, account_id, &idempotency_key)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => store_error_response(error),
    }
}

// ------------------------------------------------------------ sms initialize

/// Idempotently initializes one SMS provider's console configuration:
/// account preset, signature identity, and scenario routing steps. Missing
/// config keys are merged; existing values and credentials are preserved.
async fn initialize_sms_provider(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(provider): Path<String>,
    headers: axum::http::HeaderMap,
    _body: axum::body::Bytes,
) -> Response {
    let _idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_sms_provider(&provider) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .initialize_sms_provider(&subject, &provider)
        .await
    {
        Ok(result) => resource_response(
            StatusCode::OK,
            json!({
                "accepted": true,
                "resourceId": result.account_id.to_string(),
                "status": if result.created_account { "created" } else { "initialized" },
                "identityId": result.identity_id.to_string(),
                "rulesEnsured": result.rules_ensured,
            }),
        ),
        Err(error) => store_error_response(error),
    }
}

// -------------------------------------------------------------- sms signatures

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SmsSignatureListQuery {
    account_id: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

async fn list_sms_signatures(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<SmsSignatureListQuery>,
) -> Response {
    let (page, page_size) = match page_bounds(&PageQuery {
        page: query.page,
        page_size: query.page_size,
    }) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    let account_id = match query.account_id.as_deref() {
        Some(raw) => match raw.parse::<i64>() {
            Ok(value) if value > 0 => Some(value),
            _ => {
                return problem_response(
                    StatusCode::BAD_REQUEST,
                    "Bad Request",
                    "accountId must be a positive numeric id",
                );
            }
        },
        None => None,
    };
    match state
        .store
        .list_sms_signatures(&subject, account_id, page, page_size)
        .await
    {
        Ok(result) => {
            let items = result
                .items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(items, result.page, result.page_size, result.total_items)
        }
        Err(error) => store_error_response(error),
    }
}

async fn create_sms_signature(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: CreateSmsSignatureCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_sms_sign_name(&command.sign_name) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .create_sms_signature(&subject, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::CREATED, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize sms signature",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn retrieve_sms_signature(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(signature_id): Path<i64>,
) -> Response {
    match state
        .store
        .retrieve_sms_signature(&subject, signature_id)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize sms signature",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn update_sms_signature(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(signature_id): Path<i64>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: UpdateSmsSignatureCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_sms_sign_name(&command.sign_name) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .update_sms_signature(&subject, signature_id, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize sms signature",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn delete_sms_signature(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(signature_id): Path<i64>,
    headers: axum::http::HeaderMap,
    _body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    match state
        .store
        .delete_sms_signature(&subject, signature_id, &idempotency_key)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => store_error_response(error),
    }
}

// ------------------------------------------------------------- sms send rules

async fn list_sms_send_rules(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
) -> Response {
    match state.store.list_sms_send_rules(&subject).await {
        Ok(items) => {
            let total = items.len() as i64;
            let values = items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(values, 1, 20, total)
        }
        Err(error) => store_error_response(error),
    }
}

async fn update_sms_send_rule(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(scenario): Path<String>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_send_rule_scenario(&scenario) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    let command: UpdateSmsSendRuleCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    match state
        .store
        .update_sms_send_rule(&subject, &scenario, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize sms send rule",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

// ------------------------------------------------------------------ templates

async fn list_templates(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Query(query): Query<TemplateListQuery>,
) -> Response {
    let (page, page_size) = match page_bounds(&PageQuery {
        page: query.page,
        page_size: query.page_size,
    }) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    match state
        .store
        .list_templates(
            &subject,
            query.channel.as_deref(),
            query.status.as_deref(),
            query.q.as_deref(),
            page,
            page_size,
        )
        .await
    {
        Ok(result) => {
            let items = result
                .items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(items, result.page, result.page_size, result.total_items)
        }
        Err(error) => store_error_response(error),
    }
}

async fn create_template(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: CreateTemplateCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    if let Err(error) = crate::ports::parse_channel(&command.channel) {
        return problem_response(StatusCode::BAD_REQUEST, "Bad Request", error);
    }
    match state
        .store
        .create_template(&subject, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::CREATED, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize template",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn retrieve_template(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(template_id): Path<i64>,
) -> Response {
    match state.store.retrieve_template(&subject, template_id).await {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize template",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn update_template(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(template_id): Path<i64>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: UpdateTemplateCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    match state
        .store
        .update_template(&subject, template_id, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize template",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn delete_template(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(template_id): Path<i64>,
    headers: axum::http::HeaderMap,
    _body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    match state
        .store
        .delete_template(&subject, template_id, &idempotency_key)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => store_error_response(error),
    }
}

async fn list_template_providers(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(template_id): Path<i64>,
) -> Response {
    match state
        .store
        .list_template_providers(&subject, template_id)
        .await
    {
        Ok(items) => {
            let total = items.len() as i64;
            let values = items
                .into_iter()
                .map(|item| serde_json::to_value(item).unwrap_or(Value::Null))
                .collect();
            list_response(values, 1, if total == 0 { 20 } else { total }, total)
        }
        Err(error) => store_error_response(error),
    }
}

async fn sync_template_providers(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path(template_id): Path<i64>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: SyncTemplateProvidersCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    match state
        .store
        .sync_template_providers(&subject, template_id, &command, &idempotency_key)
        .await
    {
        Ok(result) => match serde_json::to_value(result) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize template provider sync result",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

async fn update_template_provider(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    Path((template_id, provider)): Path<(i64, String)>,
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let idempotency_key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command: UpdateTemplateProviderCommand = match parse_body(body).await {
        Ok(command) => command,
        Err(response) => return response,
    };
    match state
        .store
        .update_template_provider(&subject, template_id, &provider, &command, &idempotency_key)
        .await
    {
        Ok(item) => match serde_json::to_value(item) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize template provider binding",
            ),
        },
        Err(error) => store_error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_bounds_accept_dates_and_rfc3339() {
        let from = parse_date_bound(Some("2026-11-16"), "from", false)
            .expect("date-only from")
            .expect("from value");
        assert_eq!(from.to_rfc3339(), "2026-11-16T00:00:00+00:00");

        let to = parse_date_bound(Some("2026-11-16"), "to", true)
            .expect("date-only to")
            .expect("to value");
        assert_eq!(to.to_rfc3339(), "2026-11-17T00:00:00+00:00");

        let instant = parse_date_bound(Some("2026-11-16T08:30:00+08:00"), "from", false)
            .expect("rfc3339 from")
            .expect("from value");
        assert_eq!(instant.to_rfc3339(), "2026-11-16T00:30:00+00:00");
    }

    #[test]
    fn date_bounds_reject_invalid_and_overflowing_values() {
        assert!(parse_date_bound(Some("not-a-date"), "from", false).is_err());
        assert!(parse_date_bound(Some("2026-13-01"), "from", false).is_err());
        // chrono's date range is wide enough for a 9999 year; the checked add
        // still guards the true boundary instead of panicking.
        assert!(parse_date_bound(Some("9999-12-31"), "to", true).is_ok());
        assert!(parse_date_bound(Some("   "), "from", false)
            .expect("blank is ignored")
            .is_none());
    }
}
