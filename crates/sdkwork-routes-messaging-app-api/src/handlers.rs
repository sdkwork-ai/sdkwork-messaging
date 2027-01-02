//! App-facing verification-code handlers (`messaging.verificationCodes.*`).
//!
//! Issuance is record-first: [`issue_messaging_verification_challenge`]
//! (from `sdkwork-iam-web-adapter`, shared because IAM and messaging are
//! co-deployed against the same challenge store) commits the outbound
//! send record, its queued delivery attempt and the pending challenge
//! before any provider is called. The plaintext code never appears in a
//! response; operators read it from the send-record detail body.

use axum::extract::{FromRequestParts, State};
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use chrono::Utc;
use sdkwork_utils_rust::{secure_compare, uuid};
use sdkwork_web_core::WebRequestContext;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};

#[derive(Clone)]
pub struct MessagingAppRouterState {
    pub pool: PgPool,
    pub push: Option<std::sync::Arc<sdkwork_messaging_push_service::PushService>>,
}

/// Tenant/organization scope resolved from the authenticated context.
/// Verification codes are pre-session credential-entry commands: the
/// bootstrap Access-Token carries the tenant scope the challenge is issued
/// under (tenant identity is server-resolved) and no user session exists yet.
#[derive(Clone, Debug)]
pub struct MessagingAppSubject {
    pub tenant_id: i64,
    pub organization_id: i64,
    pub user_id: Option<i64>,
}

impl<S: Send + Sync> FromRequestParts<S> for MessagingAppSubject {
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
        let user_id = context
            .user_id()
            .and_then(|value| value.parse::<i64>().ok());
        Ok(MessagingAppSubject {
            tenant_id,
            organization_id,
            user_id,
        })
    }
}

pub fn app_messaging_router_with_pool(pool: PgPool) -> Router {
    build_app_router(pool, None)
}

pub fn app_messaging_router_with_pool_and_push(
    pool: PgPool,
    push: std::sync::Arc<sdkwork_messaging_push_service::PushService>,
) -> Router {
    build_app_router(pool, Some(push))
}

fn build_app_router(
    pool: PgPool,
    push: Option<std::sync::Arc<sdkwork_messaging_push_service::PushService>>,
) -> Router {
    let router = Router::new()
        .route(
            "/app/v3/api/messaging/verification_codes",
            post(verification_codes_create),
        )
        .route(
            "/app/v3/api/messaging/verification_codes/verify",
            post(verification_codes_verify),
        );
    let router = crate::push_handlers::mount_push_app_routes(router);
    router.with_state(MessagingAppRouterState { pool, push })
}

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

