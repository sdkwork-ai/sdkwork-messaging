//! Backend console routes for the cloud push bounded context.
//!
//! Routes live under `/backend/v3/api/messaging/push/**` and are mounted with
//! the existing authenticated messaging backend router.

#![allow(clippy::result_large_err)]

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};
use sdkwork_messaging_push_service::domain::{
    CreateApplicationCommand, CreateCredentialCommand, CreateProviderAccountCommand,
    CreateTemplateCommand, EndpointFilter, MessageFilter, PushAdminSubject, PushScope,
    SendMessageCommand, UpdateApplicationCommand, UpdateEnvironmentCommand,
    UpdateProviderAccountCommand, UpdateTemplateCommand,
};
use sdkwork_messaging_push_service::{PushError, PushErrorKind};
use sdkwork_utils_rust::uuid;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::ports::MessagingAdminSubject;
use crate::routes::{problem_response, success_response, MessagingRouterState};

pub fn mount_push_routes(router: Router<MessagingRouterState>) -> Router<MessagingRouterState> {
    router
        .route(
            "/backend/v3/api/messaging/push/providers",
            get(list_provider_catalog),
        )
        .route(
            "/backend/v3/api/messaging/push/applications",
            get(list_applications).post(create_application),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}",
            get(get_application).patch(update_application),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments",
            get(list_environments),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}",
            patch(update_environment),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials",
            get(list_credentials).post(create_credential),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/revoke",
            post(revoke_credential),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/rotate",
            post(rotate_credential),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/providers",
            get(list_provider_accounts).post(create_provider_account),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/providers/{providerAccountId}",
            put(update_provider_account).delete(delete_provider_account),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages",
            get(list_messages).post(send_message),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages/{messageId}",
            get(get_message),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages/{messageId}/cancel",
            post(cancel_message),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages/{messageId}/deliveries",
            get(list_deliveries),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/templates",
            get(list_templates).post(create_template),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/templates/{templateId}",
            put(update_template).delete(delete_template),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/devices",
            get(list_devices),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/devices/{deviceId}",
            delete(unregister_device),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/stats",
            get(get_stats),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/usage",
            get(get_usage),
        )
        .route(
            "/backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/usage/export",
            get(export_usage),
        )
}

fn problem(error: PushError) -> Response {
    match error.kind() {
        PushErrorKind::BadRequest => {
            problem_response(StatusCode::BAD_REQUEST, "Bad Request", error.message())
        }
        PushErrorKind::Unauthorized => {
            problem_response(StatusCode::UNAUTHORIZED, "Unauthorized", error.message())
        }
        PushErrorKind::Forbidden => {
            problem_response(StatusCode::FORBIDDEN, "Forbidden", error.message())
        }
        PushErrorKind::NotFound => {
            problem_response(StatusCode::NOT_FOUND, "Not Found", error.message())
        }
        PushErrorKind::Conflict => {
            problem_response(StatusCode::CONFLICT, "Conflict", error.message())
        }
        PushErrorKind::TooManyRequests => problem_response(
            StatusCode::TOO_MANY_REQUESTS,
            "Too Many Requests",
            error.message(),
        ),
        PushErrorKind::Unavailable => problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "Service Unavailable",
            error.message(),
        ),
        PushErrorKind::Internal => problem_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal Server Error",
            "internal push service error",
        ),
    }
}

fn parse_path<T>(result: Result<Path<T>, PathRejection>) -> Result<T, Response> {
    result.map(|Path(value)| value).map_err(|_| {
        problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "path parameters are invalid",
        )
    })
}

fn parse_query<T>(result: Result<Query<T>, QueryRejection>) -> Result<T, Response> {
    result.map(|Query(value)| value).map_err(|_| {
        problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "query parameters are invalid",
        )
    })
}

fn parse_body<T: for<'de> Deserialize<'de>>(
    payload: Result<Json<T>, JsonRejection>,
) -> Result<T, Response> {
    payload.map(|Json(value)| value).map_err(|_| {
        problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "request body is invalid",
        )
    })
}

fn idempotency_key(headers: &HeaderMap) -> Result<String, Response> {
    let Some(value) = headers.get("Idempotency-Key") else {
        return Err(problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "Idempotency-Key header is required for this operation",
        ));
    };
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
    Ok(value.to_string())
}

