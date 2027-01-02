# Messaging Technical Architecture

Status: active
Owner: SDKWork maintainers
Application: messaging
Updated: 2027-01-02
Specs: ARCHITECTURE_DECISION_SPEC.md, DOCUMENTATION_SPEC.md

## Document Map

- Cloud push architecture decision: [ADR-20270102-cloud-push-architecture.md](../decisions/ADR-20270102-cloud-push-architecture.md)
- Cloud push requirement: [REQ-2027-0102-cloud-push.md](../../product/requirements/REQ-2027-0102-cloud-push.md)

## 1. Architecture Overview

`sdkwork-messaging` owns the messaging bounded context for in-app notifications, announcements, SMS/email delivery, verification codes, and cloud push. Cloud push is a distinct bounded context inside the module with the isolation hierarchy:

```text
verified SDKWork identity (tenant_id, organization_id)
  └── push application (application_id, app_key)
        └── environment (development | test | production)
              └── server credentials, provider accounts, templates,
                  endpoints, messages, deliveries, receipts, usage
```

The runtime composition is:

```text
HTTP route crates
  ├── backend-api routes (/backend/v3/api/messaging/push/**)  IAM dual token
  ├── app-api routes     (/app/v3/api/messaging/push/**)      IAM dual token
  └── open-api routes    (/messaging/v3/api/push/**)          X-API-Key resolver
          │
          ▼
PushService (sdkwork-messaging-push-service)
  ├── validation, template rendering, targeting, idempotency, dispatch orchestration
  ├── PushSecretCodec (AES-256-GCM via sdkwork-utils-rust)
  ├── PushProviderFactory → sdkwork-open-libs PushProvider adapters
  └── PushStore port
          │
          ▼
PostgresPushStore (sdkwork-messaging-push-repository-sqlx)
          │
          ▼
PostgreSQL messaging_push_* tables (migrations 0018_push_cloud, 0019_push_dispatch_worker, 0020_push_quota_and_rate_limit, 0021_push_retention)
```

## 2. Technology Choices

- Rust 2021 workspace crates aligned with `WEB_BACKEND_SPEC.md` and `RUST_CODE_SPEC.md`.
- Axum + `sdkwork-web-framework` context/resolver pipeline.
- SQLx/PostgreSQL with composite scope predicates and indexed access paths.
- `sdkwork-open-libs` for every third-party provider protocol. The messaging module contains no vendor endpoint, signature, or wire-format implementation.
- `sdkwork-messaging-push-service` depends on the `sdkwork-open` facade and the provider-neutral `sdkwork_open::push` contract.
- Secret storage uses `sdkwork-utils-rust` AES-256-GCM with key id + SHA-256 fingerprint; production requires `SDKWORK_MESSAGING_PUSH_SECRET_ENCRYPTION_KEY`.

## 3. System Boundaries And Modules

| Crate / module | Responsibility |
| --- | --- |
| `sdkwork-messaging-push-service` | Domain models, validation, `PushService` use cases, `PushDispatchWorker` leased scheduled/retry loop, `PushStore`/`PushSecretCodec`/`PushProviderFactory` ports. |
| `sdkwork-messaging-push-repository-sqlx` | PostgreSQL implementation of `PushStore`. |
| `sdkwork-routes-messaging-backend-api` | Console routes under `/backend/v3/api/messaging/push/**` (IAM dual token). |
| `sdkwork-routes-messaging-push-open-api` | Open API routes under `/messaging/v3/api/push/**` with `X-API-Key` resolver and API key scope checks. |
| `sdkwork-routes-messaging-app-api` | App routes under `/app/v3/api/messaging/push/**` for user-owned devices and receipts. |
| `sdkwork-api-messaging-assembly` | Builds `PushService` from the shared PostgreSQL pool, spawns the process-owned dispatch worker, and merges wrappers/routes/manifests. |
| `sdkwork-open-libs` push capability + adapters | Provider-neutral contract, registry, credential field metadata, and official vendor clients (APNs, FCM, HMS, Honor, Xiaomi, OPPO, vivo, Meizu, Web Push, WNS, Amazon SNS, Aliyun Push). |

Boundaries:

- The service layer never imports SQLx or HTTP types.
- Route crates call `PushService` and map errors to `ProblemDetail`.
- `PushStore` receives explicit scope values; no tenant/organization inference occurs in SQL.
- Provider protocol code lives only under `sdkwork-open-libs/crates`.
- Legacy `messaging_push_device` / `messaging_push_message` / `messaging_push_delivery` tables remain untouched for pre-existing contracts; cloud push uses the new `messaging_push_application` family and does not share rows.

## 4. Directory And Package Layout

```text
crates/
  sdkwork-messaging-push-service/
    src/{domain,ports,service,error.rs,lib.rs}
  sdkwork-messaging-push-repository-sqlx/
    src/{lib.rs,store.rs}
  sdkwork-routes-messaging-push-open-api/
    src/{auth.rs,handlers.rs,manifest.rs,paths.rs,lib.rs}
  sdkwork-routes-messaging-backend-api/
    src/push_routes.rs
  sdkwork-routes-messaging-app-api/
    src/push_handlers.rs
sdks/
  sdkwork-messaging-sdk/       # Open API SDK (@sdkwork/messaging-sdk)
database/
  migrations/postgres/0018_push_cloud.{up,down}.sql
  migrations/postgres/0019_push_dispatch_worker.{up,down}.sql
  migrations/postgres/0020_push_quota_and_rate_limit.{up,down}.sql
  migrations/postgres/0021_push_retention.{up,down}.sql
```

