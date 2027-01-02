//! Cloud push Open API handlers (`/messaging/v3/api/push`).

#![allow(clippy::result_large_err)]

use std::sync::Arc;

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Extension, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use sdkwork_messaging_push_service::domain::{
    CreateTemplateCommand, EndpointFilter, MessageFilter, PushAdminSubject, PushScope,
    RegisterEndpointCommand, SendMessageCommand, UpdateEndpointCommand, UpdateTemplateCommand,
};
use sdkwork_messaging_push_service::{PushError, PushErrorKind, PushService};
use sdkwork_utils_rust::uuid;
use sdkwork_web_core::{WebApiSurface, WebAuthLevel, WebRequestContext};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::auth::environment_name;
use crate::paths;

/// Shared Open API router state.
#[derive(Clone)]
pub struct PushOpenRouterState {
    /// Shared cloud push application service.
    pub service: Arc<PushService>,
}

/// Builds the cloud push Open API business router.
pub fn build_open_api_router(service: Arc<PushService>) -> Router {
    Router::new()
        .route(paths::MESSAGES, get(list_messages).post(send_message))
        .route(paths::MESSAGE, get(get_message))
        .route(paths::MESSAGE_DELIVERIES, get(list_deliveries))
        .route(paths::MESSAGE_CANCEL, post(cancel_message))
        .route(paths::DEVICES, get(list_devices).post(register_device))
        .route(
            paths::DEVICE,
            get(get_device)
                .patch(update_device)
                .delete(unregister_device),
        )
        .route(paths::TEMPLATES, get(list_templates).post(create_template))
        .route(
            paths::TEMPLATE,
            put(update_template).delete(delete_template),
        )
        .route(paths::USAGE, get(get_usage))
        .route(paths::USAGE_EXPORT, get(export_usage))
        .with_state(PushOpenRouterState { service })
}

fn problem_code(status: StatusCode) -> i64 {
    match status.as_u16() {
        400 => 40003,
        401 => 40101,
        403 => 40304,
        404 => 40401,
        409 => 40901,
        429 => 42901,
        503 => 50301,
        _ => 50001,
    }
}