fn item(status: StatusCode, value: impl serde::Serialize) -> Response {
    match serde_json::to_value(value) {
        Ok(value) => success_response(status, json!({"item": value, "requestId": uuid()})),
        Err(_) => problem_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal Server Error",
            "failed to serialize push resource",
        ),
    }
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

fn page<T: serde::Serialize>(
    result: Result<sdkwork_messaging_push_service::domain::PushPage<T>, PushError>,
) -> Response {
    match result {
        Ok(result) => match serde_json::to_value(result.items) {
            Ok(Value::Array(items)) => success_response(
                StatusCode::OK,
                json!({
                    "items": items,
                    "pageInfo": page_info(result.page, result.page_size, result.total_items),
                    "requestId": uuid(),
                }),
            ),
            _ => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize push page",
            ),
        },
        Err(error) => problem(error),
    }
}

fn bounded_list<T: serde::Serialize>(items: Vec<T>) -> Response {
    let total = items.len() as i64;
    match serde_json::to_value(items) {
        Ok(Value::Array(items)) => success_response(
            StatusCode::OK,
            json!({
                "items": items,
                "pageInfo": page_info(1, 20, total),
                "requestId": uuid(),
            }),
        ),
        _ => problem_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal Server Error",
            "failed to serialize push list",
        ),
    }
}

fn push_state(
    state: &MessagingRouterState,
) -> Result<&std::sync::Arc<sdkwork_messaging_push_service::PushService>, Response> {
    state.push.as_ref().ok_or_else(|| {
        problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "Service Unavailable",
            "cloud push service is not configured",
        )
    })
}

fn admin_subject(subject: &MessagingAdminSubject) -> PushAdminSubject {
    PushAdminSubject {
        tenant_id: subject.tenant_id,
        organization_id: subject.organization_id,
        operator_id: subject.operator_id,
    }
}

fn app_scope(
    subject: &MessagingAdminSubject,
    application_id: &str,
    environment: &str,
) -> PushScope {
    PushScope {
        tenant_id: subject.tenant_id,
        organization_id: subject.organization_id,
        application_id: application_id.to_string(),
        environment: environment.to_string(),
    }
}