## 5. API, SDK, And Data Ownership

- Backend API authority: `sdkwork-messaging-backend-api`; console push operations use the existing `messaging.pushMessages.get/post` permission pair.
- App API authority: `sdkwork-messaging-app-api`; app push routes use the existing dual-token context. Device ownership is the authenticated user (`user:<IAM userId>`), enforced on read/write/delete and receipts.
- Open API authority: `sdkwork-messaging-open-api`, prefix `/messaging/v3/api`, family `sdkwork-messaging-sdk`, generated with `--standard-profile sdkwork-v3` as a custom API-key SDK. Credential scopes are `push.read` and `push.send`.
- Idempotency: `pushMessages.send` / `pushCloud.messages.send` require `Idempotency-Key`; unique `(tenant, organization, application, environment, idempotency_key)` guarantees replay returns the original message.
- Data: all cloud push tables are keyed by the four-part scope. Provider credentials and endpoint tokens are stored as ciphertext + key id + fingerprint; list/read DTOs never include token or secret plaintext. A server key plaintext is returned only by create/rotate.

## 6. Security, Privacy, And Observability

- Tenant/organization/application/environment scope comes from the verified credential record or IAM context; path/body fields never select ambient scope.
- Server keys use `pushsk_<prefix>.<secret>`, SHA-256 hashed with constant-time comparison; prefixes are unique for lookup; revocation is immediate.
- Provider secrets are validated by constructing the open-libs adapter before persistence; invalid credentials are rejected at configuration time.
- SSRF-sensitive provider endpoint overrides (`apiOrigin`, `tokenUrl`, `endpoint`) accept only HTTPS (loopback HTTP allowed only for local tests). Web Push endpoints require HTTPS except loopback; WNS channel URIs must be under `notify.windows.com`.
- Provider error messages are bounded and never include tokens. Tokens invalidated by provider rejection are moved to `invalidated` and excluded from future targeting.
- Usage metrics: `message.accepted`, `delivery.sent`, `delivery.failed`, `delivery.delivered`, `delivery.opened`, aggregated by month per scope. Per-environment monthly quotas and per-minute rate limits are reserved atomically inside the message-acceptance transaction; rate windows use `metric = 'rate.minute'` in `messaging_push_usage` and are pruned per scope, while excess sends return `429`/`42901`.
- Billing reconciliation export: `GET .../usage/export?period=YYYY-MM` on both console and Open API returns monthly totals plus a zero-filled UTC daily breakdown (messages, deliveries, delivered, failed) using fixed grouped queries, bounded to the 31 days of the requested month.
- Dashboards aggregate messages/deliveries by provider, platform, and status without per-row enrichment.

## 7. Deployment And Runtime Topology

- No new process is required: the existing messaging standalone gateway and cloud deployment mount the API assembly.
- `PushService` is constructed from the shared PostgreSQL pool. The default transport is `reqwest` with a 10-second timeout.
- Database lifecycle applies baseline/migrations and seeds through `sdkwork-messaging-database-host`.
- In production, set `SDKWORK_MESSAGING_PUSH_SECRET_ENCRYPTION_KEY`; missing key fails secret operations closed.
- The API host spawns the durable push worker by default (`SDKWORK_MESSAGING_PUSH_WORKER_ENABLED=true`). It polls every `SDKWORK_MESSAGING_PUSH_WORKER_POLL_MS` (default 1000), claims up to `SDKWORK_MESSAGING_PUSH_WORKER_BATCH_SIZE` (default 50) scheduled messages and deliveries per cycle with `FOR UPDATE SKIP LOCKED` and expiring leases, and bounds each cycle by `SDKWORK_MESSAGING_PUSH_WORKER_CYCLE_TIMEOUT_SECS` (default 60). Every `SDKWORK_MESSAGING_PUSH_WORKER_RETENTION_SWEEP_SECS` (default 60) it deletes a bounded batch of terminal messages past each environment's `messageRetentionDays` window; delivery/receipt foreign keys cascade so no orphan rows remain while monthly usage is retained for billing. Multiple replicas can safely run workers concurrently.
- Immediate sends stay on the request path with bounded concurrency (8) and two quick attempts; retryable failures re-enter the durable queue with exponential backoff (30s–240s) up to five total attempts.

## 8. Architecture Decision Index

- [ADR-20270102-cloud-push-architecture.md](../decisions/ADR-20270102-cloud-push-architecture.md)

## 9. Verification

```bash
cargo test -p sdkwork-messaging-push-service
cargo check -p sdkwork-messaging-push-repository-sqlx -p sdkwork-routes-messaging-push-open-api -p sdkwork-routes-messaging-backend-api -p sdkwork-routes-messaging-app-api -p sdkwork-api-messaging-assembly
node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .
node ../sdkwork-specs/tools/check-api-response-envelope.mjs --workspace .
node ../sdkwork-specs/tools/check-open-libs-standard.mjs --root .
node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .
node ../sdkwork-specs/tools/check-database-framework-standard.mjs --root .
node scripts/messaging-governance.test.mjs
node tests/messaging-migration-contract.test.mjs
```
