//! HTTP-level regression for the notification record/dashboard routes.
//!
//! Store-level tests cannot catch route-path, query-extractor, envelope, or
//! middleware-context mistakes, so this test drives the real axum router with a
//! real PostgreSQL store.

use std::str::FromStr;
use std::sync::Arc;

use axum::body::{to_bytes, Body};
use axum::http::{header, Request, StatusCode};
use sdkwork_routes_messaging_backend_api::{
    admin_messaging_router_with_store, MessagingAdminStore, MessagingAdminSubject,
    PostgresMessagingAdminStore,
};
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
        "sdkwork_messaging_http_{}_{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default(),
        std::process::id(),
    )
}

fn subject() -> MessagingAdminSubject {
    MessagingAdminSubject {
        tenant_id: 100001,
        organization_id: 0,
        operator_id: Some(9001),
    }
}

fn request_context(path: &str) -> WebRequestContext {
    let principal = WebRequestPrincipal::builder()
        .tenant_id("100001")
        .organization_id(Some("0".to_owned()))
        .user_id("9001")
        .app_id("cloud-router")
        .build();
    WebRequestContext {
        request_id: ServerRequestId("http-regression-request".to_owned()),
        api_surface: WebApiSurface::BackendApi,
        auth_mode: WebAuthMode::DualToken,
        transport: WebTransportFacts {
            path: path.to_owned(),
            method: "GET".to_owned(),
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

async fn get_json(
    router: axum::Router,
    path: &str,
) -> (StatusCode, serde_json::Value, axum::http::HeaderMap) {
    let mut request = Request::builder()
        .uri(path)
        .method("GET")
        .body(Body::empty())
        .expect("build request");
    request.extensions_mut().insert(request_context(path));
    let response = router.oneshot(request).await.expect("route response");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body");
    let value = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, value, headers)
}

#[tokio::test]
#[ignore = "requires SDKWORK_MESSAGING_TEST_DATABASE_URL (PostgreSQL)"]
async fn send_record_and_dashboard_routes_return_the_contract_envelope() {
    use sdkwork_routes_messaging_backend_api::ports::SendOutboundMessageCommand;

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
    let store = Arc::new(PostgresMessagingAdminStore::new(pool.clone()));
    let subject = subject();
    let now = chrono::Utc::now();

    let email = store
        .send_outbound_message(
            &subject,
            &SendOutboundMessageCommand {
                channel: "email".to_owned(),
                target: "user@example.com".to_owned(),
                subject: Some("Verification code".to_owned()),
                body: "<p>Your code is 123456</p>".to_owned(),
                payload: None,
                scenario: Some("verification_code".to_owned()),
                template_code: Some("verification_code".to_owned()),
                provider: None,
            },
            "http-email-1",
        )
        .await
        .expect("create email record");
    let sms = store
        .send_outbound_message(
            &subject,
            &SendOutboundMessageCommand {
                channel: "sms".to_owned(),
                target: "+8613800000000".to_owned(),
                subject: None,
                body: "Campaign".to_owned(),
                payload: None,
                scenario: Some("marketing".to_owned()),
                template_code: None,
                provider: None,
            },
            "http-sms-1",
        )
        .await
        .expect("create sms record");
    // `send_outbound_message` now records the first delivery attempt
    // itself (queued, before any provider call); simulate the provider
    // outcome by updating that row, exactly as dispatch does.
    let email_attempt_id: i64 = sqlx::query_scalar(
        "SELECT id FROM messaging_outbound_delivery \
         WHERE outbound_message_id = $1 ORDER BY id LIMIT 1",
    )
    .bind(email.id.parse::<i64>().unwrap())
    .fetch_one(&pool)
    .await
    .expect("recorded email attempt");
    sqlx::query(
        "UPDATE messaging_outbound_delivery \
         SET provider = 'enterprise_mail', provider_message_id = 'exmail-http', \
             status = 'delivered', sent_at = $2, delivered_at = $2, updated_at = $2 \
         WHERE id = $1",
    )
    .bind(email_attempt_id)
    .bind(now - chrono::Duration::minutes(2))
    .execute(&pool)
    .await
    .expect("advance email attempt");
    let sms_attempt_id: i64 = sqlx::query_scalar(
        "SELECT id FROM messaging_outbound_delivery \
         WHERE outbound_message_id = $1 ORDER BY id LIMIT 1",
    )
    .bind(sms.id.parse::<i64>().unwrap())
    .fetch_one(&pool)
    .await
    .expect("recorded sms attempt");
    sqlx::query(
        "UPDATE messaging_outbound_delivery \
         SET provider = 'tencent', status = 'failed', error_code = 'SMS_1001', \
             error_message = 'template not approved', failed_at = $2, updated_at = $2 \
         WHERE id = $1",
    )
    .bind(sms_attempt_id)
    .bind(now - chrono::Duration::minutes(1))
    .execute(&pool)
    .await
    .expect("advance sms attempt");
    sqlx::query("UPDATE messaging_outbound_message SET status = 'delivered' WHERE id = $1")
        .bind(email.id.parse::<i64>().unwrap())
        .execute(&pool)
        .await
        .expect("advance email status");
    sqlx::query("UPDATE messaging_outbound_message SET status = 'failed' WHERE id = $1")
        .bind(sms.id.parse::<i64>().unwrap())
        .execute(&pool)
        .await
        .expect("advance sms status");

    let router = admin_messaging_router_with_store(store.clone());

    let (status, body, _headers) = get_json(
        router.clone(),
        "/backend/v3/api/messaging/email/send_records?status=delivered&page=1&page_size=20",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["code"], 0);
    assert!(body["traceId"].is_string());
    assert_eq!(body["data"]["items"][0]["provider"], "enterprise_mail");
    assert_eq!(body["data"]["items"][0]["scenario"], "verification_code");
    assert_eq!(
        body["data"]["items"][0]["bodyPreview"],
        "Your code is 123456"
    );
    assert_eq!(body["data"]["pageInfo"]["totalItems"], "1");

    let (status, body, _) = get_json(
        router.clone(),
        &format!("/backend/v3/api/messaging/email/send_records/{}", email.id),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["code"], 0);
    assert_eq!(body["data"]["item"]["id"], email.id);
    assert_eq!(
        body["data"]["item"]["attempts"][0]["provider"],
        "enterprise_mail"
    );
    assert_eq!(body["data"]["item"]["body"], "<p>Your code is 123456</p>");
    assert_eq!(body["data"]["item"]["bodyText"], "Your code is 123456");
    // The detail exposes the full send parameters, not just the body.
    assert_eq!(
        body["data"]["item"]["payload"]["scenario"],
        "verification_code"
    );
    assert_eq!(
        body["data"]["item"]["payload"]["templateCode"],
        "verification_code"
    );

    let (status, body, _) = get_json(
        router.clone(),
        "/backend/v3/api/messaging/sms/send_records?status=failed",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["items"][0]["provider"], "tencent");
    assert_eq!(body["data"]["items"][0]["errorCode"], "SMS_1001");

    let (status, body, _headers) = get_json(
        router.clone(),
        "/backend/v3/api/messaging/dashboard?range=7",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["code"], 0);
    assert_eq!(body["data"]["item"]["rangeDays"], 7);
    assert_eq!(body["data"]["item"]["totals"]["total"], 2);
    assert_eq!(body["data"]["item"]["totals"]["delivered"], 1);
    assert_eq!(body["data"]["item"]["totals"]["failed"], 1);
    assert_eq!(body["data"]["item"]["trend"].as_array().unwrap().len(), 7);

    let (status, body, headers) = get_json(
        router.clone(),
        "/backend/v3/api/messaging/email/send_records?from=not-a-date",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        headers.get(header::CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );
    assert_eq!(body["code"], 40003);

    let (status, body, headers) = get_json(
        router.clone(),
        "/backend/v3/api/messaging/dashboard?range=0",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        headers.get(header::CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );
    assert_eq!(body["code"], 40003);

    let (status, body, _) = get_json(
        router.clone(),
        "/backend/v3/api/messaging/sms/send_records?status=bogus",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], 40003);

    let (status, body, headers) = get_json(
        router.clone(),
        "/backend/v3/api/messaging/email/send_records?page=abc",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        headers.get(header::CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );
    assert_eq!(body["code"], 40003);

    let (status, body, _) = get_json(
        router.clone(),
        "/backend/v3/api/messaging/dashboard?range=abc",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], 40003);

    let (status, _, _) = get_json(
        router.clone(),
        &format!("/backend/v3/api/messaging/sms/send_records/{}", email.id),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Missing authenticated context is a ProblemDetail response, not a bare
    // JSON error.
    let request = Request::builder()
        .uri("/backend/v3/api/messaging/email/send_records")
        .method("GET")
        .body(Body::empty())
        .expect("build unauthenticated request");
    let response = router
        .clone()
        .oneshot(request)
        .await
        .expect("unauthenticated response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(
        response.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/problem+json"
    );

    pool.close().await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&mut admin)
        .await
        .expect("drop throwaway schema");
}

fn spawn_mock_smtp_server() -> (u16, std::sync::Arc<std::sync::Mutex<String>>) {
    use std::io::{BufRead, BufReader, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind mock smtp");
    let port = listener.local_addr().expect("mock smtp addr").port();
    let captured = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let captured_sink = captured.clone();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
            let mut seen = String::new();
            let mut write_line = |line: &str| {
                let _ = stream.write_all(format!("{line}\r\n").as_bytes());
                let _ = stream.flush();
            };
            write_line("220 mock.smtp ready");
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        seen.push_str(&line);
                        let upper = line.to_ascii_uppercase();
                        if upper.starts_with("EHLO") || upper.starts_with("HELO") {
                            write_line("250 mock.smtp");
                        } else if upper.starts_with("MAIL FROM") || upper.starts_with("RCPT TO") {
                            write_line("250 OK");
                        } else if upper.trim() == "DATA" {
                            write_line("354 End data with <CR><LF>.<CR><LF>");
                            loop {
                                line.clear();
                                match reader.read_line(&mut line) {
                                    Ok(0) | Err(_) => break,
                                    Ok(_) => {
                                        seen.push_str(&line);
                                        if line.trim() == "." {
                                            break;
                                        }
                                    }
                                }
                            }
                            write_line("250 queued");
                        } else if upper.starts_with("QUIT") {
                            write_line("221 Bye");
                            break;
                        } else {
                            write_line("250 OK");
                        }
                    }
                }
            }
            *captured_sink.lock().expect("capture lock") = seen;
        }
    });
    (port, captured)
}