// ------------------------------------------------------------------- queries

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct PageQuery {
    page: Option<i64>,
    page_size: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ApplicationListQuery {
    q: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProviderListQuery {
    provider: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct MessageListQuery {
    status: Option<String>,
    target_type: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct TemplateListQuery {
    q: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceListQuery {
    external_user_id: Option<String>,
    platform: Option<String>,
    provider: Option<String>,
    status: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EnvironmentUpdateBody {
    #[serde(default)]
    enabled: Option<bool>,
    #[serde(default)]
    monthly_message_quota: Option<String>,
    #[serde(default)]
    rate_limit_per_minute: Option<String>,
    #[serde(default)]
    message_retention_days: Option<String>,
    #[serde(default)]
    expected_version: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct StatsQuery {
    days: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct UsageQuery {
    period: Option<String>,
}

fn query_page(page: Option<i64>, page_size: Option<i64>) -> Result<(i64, i64), Response> {
    let page = page.unwrap_or(1);
    let page_size = page_size.unwrap_or(20);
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

// ------------------------------------------------------------------ providers

async fn list_provider_catalog(State(state): State<MessagingRouterState>) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    bounded_list(service.provider_catalog())
}

// --------------------------------------------------------------- applications

async fn list_applications(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    query: Result<Query<ApplicationListQuery>, QueryRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let query = match parse_query(query) {
        Ok(query) => query,
        Err(response) => return response,
    };
    let (page_number, page_size) = match query_page(query.page, query.page_size) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    page(
        service
            .list_applications(
                &admin_subject(&subject),
                page_number,
                page_size,
                query.q.as_deref(),
            )
            .await,
    )
}

async fn create_application(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    payload: Result<Json<CreateApplicationCommand>, JsonRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    item(
        StatusCode::CREATED,
        match service
            .create_application(&admin_subject(&subject), &command)
            .await
        {
            Ok(value) => value,
            Err(error) => return problem(error),
        },
    )
}

async fn get_application(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let application_id = match parse_path(path) {
        Ok(id) => id,
        Err(response) => return response,
    };
    item(
        StatusCode::OK,
        match service
            .get_application(&admin_subject(&subject), &application_id)
            .await
        {
            Ok(value) => value,
            Err(error) => return problem(error),
        },
    )
}

async fn update_application(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<String>, PathRejection>,
    payload: Result<Json<UpdateApplicationCommand>, JsonRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let application_id = match parse_path(path) {
        Ok(id) => id,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    item(
        StatusCode::OK,
        match service
            .update_application(&admin_subject(&subject), &application_id, &command)
            .await
        {
            Ok(value) => value,
            Err(error) => return problem(error),
        },
    )
}

async fn list_environments(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let application_id = match parse_path(path) {
        Ok(id) => id,
        Err(response) => return response,
    };
    match service
        .list_environments(&admin_subject(&subject), &application_id)
        .await
    {
        Ok(items) => bounded_list(items),
        Err(error) => problem(error),
    }
}

async fn update_environment(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    payload: Result<Json<EnvironmentUpdateBody>, JsonRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    let command = UpdateEnvironmentCommand {
        enabled: command.enabled,
        monthly_message_quota: command.monthly_message_quota,
        rate_limit_per_minute: command.rate_limit_per_minute,
        message_retention_days: command.message_retention_days,
        expected_version: command.expected_version,
    };
    item(
        StatusCode::OK,
        match service
            .update_environment(
                &admin_subject(&subject),
                &application_id,
                &environment,
                &command,
            )
            .await
        {
            Ok(value) => value,
            Err(error) => return problem(error),
        },
    )
}

// ---------------------------------------------------------------- credentials

async fn list_credentials(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service.list_credentials(&scope).await {
        Ok(items) => bounded_list(items),
        Err(error) => problem(error),
    }
}

async fn create_credential(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    payload: Result<Json<CreateCredentialCommand>, JsonRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    let created = match service
        .create_credential(&admin_subject(&subject), &scope, &command)
        .await
    {
        Ok(value) => value,
        Err(error) => return problem(error),
    };
    // Plaintext key is returned exactly once, in the create/rotate response.
    item(StatusCode::CREATED, created)
}

async fn revoke_credential(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment, credential_id) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    item(
        StatusCode::OK,
        match service
            .revoke_credential(&admin_subject(&subject), &scope, &credential_id)
            .await
        {
            Ok(value) => value,
            Err(error) => return problem(error),
        },
    )
}

async fn rotate_credential(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment, credential_id) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    item(
        StatusCode::OK,
        match service
            .rotate_credential(&admin_subject(&subject), &scope, &credential_id)
            .await
        {
            Ok(value) => value,
            Err(error) => return problem(error),
        },
    )
}

// ----------------------------------------------------------- provider accounts

async fn list_provider_accounts(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<ProviderListQuery>, QueryRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let query = match parse_query(query) {
        Ok(query) => query,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service
        .list_provider_accounts(&scope, query.provider.as_deref())
        .await
    {
        Ok(items) => bounded_list(items),
        Err(error) => problem(error),
    }
}

async fn create_provider_account(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    payload: Result<Json<CreateProviderAccountCommand>, JsonRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service
        .create_provider_account(&admin_subject(&subject), &scope, &command)
        .await
    {
        Ok(value) => item(StatusCode::CREATED, value),
        Err(error) => problem(error),
    }
}

async fn update_provider_account(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String, String)>, PathRejection>,
    payload: Result<Json<UpdateProviderAccountCommand>, JsonRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment, provider_account_id) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service
        .update_provider_account(
            &admin_subject(&subject),
            &scope,
            &provider_account_id,
            &command,
        )
        .await
    {
        Ok(value) => item(StatusCode::OK, value),
        Err(error) => problem(error),
    }
}

async fn delete_provider_account(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment, provider_account_id) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service
        .delete_provider_account(&admin_subject(&subject), &scope, &provider_account_id)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => problem(error),
    }
}

// ------------------------------------------------------------------- messages

async fn list_messages(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<MessageListQuery>, QueryRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let query = match parse_query(query) {
        Ok(query) => query,
        Err(response) => return response,
    };
    let (page_number, page_size) = match query_page(query.page, query.page_size) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    let filter = MessageFilter {
        status: query.status,
        target_type: query.target_type,
    };
    page(
        service
            .list_messages(&scope, page_number, page_size, &filter)
            .await,
    )
}

async fn send_message(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    headers: HeaderMap,
    payload: Result<Json<SendMessageCommand>, JsonRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let key = match idempotency_key(&headers) {
        Ok(key) => key,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    let actor = subject
        .operator_id
        .map(|id| id.to_string())
        .unwrap_or_else(|| "console".to_string());
    match service
        .send_message(&scope, &command, &key, "backend-api", &actor)
        .await
    {
        Ok(value) => item(StatusCode::CREATED, value),
        Err(error) => problem(error),
    }
}

async fn get_message(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment, message_id) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service.get_message(&scope, &message_id).await {
        Ok(value) => item(StatusCode::OK, value),
        Err(error) => problem(error),
    }
}

async fn cancel_message(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment, message_id) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service.cancel_message(&scope, &message_id).await {
        Ok(value) => item(StatusCode::OK, value),
        Err(error) => problem(error),
    }
}

async fn list_deliveries(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String, String)>, PathRejection>,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment, message_id) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let query = match parse_query(query) {
        Ok(query) => query,
        Err(response) => return response,
    };
    let (page_number, page_size) = match query_page(query.page, query.page_size) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    page(
        service
            .list_deliveries(&scope, &message_id, page_number, page_size)
            .await,
    )
}

// ------------------------------------------------------------------ templates

async fn list_templates(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<TemplateListQuery>, QueryRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let query = match parse_query(query) {
        Ok(query) => query,
        Err(response) => return response,
    };
    let (page_number, page_size) = match query_page(query.page, query.page_size) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    page(
        service
            .list_templates(&scope, page_number, page_size, query.q.as_deref())
            .await,
    )
}

async fn create_template(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    payload: Result<Json<CreateTemplateCommand>, JsonRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service
        .create_template(&admin_subject(&subject), &scope, &command)
        .await
    {
        Ok(value) => item(StatusCode::CREATED, value),
        Err(error) => problem(error),
    }
}

async fn update_template(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String, String)>, PathRejection>,
    payload: Result<Json<UpdateTemplateCommand>, JsonRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment, template_id) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service
        .update_template(&admin_subject(&subject), &scope, &template_id, &command)
        .await
    {
        Ok(value) => item(StatusCode::OK, value),
        Err(error) => problem(error),
    }
}