fn problem_response(status: StatusCode, title: &str, detail: impl Into<String>) -> Response {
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

fn success(status: StatusCode, data: Value) -> Response {
    let mut response = Json(json!({
        "code": 0,
        "data": data,
        "traceId": uuid(),
    }))
    .into_response();
    *response.status_mut() = status;
    response
}

fn item_response(status: StatusCode, item: Value) -> Response {
    success(status, json!({"item": item, "requestId": uuid()}))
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

fn list_response<T: serde::Serialize>(
    result: Result<sdkwork_messaging_push_service::domain::PushPage<T>, PushError>,
) -> Response {
    match result {
        Ok(page) => match serde_json::to_value(page.items) {
            Ok(Value::Array(items)) => success(
                StatusCode::OK,
                json!({
                    "items": items,
                    "pageInfo": page_info(page.page, page.page_size, page.total_items),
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

fn serialized_item<T: serde::Serialize>(
    status: StatusCode,
    result: Result<T, PushError>,
) -> Response {
    match result {
        Ok(value) => match serde_json::to_value(value) {
            Ok(item) => item_response(status, item),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize push resource",
            ),
        },
        Err(error) => problem(error),
    }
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

fn scope_for(ctx: &WebRequestContext, required_scope: &str) -> Result<PushScope, Response> {
    if ctx.api_surface != WebApiSurface::OpenApi {
        return Err(problem_response(
            StatusCode::FORBIDDEN,
            "Forbidden",
            "this operation requires the cloud push open-api surface",
        ));
    }
    let principal = ctx.principal().ok_or_else(|| {
        problem_response(
            StatusCode::UNAUTHORIZED,
            "Unauthorized",
            "a verified cloud push application server key is required",
        )
    })?;
    if principal.auth_level() != WebAuthLevel::ApiKey {
        return Err(problem_response(
            StatusCode::FORBIDDEN,
            "Forbidden",
            "this operation requires a cloud push application server key",
        ));
    }
    if !principal
        .scopes
        .permission_scope
        .iter()
        .any(|granted| granted == required_scope || granted == "*")
    {
        return Err(problem_response(
            StatusCode::FORBIDDEN,
            "Forbidden",
            format!("credential lacks required scope `{required_scope}`"),
        ));
    }
    let tenant_id = principal.tenant_id().parse::<i64>().map_err(|_| {
        problem_response(
            StatusCode::UNAUTHORIZED,
            "Unauthorized",
            "invalid tenant scope",
        )
    })?;
    let organization_id = principal.organization_scope().parse::<i64>().map_err(|_| {
        problem_response(
            StatusCode::UNAUTHORIZED,
            "Unauthorized",
            "invalid organization scope",
        )
    })?;
    let application_id = principal.app_id().trim();
    if application_id.is_empty() {
        return Err(problem_response(
            StatusCode::UNAUTHORIZED,
            "Unauthorized",
            "credential is missing application scope",
        ));
    }
    let environment = environment_name(&principal.app.environment).ok_or_else(|| {
        problem_response(
            StatusCode::UNAUTHORIZED,
            "Unauthorized",
            "credential environment is not supported by cloud push",
        )
    })?;
    Ok(PushScope {
        tenant_id,
        organization_id,
        application_id: application_id.to_string(),
        environment: environment.to_string(),
    })
}

fn admin_subject(scope: &PushScope) -> PushAdminSubject {
    PushAdminSubject {
        tenant_id: scope.tenant_id,
        organization_id: scope.organization_id,
        operator_id: None,
    }
}

// ------------------------------------------------------------------ queries

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct PageQuery {
    page: Option<i64>,
    page_size: Option<i64>,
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
struct DeviceListQuery {
    external_user_id: Option<String>,
    platform: Option<String>,
    provider: Option<String>,
    status: Option<String>,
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

// ----------------------------------------------------------------- messages

async fn list_messages(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    query: Result<Query<MessageListQuery>, QueryRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.read") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let Query(query) = match query {
        Ok(query) => query,
        Err(_) => {
            return problem_response(
                StatusCode::BAD_REQUEST,
                "Bad Request",
                "query parameters are invalid",
            )
        }
    };
    let (page, page_size) = match query_page(query.page, query.page_size) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    let filter = MessageFilter {
        status: query.status,
        target_type: query.target_type,
    };
    let result = state
        .service
        .list_messages(&scope, page, page_size, &filter)
        .await;
    list_response(result)
}

async fn send_message(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    headers: HeaderMap,
    payload: Result<Json<SendMessageCommand>, JsonRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.send") {
        Ok(scope) => scope,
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
    let result = state
        .service
        .send_message(&scope, &command, &key, "open-api", "api-key")
        .await;
    serialized_item(StatusCode::CREATED, result)
}

async fn get_message(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    path: Result<Path<String>, PathRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.read") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let Path(message_id) = match path {
        Ok(path) => path,
        Err(_) => {
            return problem_response(
                StatusCode::BAD_REQUEST,
                "Bad Request",
                "path parameters are invalid",
            )
        }
    };
    serialized_item(
        StatusCode::OK,
        state.service.get_message(&scope, &message_id).await,
    )
}

async fn list_deliveries(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    Path(message_id): Path<String>,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.read") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let Query(query) = match query {
        Ok(query) => query,
        Err(_) => {
            return problem_response(
                StatusCode::BAD_REQUEST,
                "Bad Request",
                "query parameters are invalid",
            )
        }
    };
    let (page, page_size) = match query_page(query.page, query.page_size) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    list_response(
        state
            .service
            .list_deliveries(&scope, &message_id, page, page_size)
            .await,
    )
}

async fn cancel_message(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    Path(message_id): Path<String>,
) -> Response {
    let scope = match scope_for(&ctx, "push.send") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    serialized_item(
        StatusCode::OK,
        state.service.cancel_message(&scope, &message_id).await,
    )
}

// ------------------------------------------------------------------ devices

async fn list_devices(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    query: Result<Query<DeviceListQuery>, QueryRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.read") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let Query(query) = match query {
        Ok(query) => query,
        Err(_) => {
            return problem_response(
                StatusCode::BAD_REQUEST,
                "Bad Request",
                "query parameters are invalid",
            )
        }
    };
    let (page, page_size) = match query_page(query.page, query.page_size) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    let filter = EndpointFilter {
        external_user_id: query.external_user_id,
        platform: query.platform,
        provider: query.provider,
        status: query.status,
    };
    list_response(
        state
            .service
            .list_endpoints(&scope, page, page_size, &filter)
            .await,
    )
}

async fn register_device(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    payload: Result<Json<RegisterEndpointCommand>, JsonRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.send") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    serialized_item(
        StatusCode::CREATED,
        state
            .service
            .register_endpoint(&scope, &command, None)
            .await,
    )
}

async fn get_device(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    Path(device_id): Path<String>,
) -> Response {
    let scope = match scope_for(&ctx, "push.read") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    serialized_item(
        StatusCode::OK,
        state.service.get_endpoint(&scope, &device_id).await,
    )
}

async fn update_device(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    Path(device_id): Path<String>,
    payload: Result<Json<UpdateEndpointCommand>, JsonRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.send") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    serialized_item(
        StatusCode::OK,
        state
            .service
            .update_endpoint(&scope, &device_id, &command, None)
            .await,
    )
}

async fn unregister_device(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    Path(device_id): Path<String>,
) -> Response {
    let scope = match scope_for(&ctx, "push.send") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    match state
        .service
        .unregister_endpoint(&scope, &device_id, None)
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => problem(error),
    }
}

// ---------------------------------------------------------------- templates

async fn list_templates(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    query: Result<Query<TemplateListQuery>, QueryRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.read") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let Query(query) = match query {
        Ok(query) => query,
        Err(_) => {
            return problem_response(
                StatusCode::BAD_REQUEST,
                "Bad Request",
                "query parameters are invalid",
            )
        }
    };
    let (page, page_size) = match query_page(query.page, query.page_size) {
        Ok(bounds) => bounds,
        Err(response) => return response,
    };
    list_response(
        state
            .service
            .list_templates(&scope, page, page_size, query.q.as_deref())
            .await,
    )
}

async fn create_template(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    payload: Result<Json<CreateTemplateCommand>, JsonRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.send") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    serialized_item(
        StatusCode::CREATED,
        state
            .service
            .create_template(&admin_subject(&scope), &scope, &command)
            .await,
    )
}

async fn update_template(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    Path(template_id): Path<String>,
    payload: Result<Json<UpdateTemplateCommand>, JsonRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.send") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let command = match parse_body(payload) {
        Ok(command) => command,
        Err(response) => return response,
    };
    serialized_item(
        StatusCode::OK,
        state
            .service
            .update_template(&admin_subject(&scope), &scope, &template_id, &command)
            .await,
    )
}