pub(crate) fn problem_response(
    status: StatusCode,
    title: &str,
    detail: impl Into<String>,
) -> Response {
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

pub(crate) fn resource_response(status: StatusCode, item: Value) -> Response {
    let mut response = Json(json!({
        "code": 0,
        "data": { "item": item, "requestId": uuid() },
        "traceId": uuid(),
    }))
    .into_response();
    *response.status_mut() = status;
    response
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VerificationCodeCreateRequest {
    channel: String,
    scene_code: String,
    target: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VerificationCodeVerifyRequest {
    code_id: String,
    code: String,
}

fn generate_verification_code() -> String {
    // Derive from a fresh UUID's hash rather than wall-clock nanos so
    // codes are not predictable from issuance time.
    let digest = sdkwork_utils_rust::sha256_hash(uuid().as_bytes());
    let value = u32::from_str_radix(&digest[..8], 16).unwrap_or_default();
    format!("{:06}", value % 1_000_000)
}

async fn verification_codes_create(
    State(state): State<MessagingAppRouterState>,
    subject: MessagingAppSubject,
    Json(body): Json<VerificationCodeCreateRequest>,
) -> Response {
    let channel = body.channel.trim().to_ascii_lowercase();
    if !matches!(channel.as_str(), "sms" | "email") {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "channel must be one of: sms, email",
        );
    }
    let scene_code = body.scene_code.trim().to_owned();
    if scene_code.is_empty() || scene_code.chars().count() > 160 {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "sceneCode must be between 1 and 160 characters",
        );
    }
    let target = body.target.trim().to_owned();
    if target.is_empty() || target.chars().count() > 320 {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "target must be between 1 and 320 characters",
        );
    }

    // Bounded issuance per target/scene: at most three codes per minute
    // (superseded codes count — each one spent a provider call).
    let target_hash =
        sdkwork_iam_web_adapter::messaging_verification_target_hash(&target, &channel);
    let recent_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(1) FROM messaging_verification_challenge \
         WHERE tenant_id = $1 AND organization_id = $2 AND scene_code = $3 \
           AND channel = $4 AND target_hash = $5 \
           AND created_at > CURRENT_TIMESTAMP - INTERVAL '60 seconds'",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(&scene_code)
    .bind(&channel)
    .bind(&target_hash)
    .fetch_one(&state.pool)
    .await
    .unwrap_or(0);
    if recent_count >= 3 {
        return problem_response(
            StatusCode::TOO_MANY_REQUESTS,
            "Too Many Requests",
            "too many verification codes requested for this target; try again shortly",
        );
    }

    let tenant_id = subject.tenant_id.to_string();
    let organization_id = subject.organization_id.to_string();
    let code = generate_verification_code();
    match sdkwork_iam_web_adapter::issue_messaging_verification_challenge(
        &state.pool,
        &sdkwork_iam_web_adapter::MessagingVerificationIssueRequest {
            tenant_id: &tenant_id,
            organization_id: &organization_id,
            scene_code: &scene_code,
            channel: &channel,
            target: &target,
            code: &code,
        },
    )
    .await
    {
        Ok(issued) => resource_response(
            StatusCode::CREATED,
            json!({
                "codeId": issued.challenge_id,
                "expiresAt": issued.expires_at,
                "requestId": uuid(),
                "status": "pending",
                "channel": channel,
                "sceneCode": scene_code,
                "deliveryStatus": issued.delivery_status,
                "sendRecordId": issued.outbound_message_id.to_string(),
                "provider": issued.provider,
            }),
        ),
        Err(error) if error.starts_with("invalid") => {
            problem_response(StatusCode::BAD_REQUEST, "Bad Request", error)
        }
        Err(error) => problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "Service Unavailable",
            error,
        ),
    }
}

async fn verification_codes_verify(
    State(state): State<MessagingAppRouterState>,
    subject: MessagingAppSubject,
    Json(body): Json<VerificationCodeVerifyRequest>,
) -> Response {
    let code_id = body.code_id.trim().to_owned();
    let code = body.code.trim().to_owned();
    if code_id.is_empty() || code.is_empty() {
        return problem_response(
            StatusCode::BAD_REQUEST,
            "Bad Request",
            "codeId and code are required",
        );
    }

    let verify_result = verify_challenge_by_id(&state.pool, &subject, &code_id, &code).await;
    match verify_result {
        Ok((verified, status)) => resource_response(
            StatusCode::OK,
            json!({
                "verified": verified,
                "status": status,
                "requestId": uuid(),
            }),
        ),
        Err(error) => problem_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "Service Unavailable",
            error,
        ),
    }
}

