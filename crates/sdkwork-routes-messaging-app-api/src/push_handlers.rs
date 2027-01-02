//! App-facing cloud push device registration and receipt routes.

#![allow(clippy::result_large_err)]

use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use sdkwork_messaging_push_service::domain::{
    EndpointFilter, PushScope, RecordReceiptCommand, RegisterEndpointCommand, UpdateEndpointCommand,
};
use sdkwork_messaging_push_service::{PushError, PushErrorKind, PushService};
use sdkwork_utils_rust::uuid;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::handlers::{
    problem_response, resource_response, MessagingAppRouterState, MessagingAppSubject,
};

pub fn mount_push_app_routes(
    router: Router<MessagingAppRouterState>,
) -> Router<MessagingAppRouterState> {
    router
        .route(
            "/app/v3/api/messaging/push/devices",
            get(list_my_devices).post(register_my_device),
        )
        .route(
            "/app/v3/api/messaging/push/devices/{deviceId}",
            axum::routing::patch(update_my_device).delete(unregister_my_device),
        )
        .route("/app/v3/api/messaging/push/receipts", post(record_receipt))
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

fn success_response(status: StatusCode, data: Value) -> Response {
    let mut response = Json(json!({
        "code": 0,
        "data": data,
        "traceId": uuid(),
    }))
    .into_response();
    *response.status_mut() = status;
    response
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

fn parse_query<T>(payload: Result<Query<T>, QueryRejection>) -> Result<T, Response> {
    payload.map(|Query(value)| value).map_err(|_| {
        problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "query parameters are invalid",
        )
    })
}

fn owner_for(subject: &MessagingAppSubject) -> Result<String, Response> {
    subject
        .user_id
        .map(|user_id| format!("user:{user_id}"))
        .ok_or_else(|| {
            problem_response(
                StatusCode::UNAUTHORIZED,
                "Unauthorized",
                "an authenticated app user is required to manage push devices",
            )
        })
}

fn push_service(state: &MessagingAppRouterState) -> Result<&std::sync::Arc<PushService>, Response> {
    state.push.as_ref().ok_or_else(|| {
        problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "Service Unavailable",
            "cloud push service is not configured",
        )
    })
}

