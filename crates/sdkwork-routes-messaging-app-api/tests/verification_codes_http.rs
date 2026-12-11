//! HTTP-level regression for the app verification-code surface
//! (`messaging.verificationCodes.create/verify`): record-first issuance
//! against a real PostgreSQL store, then verify-by-codeId lifecycle.

use std::str::FromStr;

use axum::body::{to_bytes, Body};
use axum::http::{header, Request, StatusCode};
use sdkwork_routes_messaging_app_api::app_messaging_router_with_pool;
use sdkwork_web_core::{
    ServerRequestId, WebApiSurface, WebAuthMode, WebRequestContext, WebRequestPrincipal,
    WebTransportFacts,
};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{Connection, PgConnection, Row};
use tower::ServiceExt;

const BASELINE_DDL: &str =
    include_str!("../../../database/ddl/baseline/postgres/0001_messaging_baseline.sql");

fn database_url() -> String {
    std::env::var("SDKWORK_MESSAGING_TEST_DATABASE_URL").unwrap_or_else(|_| {
        "postgres://sdkwork_ai_dev:sdkworkdev123@127.0.0.1:5432/sdkwork_ai_dev".to_owned()
    })
}

fn unique_schema() -> String {
    format!(
        "sdkwork_messaging_app_{}_{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default(),
        std::process::id(),
    )
}

fn request_context(path: &str) -> WebRequestContext {
    let principal = WebRequestPrincipal::builder()
        .tenant_id("100001")
        .organization_id(Some("0".to_owned()))
        .user_id("9001")
        .app_id("sdkwork-iam")
        .build();
    WebRequestContext {
        request_id: ServerRequestId("app-verification-request".to_owned()),
        api_surface: WebApiSurface::AppApi,
        auth_mode: WebAuthMode::DualToken,
        transport: WebTransportFacts {
            path: path.to_owned(),
            method: "POST".to_owned(),
            auth_token_present: true,
            access_token_present: true,
            api_key_present: false,
            ingress_token_present: false,
            oauth_bearer_present: false,
            agent_token_present: false,
        },
        principal: Some(principal),
        locale: None,
        client_kind: None,
        operation: None,
        trace_id: None,
        idempotency_key: None,
    }
}

async fn post_json(
    router: axum::Router,
    path: &str,
    body: serde_json::Value,
) -> (StatusCode, serde_json::Value) {
    let mut request = Request::builder()
        .uri(path)
        .method("POST")
        .header(header::CONTENT_TYPE, "application/json")
        .header("Idempotency-Key", "app-verification-test-key-1")
        .body(Body::from(body.to_string()))
        .expect("build request");
    request.extensions_mut().insert(request_context(path));
    let response = router.oneshot(request).await.expect("route response");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null),
    )
}

fn extract_six_digit_code(body: &str) -> String {
    let mut run = String::new();
    for ch in body.chars() {
        if ch.is_ascii_digit() {
            run.push(ch);
            if run.len() == 6 {
                return run;
            }
        } else {
            run.clear();
        }
    }
    panic!("no six-digit code in body: {body}");
}