async fn delete_template(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    Path(template_id): Path<String>,
) -> Response {
    let scope = match scope_for(&ctx, "push.send") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    match state.service.delete_template(&scope, &template_id).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => problem(error),
    }
}

async fn get_usage(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    query: Result<Query<UsageQuery>, QueryRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.read") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let Query(query) = match query {
        Ok(query) => query,
        Err(_) => {
            return problem_response(
                StatusCode::BAD_REQUEST,
                "Bad Request",
                "query parameters are invalid",
            )
        }
    };
    serialized_item(
        StatusCode::OK,
        state
            .service
            .get_usage(&scope, query.period.as_deref())
            .await,
    )
}

async fn export_usage(
    State(state): State<PushOpenRouterState>,
    Extension(ctx): Extension<WebRequestContext>,
    query: Result<Query<UsageQuery>, QueryRejection>,
) -> Response {
    let scope = match scope_for(&ctx, "push.read") {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let Query(query) = match query {
        Ok(query) => query,
        Err(_) => {
            return problem_response(
                StatusCode::BAD_REQUEST,
                "Bad Request",
                "query parameters are invalid",
            )
        }
    };
    serialized_item(
        StatusCode::OK,
        state
            .service
            .export_usage(&scope, query.period.as_deref())
            .await,
    )
}