async fn setup_isolated_schema() -> (PgConnection, sqlx::PgPool, String) {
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
    (admin, pool, schema)
}

async fn drop_isolated_schema(admin: &mut PgConnection, pool: &sqlx::PgPool, schema: &str) {
    pool.close().await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&mut *admin)
        .await
        .expect("drop throwaway schema");
}

/// A record queued because its provider was not configured yet can be
/// redispatched after configuration, appending a second delivery
/// attempt that flips the record to `sent`.
#[tokio::test]
#[ignore = "requires SDKWORK_MESSAGING_TEST_DATABASE_URL (PostgreSQL)"]
async fn redispatch_queued_email_record_after_provider_configuration() {
    use sdkwork_routes_messaging_backend_api::ports::SendOutboundMessageCommand;

    let (mock_port, captured) = spawn_mock_smtp_server();
    let (mut admin, pool, schema) = setup_isolated_schema().await;
    let store = Arc::new(PostgresMessagingAdminStore::new(pool.clone()));
    let subject = subject();

    let queued = store
        .send_outbound_message(
            &subject,
            &SendOutboundMessageCommand {
                channel: "email".to_owned(),
                target: "user@example.com".to_owned(),
                subject: Some("Your verification code".to_owned()),
                body: "<p>Your code is 654321</p>".to_owned(),
                payload: None,
                scenario: Some("verification_code".to_owned()),
                template_code: None,
                provider: Some("smtp".to_owned()),
            },
            "redispatch-first-1",
        )
        .await
        .expect("initial queued send");
    assert_eq!(queued.status, "queued");

    sqlx::query(
        "INSERT INTO messaging_email_account \
         (id, uuid, tenant_id, organization_id, name, provider, config_json, enabled) \
         VALUES (940000000001, 'test-redispatch-account', $1, $2, 'Mock SMTP', 'smtp', $3, TRUE)",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(serde_json::json!({
        "transport": "smtp",
        "host": "127.0.0.1",
        "port": mock_port.to_string(),
        "encryption": "none"
    }))
    .execute(&pool)
    .await
    .expect("insert smtp account");
    sqlx::query(
        "INSERT INTO messaging_email_sender \
         (id, uuid, tenant_id, organization_id, account_id, from_address, from_name, enabled) \
         VALUES (940000000002, 'test-redispatch-sender', $1, $2, 940000000001, \
                 'no-reply@example.com', 'SDKWork', TRUE)",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .execute(&pool)
    .await
    .expect("insert email sender");

    let redispatched = store
        .redispatch_send_record(
            &subject,
            "email",
            queued.id.parse::<i64>().expect("numeric record id"),
        )
        .await
        .expect("redispatch queued record");
    assert_eq!(redispatched.status, "sent");

    let attempt_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(1) FROM messaging_outbound_delivery WHERE outbound_message_id = $1",
    )
    .bind(queued.id.parse::<i64>().unwrap())
    .fetch_one(&pool)
    .await
    .expect("count attempts");
    assert_eq!(attempt_count, 2);

    let captured_data = captured.lock().expect("capture lock").clone();
    assert!(
        captured_data.contains("654321"),
        "redispatched smtp data must carry the body: {captured_data}"
    );

    drop_isolated_schema(&mut admin, &pool, &schema).await;
}

/// A missing provider template binding must not reject the send before
/// recording: the record exists and its delivery attempt carries the
/// failure.
#[tokio::test]
#[ignore = "requires SDKWORK_MESSAGING_TEST_DATABASE_URL (PostgreSQL)"]
async fn missing_template_binding_still_records_outbound_message() {
    use sdkwork_routes_messaging_backend_api::ports::SendOutboundMessageCommand;

    let (mut admin, pool, schema) = setup_isolated_schema().await;
    let store = Arc::new(PostgresMessagingAdminStore::new(pool.clone()));
    let subject = subject();

    sqlx::query(
        "INSERT INTO messaging_template \
         (id, uuid, tenant_id, organization_id, channel, template_code, name, content, status) \
         VALUES (950000000001, 'test-template-row', $1, $2, 'sms', 'verification_code', \
                 'Verification code', 'Your code is {{code}}', 'active')",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .execute(&pool)
    .await
    .expect("insert template row");

    // Fully credentialed aliyun account — dispatch reaches template
    // binding resolution, which has no synced binding to resolve.
    use sdkwork_routes_messaging_backend_api::application::messaging_secret_codec::{
        AesGcmMessagingSecretCodec, MessagingSecretCodec, MessagingSecretContext,
    };
    let codec = AesGcmMessagingSecretCodec::new(
        "dev-local",
        b"sdkwork-messaging-dev-master-secret-do-not-use-in-prod",
    );
    let encoded = codec
        .encode(
            &MessagingSecretContext {
                tenant_id: subject.tenant_id,
                organization_id: subject.organization_id,
                channel: "sms".to_owned(),
            },
            "testSecret",
        )
        .expect("encode aliyun secret");
    sqlx::query(
        "INSERT INTO messaging_sms_account \
         (id, uuid, tenant_id, organization_id, name, provider, config_json, \
          secret_ciphertext, secret_key_id, enabled) \
         VALUES (950000000002, 'test-aliyun-account', $1, $2, 'Mock Aliyun', 'aliyun', $3, $4, $5, TRUE)",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(serde_json::json!({
        "accessKeyId": "testAK",
        "region": "cn-hangzhou",
        "endpoint": "https://dysmsapi.aliyuncs.com"
    }))
    .bind(&encoded.ciphertext)
    .bind(&encoded.key_id)
    .execute(&pool)
    .await
    .expect("insert aliyun account");
    sqlx::query(
        "INSERT INTO messaging_sms_signature \
         (id, uuid, tenant_id, organization_id, account_id, sign_name, enabled) \
         VALUES (950000000003, 'test-aliyun-signature', $1, $2, 950000000002, 'SDKWork', TRUE)",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .execute(&pool)
    .await
    .expect("insert aliyun signature");

    let sent = store
        .send_outbound_message(
            &subject,
            &SendOutboundMessageCommand {
                channel: "sms".to_owned(),
                target: "+8613800000000".to_owned(),
                subject: None,
                body: "Your code is 123456".to_owned(),
                payload: None,
                scenario: Some("verification_code".to_owned()),
                template_code: Some("verification_code".to_owned()),
                provider: Some("aliyun".to_owned()),
            },
            "binding-missing-1",
        )
        .await
        .expect("send must be recorded even without a synced binding");
    assert_eq!(sent.id.is_empty(), false);
    assert_eq!(
        sent.status, "failed",
        "missing binding must fail the delivery attempt, recorded"
    );

    let delivery = sqlx::query(
        "SELECT status, error_code FROM messaging_outbound_delivery \
         WHERE outbound_message_id = $1 ORDER BY id DESC LIMIT 1",
    )
    .bind(sent.id.parse::<i64>().unwrap())
    .fetch_one(&pool)
    .await
    .expect("delivery row");
    assert_eq!(delivery.get::<String, _>("status"), "failed");
    assert_eq!(
        delivery.get::<String, _>("error_code"),
        "provider_template_not_configured"
    );

    drop_isolated_schema(&mut admin, &pool, &schema).await;
}

/// With an SMTP account configured, an admin email send dispatches over
/// SMTP and the recorded delivery flips to `sent` with the provider
/// recorded — the record existed (queued) before the call.
#[tokio::test]
#[ignore = "requires SDKWORK_MESSAGING_TEST_DATABASE_URL (PostgreSQL)"]
async fn email_dispatch_via_smtp_records_sent() {
    use std::io::{BufRead, BufReader, Write};

    use sdkwork_routes_messaging_backend_api::ports::SendOutboundMessageCommand;

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind mock smtp");
    let mock_port = listener.local_addr().expect("mock smtp addr").port();
    let captured = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let captured_sink = captured.clone();
    std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
            let mut seen = String::new();
            let mut write_line = |line: &str| {
                let _ = stream.write_all(format!("{line}\r\n").as_bytes());
                let _ = stream.flush();
            };
            write_line("220 mock.smtp ready");
            let mut line = String::new();
            loop {
                line.clear();
                match reader.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        seen.push_str(&line);
                        let upper = line.to_ascii_uppercase();
                        if upper.starts_with("EHLO") || upper.starts_with("HELO") {
                            write_line("250 mock.smtp");
                        } else if upper.starts_with("MAIL FROM") || upper.starts_with("RCPT TO") {
                            write_line("250 OK");
                        } else if upper.trim() == "DATA" {
                            write_line("354 End data with <CR><LF>.<CR><LF>");
                            loop {
                                line.clear();
                                match reader.read_line(&mut line) {
                                    Ok(0) | Err(_) => break,
                                    Ok(_) => {
                                        seen.push_str(&line);
                                        if line.trim() == "." {
                                            break;
                                        }
                                    }
                                }
                            }
                            write_line("250 queued");
                        } else if upper.starts_with("QUIT") {
                            write_line("221 Bye");
                            break;
                        } else {
                            write_line("250 OK");
                        }
                    }
                }
            }
            *captured_sink.lock().expect("capture lock") = seen;
        }
    });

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
    let store = Arc::new(PostgresMessagingAdminStore::new(pool.clone()));
    let subject = subject();

    sqlx::query(
        "INSERT INTO messaging_email_account \
         (id, uuid, tenant_id, organization_id, name, provider, config_json, enabled) \
         VALUES (930000000001, 'test-smtp-account', $1, $2, 'Mock SMTP', 'smtp', $3, TRUE)",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(serde_json::json!({
        "transport": "smtp",
        "host": "127.0.0.1",
        "port": mock_port.to_string(),
        "encryption": "none"
    }))
    .execute(&pool)
    .await
    .expect("insert smtp account");
    sqlx::query(
        "INSERT INTO messaging_email_sender \
         (id, uuid, tenant_id, organization_id, account_id, from_address, from_name, enabled) \
         VALUES (930000000002, 'test-smtp-sender', $1, $2, 930000000001, \
                 'no-reply@example.com', 'SDKWork', TRUE)",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .execute(&pool)
    .await
    .expect("insert email sender");
    sqlx::query(
        "INSERT INTO messaging_email_send_rule \
         (id, uuid, tenant_id, organization_id, scenario, chain_json, enabled) \
         VALUES (930000000003, 'test-smtp-rule', $1, $2, 'verification_code', $3, TRUE)",
    )
    .bind(subject.tenant_id)
    .bind(subject.organization_id)
    .bind(serde_json::json!([{ "id": "930000000002", "enabled": true }]))
    .execute(&pool)
    .await
    .expect("insert email send rule");

    let sent = store
        .send_outbound_message(
            &subject,
            &SendOutboundMessageCommand {
                channel: "email".to_owned(),
                target: "user@example.com".to_owned(),
                subject: Some("Your verification code".to_owned()),
                body: "<p>Your code is 654321</p>".to_owned(),
                payload: None,
                scenario: Some("verification_code".to_owned()),
                template_code: None,
                provider: None,
            },
            "smtp-dispatch-1",
        )
        .await
        .expect("send email record");
    assert_eq!(sent.status, "sent", "email dispatch must flip to sent");

    let delivery_status: String = sqlx::query_scalar(
        "SELECT status FROM messaging_outbound_delivery WHERE outbound_message_id = $1 \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(sent.id.parse::<i64>().unwrap())
    .fetch_one(&pool)
    .await
    .expect("delivery row");
    assert_eq!(delivery_status, "sent");

    let captured_data = captured.lock().expect("capture lock").clone();
    assert!(
        captured_data.contains("654321"),
        "smtp data must carry the body: {captured_data}"
    );
    assert!(
        captured_data.contains("RCPT TO:<user@example.com>"),
        "smtp envelope must target the recipient: {captured_data}"
    );

    pool.close().await;
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&mut admin)
        .await
        .expect("drop throwaway schema");
}
