# ADR-20270102: Cloud Push Bounded Context

Status: accepted
Requirement: REQ-2027-0102
Owner: messaging-platform
Date: 2027-01-02
Specs: DOMAIN_SPEC.md, API_SPEC.md, DATABASE_SPEC.md, MULTI_TENANT_SPEC.md, OPEN_LIBS_SPEC.md, WEB_BACKEND_SPEC.md, SECURITY_SPEC.md

## Context

The messaging module had a legacy tenant/organization push message log with no device registration API, no environment model, no provider credentials, and only enum placeholders (`apns`, `fcm`, `web_push`, `vendor`). Commercial cloud push requires customer-owned applications and environments, isolated provider credentials, broad device/vendor coverage, device lifecycle, retries, receipts, metering, and server-to-server credentials while keeping all third-party protocols in `sdkwork-open-libs`.

## Decision

### 1. Isolated bounded context and schema

Cloud push is a new bounded context within `sdkwork-messaging`. It owns `messaging_push_application`, `messaging_push_environment`, `messaging_push_credential`, `messaging_push_provider_account`, `messaging_push_endpoint`, `messaging_push_template`, `messaging_push_message`, `messaging_push_delivery`, `messaging_push_receipt`, and `messaging_push_usage`. Every table includes `(tenant_id, organization_id, application_id, environment)`; organization is the IAM login scope sentinel (`0` for TENANT logins).

The legacy `messaging_push_device` / `messaging_push_message` / `messaging_push_delivery` tables remain untouched to avoid breaking deployed app contracts; new APIs use only the new tables.

### 2. API surfaces

| Surface | Prefix | Credential | Purpose |
| --- | --- | --- | --- |
| Backend API | `/backend/v3/api/messaging/push/**` | IAM dual token | Console: applications, environments, credentials, provider accounts, messages, templates, devices, stats, usage |
| Open API | `/messaging/v3/api/push/**` | `X-API-Key: pushsk_...` | Server integrations: devices, templates, messages, deliveries, usage |
| App API | `/app/v3/api/messaging/push/**` | IAM dual token | User-owned device registration/update/unregister and receipts |

Open API authority is `sdkwork-messaging-open-api`; SDK family is `sdkwork-messaging-sdk` generated with `sdkwork-v3` custom API-key profile. Credential scopes are `push.read` and `push.send`.

### 3. Provider integration

All vendor protocols live in `sdkwork-open-libs`:

- capability crate `sdkwork-open-push`: neutral message/result types, `PushProvider` trait, provider registry with platforms/device types/credential fields;
- adapters: APNs (`sdkwork-open-apple`), FCM (`sdkwork-open-google`), Huawei HMS (`sdkwork-open-huawei`), Honor (`sdkwork-open-honor`), Xiaomi (`sdkwork-open-xiaomi`), OPPO (`sdkwork-open-oppo`), vivo (`sdkwork-open-vivo`), Meizu (`sdkwork-open-meizu`), Web Push (`sdkwork-open-webpush`), WNS (`sdkwork-open-wns`), Amazon SNS (`sdkwork-open-aws`), Aliyun Push (`sdkwork-open-aliyun`).

The messaging service validates config by constructing the adapter and calls the neutral trait. Provider enums are not persisted as database CHECK constraints so new open-libs providers do not require a schema migration.

### 4. Delivery and idempotency

- Sending requires `Idempotency-Key`; unique scope+key returns the original message.
- Target types: `all`, `user`, `users`, `topic`, `device`, `devices`; explicit lists are capped at 1000 and fan-out at 5000 endpoints.
- Messages and queued deliveries are persisted before dispatch. Immediate sends are dispatched inline with bounded concurrency (8) and two quick attempts; retryable failures are then handed to the durable delivery queue with exponential backoff (30s, 60s, 120s, 240s) up to five total attempts.
- Durable scheduled sends and retries are executed by the `PushDispatchWorker` loop (`PushService::run_dispatch_cycle`) running in the messaging API host. `0019_push_dispatch_worker` adds lease and retry columns plus due indexes. Claims use `FOR UPDATE SKIP LOCKED` with expiring leases, so multiple API replicas can run workers safely without duplicate claims. A scheduled message resolves its target at dispatch time, materializes queued deliveries atomically, and completes as `failed` (`no_active_targets`) when nothing matches.
- Worker settings: `SDKWORK_MESSAGING_PUSH_WORKER_ENABLED` (default true), `SDKWORK_MESSAGING_PUSH_WORKER_POLL_MS`, `SDKWORK_MESSAGING_PUSH_WORKER_BATCH_SIZE`, and `SDKWORK_MESSAGING_PUSH_WORKER_CYCLE_TIMEOUT_SECS`.
- Provider token invalidation marks the endpoint `invalidated` and removes it from future targeting.
- Receipts are unique per `(delivery, event_type)` and advance delivery/message counters.
- Message statuses: `accepted`, `scheduled`, `sending`, `queued`, `sent`, `partial`, `failed`, `cancelled`, `expired`.