fn scope(
    subject: &MessagingAppSubject,
    application_id: &str,
    environment: &str,
) -> Result<PushScope, Response> {
    let application_id = application_id.trim();
    if application_id.is_empty() {
        return Err(problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "applicationId is required",
        ));
    }
    let environment = environment.trim();
    if !matches!(environment, "development" | "test" | "production") {
        return Err(problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "environment must be one of: development, test, production",
        ));
    }
    Ok(PushScope {
        tenant_id: subject.tenant_id,
        organization_id: subject.organization_id,
        application_id: application_id.to_string(),
        environment: environment.to_string(),
    })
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

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceListQuery {
    application_id: String,
    environment: String,
    page: Option<i64>,
    page_size: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RegisterDeviceRequest {
    application_id: String,
    environment: String,
    device_key: String,
    platform: String,
    device_type: String,
    provider: String,
    token: String,
    package_name: Option<String>,
    locale: Option<String>,
    timezone: Option<String>,
    app_version: Option<String>,
    os_version: Option<String>,
    #[serde(default = "default_true")]
    enabled: bool,
    #[serde(default = "default_true")]
    opt_in: bool,
    #[serde(default)]
    topics: Vec<String>,
    metadata: Option<Value>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UpdateDeviceRequest {
    application_id: String,
    environment: String,
    token: Option<String>,
    enabled: Option<bool>,
    opt_in: Option<bool>,
    topics: Option<Vec<String>>,
    locale: Option<String>,
    timezone: Option<String>,
    app_version: Option<String>,
    os_version: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReceiptRequest {
    application_id: String,
    environment: String,
    delivery_id: Option<String>,
    message_id: String,
    endpoint_id: Option<String>,
    event_type: String,
}

async fn list_my_devices(
    State(state): State<MessagingAppRouterState>,
    subject: MessagingAppSubject,
    query: Result<Query<DeviceListQuery>, QueryRejection>,
) -> Response {
    let service = match push_service(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let owner = match owner_for(&subject) {
        Ok(owner) => owner,
        Err(response) => return response,
    };
    let query = match parse_query(query) {
        Ok(query) => query,
        Err(response) => return response,
    };
    let scope = match scope(&subject, &query.application_id, &query.environment) {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let page_number = query.page.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(20);
    if page_number < 1 || !(1..=200).contains(&page_size) {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "page must be at least 1 and page_size must be between 1 and 200",
        );
    }
    let filter = EndpointFilter {
        external_user_id: Some(owner),
        ..EndpointFilter::default()
    };
    match service
        .list_endpoints(&scope, page_number, page_size, &filter)
        .await
    {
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
                "failed to serialize devices",
            ),
        },
        Err(error) => problem(error),
    }
}

async fn register_my_device(
    State(state): State<MessagingAppRouterState>,
    subject: MessagingAppSubject,
    payload: Result<Json<RegisterDeviceRequest>, JsonRejection>,
) -> Response {
    let service = match push_service(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let owner = match owner_for(&subject) {
        Ok(owner) => owner,
        Err(response) => return response,
    };
    let request = match parse_body(payload) {
        Ok(request) => request,
        Err(response) => return response,
    };
    let scope = match scope(&subject, &request.application_id, &request.environment) {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let command = RegisterEndpointCommand {
        endpoint_id: None,
        external_user_id: owner.clone(),
        device_key: request.device_key,
        platform: request.platform,
        device_type: request.device_type,
        provider: request.provider,
        token: request.token,
        package_name: request.package_name,
        locale: request.locale,
        timezone: request.timezone,
        app_version: request.app_version,
        os_version: request.os_version,
        enabled: request.enabled,
        opt_in: request.opt_in,
        topics: request.topics,
        metadata: request.metadata,
    };
    match service
        .register_endpoint(&scope, &command, Some(&owner))
        .await
    {
        Ok(value) => match serde_json::to_value(value) {
            Ok(value) => resource_response(StatusCode::CREATED, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize device",
            ),
        },
        Err(error) => problem(error),
    }
}

async fn update_my_device(
    State(state): State<MessagingAppRouterState>,
    subject: MessagingAppSubject,
    Path(device_id): Path<String>,
    payload: Result<Json<UpdateDeviceRequest>, JsonRejection>,
) -> Response {
    let service = match push_service(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let owner = match owner_for(&subject) {
        Ok(owner) => owner,
        Err(response) => return response,
    };
    let request = match parse_body(payload) {
        Ok(request) => request,
        Err(response) => return response,
    };
    let scope = match scope(&subject, &request.application_id, &request.environment) {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let command = UpdateEndpointCommand {
        token: request.token,
        enabled: request.enabled,
        opt_in: request.opt_in,
        topics: request.topics,
        locale: request.locale,
        timezone: request.timezone,
        app_version: request.app_version,
        os_version: request.os_version,
    };
    match service
        .update_endpoint(&scope, &device_id, &command, Some(&owner))
        .await
    {
        Ok(value) => match serde_json::to_value(value) {
            Ok(value) => resource_response(StatusCode::OK, value),
            Err(_) => problem_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "failed to serialize device",
            ),
        },
        Err(error) => problem(error),
    }
}

async fn unregister_my_device(
    State(state): State<MessagingAppRouterState>,
    subject: MessagingAppSubject,
    Path(device_id): Path<String>,
    query: Result<Query<DeviceScopeQuery>, QueryRejection>,
) -> Response {
    let service = match push_service(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let owner = match owner_for(&subject) {
        Ok(owner) => owner,
        Err(response) => return response,
    };
    let query = match parse_query(query) {
        Ok(query) => query,
        Err(response) => return response,
    };
    let scope = match scope(&subject, &query.application_id, &query.environment) {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    match service
        .unregister_endpoint(&scope, &device_id, Some(&owner))
        .await
    {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(error) => problem(error),
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceScopeQuery {
    application_id: String,
    environment: String,
}

async fn record_receipt(
    State(state): State<MessagingAppRouterState>,
    subject: MessagingAppSubject,
    payload: Result<Json<ReceiptRequest>, JsonRejection>,
) -> Response {
    let service = match push_service(&state) {
        Ok(service) => service,
        Err(response) => return response,
    };
    let owner = match owner_for(&subject) {
        Ok(owner) => owner,
        Err(response) => return response,
    };
    let request = match parse_body(payload) {
        Ok(request) => request,
        Err(response) => return response,
    };
    let scope = match scope(&subject, &request.application_id, &request.environment) {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let command = RecordReceiptCommand {
        delivery_id: request.delivery_id,
        message_id: request.message_id.clone(),
        endpoint_id: request.endpoint_id,
        event_type: request.event_type,
    };
    match service.record_receipt(&scope, &command, Some(&owner)).await {
        Ok(()) => resource_response(
            StatusCode::OK,
            json!({
                "accepted": true,
                "resourceId": request.message_id,
                "status": "recorded",
            }),
        ),
        Err(error) => problem(error),
    }
}