/// Verifies the challenge named by `code_id`. Mirrors the IAM-side
/// lifecycle: pending → verified on match (idempotent within five
/// minutes; IAM endpoints burn the proof on their consumption),
/// mismatches count toward lockout.
async fn verify_challenge_by_id(
    pool: &PgPool,
    subject: &MessagingAppSubject,
    code_id: &str,
    code: &str,
) -> Result<(bool, String), String> {
    let code_hash = sdkwork_iam_web_adapter::messaging_verification_code_hash(code);
    let now = Utc::now();
    let timestamp = now.to_rfc3339();

    let mut tx = pool
        .begin()
        .await
        .map_err(|error| format!("begin verification transaction failed: {error}"))?;
    let row = sqlx::query(
        "SELECT id, code_hash, attempt_count, status, expires_at, verified_at, outbound_message_id \
         FROM messaging_verification_challenge \
         WHERE uuid = $1 AND tenant_id = $2 AND organization_id = $3 \
         FOR UPDATE",
    )
    .bind(code_id)
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| format!("load verification challenge failed: {error}"))?;

    let Some(row) = row else {
        tx.rollback()
            .await
            .map_err(|error| format!("rollback missing challenge failed: {error}"))?;
        return Ok((false, "failed".to_owned()));
    };

    let challenge_id: i64 = row.get(0);
    let stored_code_hash: String = row.get(1);
    let attempt_count: i32 = row.get(2);
    let status: String = row.get(3);
    let expires_at: chrono::DateTime<Utc> = row.get(4);
    let verified_at: Option<chrono::DateTime<Utc>> = row.get(5);
    let outbound_message_id: Option<i64> = row.get(6);
    let matches = secure_compare(&stored_code_hash, &code_hash);

    // Scrubs the plaintext code from a spent challenge's send record
    // (mirrors the IAM-side redaction on terminal transitions).
    async fn redact_body(
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        outbound_message_id: Option<i64>,
        timestamp: &str,
    ) -> Result<(), String> {
        let Some(outbound_message_id) = outbound_message_id else {
            return Ok(());
        };
        sqlx::query(
            "UPDATE messaging_outbound_message \
             SET body = '[verification code redacted]', subject = NULL, \
                 updated_at = $2::timestamptz \
             WHERE id = $1",
        )
        .bind(outbound_message_id)
        .bind(timestamp)
        .execute(&mut **tx)
        .await
        .map_err(|error| format!("redact verification send record failed: {error}"))?;
        Ok(())
    }

    async fn commit_tx(tx: sqlx::Transaction<'_, sqlx::Postgres>) -> Result<(), String> {
        tx.commit()
            .await
            .map_err(|error| format!("commit verification transaction failed: {error}"))
    }

    if expires_at <= now && status != "locked" {
        if status == "pending" || status == "verified" {
            sqlx::query(
                "UPDATE messaging_verification_challenge \
                 SET status = 'expired', expired_at = $2::timestamptz, \
                     updated_at = $2::timestamptz \
                 WHERE id = $1",
            )
            .bind(challenge_id)
            .bind(&timestamp)
            .execute(&mut *tx)
            .await
            .map_err(|error| format!("expire verification challenge failed: {error}"))?;
            redact_body(&mut tx, outbound_message_id, &timestamp).await?;
        }
        commit_tx(tx).await?;
        return Ok((false, "expired".to_owned()));
    }

    match status.as_str() {
        "verified" => {
            // Idempotent pre-check: repeating the messaging verify call
            // returns the same proof. The burn happens exactly once,
            // when an IAM register/login/reset endpoint consumes the
            // verified challenge (see `verify_and_consume_messaging_challenge`).
            let fresh = verified_at.is_some_and(|verified_at| {
                let age = now.signed_duration_since(verified_at);
                age.num_seconds() >= 0 && age.num_seconds() <= 300
            });
            commit_tx(tx).await?;
            if fresh && matches {
                Ok((true, "verified".to_owned()))
            } else {
                Ok((false, "failed".to_owned()))
            }
        }
        "pending" => {
            if matches {
                sqlx::query(
                    "UPDATE messaging_verification_challenge \
                     SET status = 'verified', verified_at = $2::timestamptz, \
                         updated_at = $2::timestamptz \
                     WHERE id = $1",
                )
                .bind(challenge_id)
                .bind(&timestamp)
                .execute(&mut *tx)
                .await
                .map_err(|error| format!("mark challenge verified failed: {error}"))?;
                commit_tx(tx).await?;
                Ok((true, "verified".to_owned()))
            } else {
                let next_attempt_count = attempt_count.saturating_add(1);
                let next_status = if next_attempt_count >= 5 {
                    "locked"
                } else {
                    "pending"
                };
                sqlx::query(
                    "UPDATE messaging_verification_challenge \
                     SET attempt_count = $2, status = $3, \
                         locked_at = CASE WHEN $3 = 'locked' THEN $4::timestamptz ELSE locked_at END, \
                         updated_at = $4::timestamptz \
                     WHERE id = $1",
                )
                .bind(challenge_id)
                .bind(next_attempt_count)
                .bind(next_status)
                .bind(&timestamp)
                .execute(&mut *tx)
                .await
                .map_err(|error| format!("record verification failure failed: {error}"))?;
                if next_status == "locked" {
                    redact_body(&mut tx, outbound_message_id, &timestamp).await?;
                }
                commit_tx(tx).await?;
                Ok((false, next_status.to_owned()))
            }
        }
        other => {
            commit_tx(tx).await?;
            Ok((false, other.to_owned()))
        }
    }
}