### 4.1 Commercial quotas and rate limits

- Each environment carries `monthly_message_quota` and `rate_limit_per_minute` (`0` = unlimited), updated through the console environment PATCH endpoint (`pushCloud.environments.update`) with decimal int64 string wire fields per `API_SPEC.md` §13.6.
- Rate limiting and monthly quota reservation are atomic with message acceptance in `PostgresPushStore::create_message`: a per-minute counter (`metric = 'rate.minute'`, period `YYYY-MM-DDTHH:MM`) and the monthly `message.accepted` counter are reserved inside the message transaction using `ON CONFLICT ... WHERE` guards. Rejections map to HTTP `429` / `ProblemDetail.code = 42901` and roll back message/delivery inserts and rate consumption.
- Rate minute buckets reuse `messaging_push_usage`; migration `0020_push_quota_and_rate_limit` widens `period` to `VARCHAR(32)`. Older rate buckets for the scope are pruned on successful send acceptance; monthly usage reporting ignores rate metrics.
- Scheduled sends consume quota at acceptance time, not at worker dispatch time, so retries and delayed dispatch never double-charge a plan.
- Each environment also carries `message_retention_days` (`0..=3650`, `0` unlimited). The worker performs a bounded retention sweep every `SDKWORK_MESSAGING_PUSH_WORKER_RETENTION_SWEEP_SECS` (default 60), deleting terminal messages (`sent`, `partial`, `failed`, `cancelled`, `expired`) older than the environment's window. Migration `0021_push_retention` makes delivery and receipt foreign keys `ON DELETE CASCADE` and adds a retention index, so related deliveries and receipts are removed atomically without orphan rows; monthly usage counters are retained for billing.

### 4.2 Billing usage export

- Console and server-to-server surfaces expose `GET .../usage/export?period=YYYY-MM` (`pushCloud.usage.export` / `pushUsage.export`) returning a bounded monthly usage report: totals (`accepted`, `sent`, `delivered`, `failed`, `opened`) plus per-day message/delivery/delivered/failed rows covering every day of the month in UTC.
- The export is scoped by the verified console subject or API key, uses at most two grouped SQL queries (messages and deliveries) plus the usage read, and never fans out per day or per row. Rows are capped at 31 days, fitting synchronous P0/P1 latency; async file exports and invoice-provider integration remain follow-up work.

### 5. Credentials and secrets

- Server key format `pushsk_<prefix>.<secret>`; only SHA-256 hash and lookup prefix are stored; plaintext is returned once on create/rotate.
- Provider secrets and device tokens are encrypted with AES-256-GCM (`SDKWORK_MESSAGING_PUSH_SECRET_ENCRYPTION_KEY` required in production) and never returned.
- Platform/device/provider compatibility is validated against the open-libs registry at registration time.
- App API endpoints are owned by `user:<IAM userId>` and cannot be read, modified, unregistered, or used for receipts by another user.

## Consequences

- New provider protocols are added in `sdkwork-open-libs` and automatically appear in the console catalog.
- Scheduled sends and retryable failures survive process restarts through the leased dispatch queue; delivery is at-least-once, so clients should treat duplicate receipts/messages idempotently.
- Provider callback/receipt webhooks are deferred until signature-verifying webhook helpers are exposed by the owning open-libs platform crates; client receipts are supported now.
- The admin console includes a cloud push operations page (`@sdkwork/messaging-pc-admin-notify` `PushConsolePage`, screen `push`, route `/admin/notify/push`) mounted by the cloudrouter admin host, covering application/environment selection, delivery KPIs, monthly usage, device listing/unregister, server API key create/rotate/revoke with one-time plaintext display, provider accounts, templates, recent messages, environment quota/rate-limit/retention editing, application creation, provider account create/edit/toggle/delete from the open-libs catalog (including optional secret rotation and default-account flag), template create/edit/delete with optimistic version handling and live variable preview, and message sending with generated idempotency keys.
- Remaining product phases: provider callback webhooks, async bulk file export/invoice integration, template test-send regression tooling, topic subscription management, and audience segmentation.