async fn delete_template(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment, template_id) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service.delete_template(&scope, &template_id).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => problem(error),
    }
}

// -------------------------------------------------------------------- devices

async fn list_devices(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<DeviceListQuery>, QueryRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let query = match parse_query(query) {
        Ok(query) => query,
        Err(response) => return response,
    };
    let (page_number, page_size) = match query_page(query.page, query.page_size) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    let filter = EndpointFilter {
        external_user_id: query.external_user_id,
        platform: query.platform,
        provider: query.provider,
        status: query.status,
    };
    page(
        service
            .list_endpoints(&scope, page_number, page_size, &filter)
            .await,
    )
}

async fn unregister_device(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String, String)>, PathRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment, device_id) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service.unregister_endpoint(&scope, &device_id, None).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => problem(error),
    }
}

// -------------------------------------------------------------- stats / usage

async fn get_stats(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<StatsQuery>, QueryRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let query = match parse_query(query) {
        Ok(query) => query,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service.dashboard(&scope, query.days).await {
        Ok(value) => item(StatusCode::OK, value),
        Err(error) => problem(error),
    }
}

async fn get_usage(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<UsageQuery>, QueryRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let query = match parse_query(query) {
        Ok(query) => query,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service.get_usage(&scope, query.period.as_deref()).await {
        Ok(value) => item(StatusCode::OK, value),
        Err(error) => problem(error),
    }
}

async fn export_usage(
    State(state): State<MessagingRouterState>,
    subject: MessagingAdminSubject,
    path: Result<Path<(String, String)>, PathRejection>,
    query: Result<Query<UsageQuery>, QueryRejection>,
) -> Response {
    let service = match push_state(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let (application_id, environment) = match parse_path(path) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let query = match parse_query(query) {
        Ok(query) => query,
        Err(response) => return response,
    };
    let scope = app_scope(&subject, &application_id, &environment);
    match service.export_usage(&scope, query.period.as_deref()).await {
        Ok(value) => item(StatusCode::OK, value),
        Err(error) => problem(error),
    }
}