#[tokio::test]
#[ignore = "requires SDKWORK_MESSAGING_TEST_DATABASE_URL (PostgreSQL)"]
async fn verification_code_create_and_verify_lifecycle() {
    let database_url = database_url();
    let mut admin = PgConnection::connect(&database_url)
        .await
        .expect("connect integration database");
    let schema = unique_schema();
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&mut admin)
        .await
        .expect("create throwaway schema");
    let options = PgConnectOptions::from_str(&database_url)
        .expect("parse database URL")
        .options([("search_path", schema.as_str())]);
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect_with(options)
        .await
        .expect("connect schema");
    sqlx::raw_sql(BASELINE_DDL)
        .execute(&pool)
        .await
        .expect("apply baseline");

    let router = app_messaging_router_with_pool(pool.clone());

    let (status, body) = post_json(
        router.clone(),
        "/app/v3/api/messaging/verification_codes",
        serde_json::json!({
            "channel": "sms",
            "sceneCode": "REGISTER",
            "target": "+8613800000000"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create failed: {body}");
    assert_eq!(body["code"], 0);
    let item = &body["data"]["item"];
    assert_eq!(item["channel"], "sms");
    assert_eq!(item["sceneCode"], "REGISTER");
    assert_eq!(
        item["deliveryStatus"], "queued",
        "no usable provider in a bare schema must stay queued (sending): {body}"
    );
    let code_id = item["codeId"].as_str().expect("codeId").to_string();
    assert!(item["sendRecordId"].as_str().is_some_and(|v| !v.is_empty()));
    // The plaintext code must never be echoed by the create response.
    assert!(body.to_string().find("code\"").is_none() || item.get("code").is_none());

    let record = sqlx::query(
        "SELECT o.body, o.status, o.payload_json FROM messaging_verification_challenge c \
         JOIN messaging_outbound_message o ON o.id = c.outbound_message_id \
         WHERE c.uuid = $1",
    )
    .bind(&code_id)
    .fetch_one(&pool)
    .await
    .expect("send record for challenge");
    assert_eq!(record.get::<String, _>("status"), "queued");
    let payload: serde_json::Value = record.get("payload_json");
    assert_eq!(payload["sceneCode"], "REGISTER");
    assert_eq!(payload["challengeId"], code_id);
    let code = extract_six_digit_code(&record.get::<String, _>("body"));

    // Issuance is bounded per target/scene: three codes per minute pass,
    // the fourth is rate-limited before any provider call.
    let mut code_id = code_id;
    let mut code = code;
    for _ in 0..2 {
        let (status, body) = post_json(
            router.clone(),
            "/app/v3/api/messaging/verification_codes",
            serde_json::json!({
                "channel": "sms",
                "sceneCode": "REGISTER",
                "target": "+8613800000000"
            }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "repeat create failed: {body}");
        code_id = body["data"]["item"]["codeId"]
            .as_str()
            .expect("codeId")
            .to_string();
    }
    let (status, body) = post_json(
        router.clone(),
        "/app/v3/api/messaging/verification_codes",
        serde_json::json!({
            "channel": "sms",
            "sceneCode": "REGISTER",
            "target": "+8613800000000"
        }),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::TOO_MANY_REQUESTS,
        "fourth issuance in a minute must be rate-limited: {body}"
    );
    let latest_record = sqlx::query(
        "SELECT o.body FROM messaging_verification_challenge c \
         JOIN messaging_outbound_message o ON o.id = c.outbound_message_id \
         WHERE c.uuid = $1",
    )
    .bind(&code_id)
    .fetch_one(&pool)
    .await
    .expect("latest send record");
    code = extract_six_digit_code(&latest_record.get::<String, _>("body"));

    let wrong = if code == "000000" { "111111" } else { "000000" };
    let (status, body) = post_json(
        router.clone(),
        "/app/v3/api/messaging/verification_codes/verify",
        serde_json::json!({ "codeId": code_id, "code": wrong }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "wrong-code verify failed: {body}");
    assert_eq!(body["data"]["item"]["verified"], false);
    assert_eq!(body["data"]["item"]["status"], "pending");

    let (status, body) = post_json(
        router.clone(),
        "/app/v3/api/messaging/verification_codes/verify",
        serde_json::json!({ "codeId": code_id, "code": code }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "verify failed: {body}");
    assert_eq!(body["data"]["item"]["verified"], true);
    assert_eq!(body["data"]["item"]["status"], "verified");

    // The messaging pre-check is idempotent; the burn happens when an
    // IAM endpoint consumes the verified challenge.
    let (status, body) = post_json(
        router.clone(),
        "/app/v3/api/messaging/verification_codes/verify",
        serde_json::json!({ "codeId": code_id, "code": code }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["item"]["verified"], true);
    assert_eq!(body["data"]["item"]["status"], "verified");

    // Simulate the IAM-side consumption burn, then the proof is spent.
    sqlx::query(
        "UPDATE messaging_verification_challenge \
         SET status = 'expired', expired_at = CURRENT_TIMESTAMP \
         WHERE uuid = $1",
    )
    .bind(&code_id)
    .execute(&pool)
    .await
    .expect("burn challenge as IAM consumption does");
    let (status, body) = post_json(
        router.clone(),
        "/app/v3/api/messaging/verification_codes/verify",
        serde_json::json!({ "codeId": code_id, "code": code }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["item"]["verified"], false);
    assert_eq!(body["data"]["item"]["status"], "expired");

    let (status, body) = post_json(
        router.clone(),
        "/app/v3/api/messaging/verification_codes",
        serde_json::json!({
            "channel": "pigeon",
            "sceneCode": "REGISTER",
            "target": "+8613800000000"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "bad channel: {body}");

    pool.close().await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&mut admin)
        .await
        .expect("drop throwaway schema");
}
