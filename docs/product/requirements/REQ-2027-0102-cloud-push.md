# REQ-2027-0102: Multi-Tenant Cloud Push

Status: accepted
Owner: messaging-platform
Date: 2027-01-02
Product authority: [Messaging PRD](../prd/PRD.md)
Architecture: [ADR-20270102](../../architecture/decisions/ADR-20270102-cloud-push-architecture.md)

## Goal

Provide a commercial multi-tenant cloud push capability inside `sdkwork-messaging` covering application/environment isolation, server credentials, official vendor adapters through `sdkwork-open-libs`, device lifecycle across all supported device classes, template-based sending, idempotency, bounded fan-out, receipts, usage, and dashboards.

## Acceptance Criteria

### Isolation and applications

1. Applications are tenant/organization scoped with a stable `appKey`; creation atomically creates `development`, `test`, and `production` environments.
2. Every cloud push table and query binds `(tenant_id, organization_id, application_id, environment)`; missing scope never widens access.
3. Disabled applications/environments reject sends, registrations, receipts, and credential authentication.
4. Provider account configuration is scoped to one application/environment and supports one default account per provider.

### Credentials and secrets

5. Console can create, rotate, and revoke server keys; create/rotate returns plaintext once; list never returns key material.
6. Open API authenticates `X-API-Key` and enforces `push.read` / `push.send` scopes.
7. Provider secrets and device tokens are encrypted at rest with AES-256-GCM and never returned by any API.
8. Production fails secret operations closed when `SDKWORK_MESSAGING_PUSH_SECRET_ENCRYPTION_KEY` is missing.

### Devices and provider coverage

9. Endpoints carry external user id, unique device key, platform, device type, provider, encrypted token, locale/timezone/version, enabled/opt-in, status, and topics.
10. Registration validates provider support via the open-libs registry; unsupported provider/platform/device combinations are rejected.
11. Supported providers: APNs, FCM, Huawei Push Kit, Honor Push Kit, Xiaomi MiPush, OPPO Push, vivo Push, Meizu Flyme Push, Web Push (VAPID/aes128gcm), WNS, Amazon SNS, Alibaba Cloud Mobile Push.
12. App users can only read/update/unregister endpoints owned by `user:<IAM userId>` and can only submit receipts for their own endpoint.

### Messaging and delivery

13. Message targets support all, user, users, topic, device, and devices; explicit lists are capped at 1000; fan-out capping is enforced.
14. Templates render `{{variable}}` title/body with default options merged under request options.
15. `Idempotency-Key` is mandatory for sends; duplicate keys return the original message without duplicate deliveries or usage.
16. Messages and deliveries are persisted before provider calls; inline dispatch uses bounded concurrency (8) and two quick attempts, and retryable failures are scheduled in the durable queue with exponential backoff up to five attempts.
17. Scheduled messages are claimed by the background dispatch worker at or after `scheduledAt`, resolve targets at dispatch time, materialize deliveries atomically, and expire leases so multiple API replicas can run workers safely.
18. Provider token-invalid responses invalidate the endpoint; failures are recorded with bounded safe error metadata.
19. Client receipts (`delivered`, `opened`, `clicked`) update deliveries and message counters idempotently.

### Operations and billing data

20. Usage increments `message.accepted`, `delivery.sent`, `delivery.failed`, `delivery.delivered`, `delivery.opened` per scope and month.
21. Dashboard returns message/delivery totals, success rate, provider/platform/status breakdowns, and recent failures.
22. Provider catalog exposes registry metadata and credential fields for the console.
23. Each environment exposes `monthlyMessageQuota` and `rateLimitPerMinute` decimal int64 strings (`0` = unlimited), configurable through the console environment update endpoint; quota/rate-limit rejections return HTTP `429`/`42901` without creating messages, deliveries, or usage increments.
24. Rate-limit and monthly quota reservations are atomic with message acceptance; rate minute windows are stored in `messaging_push_usage` under `rate.minute` and pruned per scope.
25. Each environment supports `messageRetentionDays` (`0` = unlimited, otherwise `1..=3650`); the worker performs bounded retention sweeps deleting only terminal messages past the window, cascading to deliveries and receipts while preserving monthly usage counters.

### Standards and verification

26. All provider protocol code lives in `sdkwork-open-libs`; `check-open-libs-standard` passes.
27. OpenAPI authorities, route manifests, and generated SDKs cover all three surfaces; API operation/envelope/collision checks pass.
28. Baseline, migrations `0018_push_cloud`, `0019_push_dispatch_worker`, `0020_push_quota_and_rate_limit`, and `0021_push_retention`, and the database contract include the new tables, lease/retry columns, quota/rate columns, retention column, cascade constraints, and indexes; database framework and tenant isolation checks pass.
29. Unit tests cover adapter normalization, Web Push encryption round-trip, secret codec, template rendering, target validation, provider catalog, dispatch retry backoff, worker configuration defaults, and limit validation.
30. The admin console provides a cloud push operations page (`/admin/notify/push`) listing applications/environments, delivery health KPIs, monthly usage, registered devices, server API keys, provider accounts, message templates, recent messages, and inline editing of environment quota, rate limit, and retention policy; it also supports creating applications, unregistering devices, creating/rotating/revoking server API keys with one-time plaintext display, adding/editing/toggling/deleting provider accounts (with open-libs provider catalog, JSON config input, optional secret rotation, default-account flag and optimistic version conflict handling), creating/editing/deleting message templates (status, title/body templates, optimistic version conflict handling, live variable preview with sample values and template test-send requiring all variables), and sending messages with a generated idempotency key; its contribution route/menu is mounted by the cloudrouter admin host and covered by render tests.
31. Console and Open API expose a scoped monthly usage export (`GET .../usage/export?period=YYYY-MM`) with monthly totals and a zero-filled UTC daily breakdown (at most 31 rows) computed with a fixed number of set-based queries for billing reconciliation.

## Out of Scope (Phase 2)

- Provider callback webhook ingress (requires signature-verification adapters in open-libs).
- Async bulk file export and invoice-provider settlement integration, advanced console authoring pages, topic subscription API, and audience segmentation.
