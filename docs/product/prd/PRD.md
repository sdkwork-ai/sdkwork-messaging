# Messaging PRD

Status: active
Owner: SDKWork maintainers
Application: messaging
Updated: 2027-01-02
Specs: REQUIREMENTS_SPEC.md, DOCUMENTATION_SPEC.md

## Document Map

- Cloud push requirement: [REQ-2027-0102-cloud-push.md](../requirements/REQ-2027-0102-cloud-push.md)
- Cloud push architecture: [ADR-20270102-cloud-push-architecture.md](../../architecture/decisions/ADR-20270102-cloud-push-architecture.md)

## 1. Background And Problem

SDKWork applications need one commercial-grade notification delivery layer instead of each product integrating APNs, FCM, Huawei, Xiaomi, OPPO, vivo, Honor, Meizu, Web Push, WNS, Amazon SNS, or Aliyun Push separately. The existing messaging module already owns app notifications, announcements, SMS, email, verification codes, and a legacy single-tenant push message log. It does not provide an application/environment model, provider credential isolation, device lifecycle across phone/tablet/desktop/web platforms, fan-out dispatch, receipts, or cloud metering.

Customers need a cloud push product comparable to the core workflows of Amazon SNS mobile push and Alibaba Cloud Mobile Push: isolated applications and environments, provider credentials per environment, official vendor channels, device registration, audience targeting (all, user, users, topic, device, devices), templates, idempotent sending, delivery records, client receipts, usage, and operational dashboards.

## 2. Target Users

- Tenant operators and application administrators configuring push applications, environments, credentials, and provider accounts in the console.
- Customer backend services sending server-to-server pushes through the generated Open API SDK and `X-API-Key` server credentials.
- Mobile, web, desktop, and device SDK users registering endpoints and reporting delivery/open receipts.
- SDKWork platform operators observing quotas, usage, failure reasons, and provider readiness.

## 3. Goals And Non-Goals

Goals:

- Multi-tenant isolation by `(tenant_id, organization_id, application_id, environment)` on every row and query.
- Application server keys (`pushsk_...`) with one-time plaintext display, hashing at rest, rotation, revocation, and scope enforcement (`push.read`, `push.send`).
- Official provider adapters implemented only in `sdkwork-open-libs`; the messaging module validates and calls the provider-neutral `PushProvider` contract.
- Device support across phones, tablets, watches, TVs, cars, desktop/laptop computers, browsers, and IoT endpoints where the provider supports the platform.
- Reliable lifecycle: validate target/template/options, persist before send, bounded fan-out dispatch, idempotent retries, token invalidation on provider rejection, delivery attempts, and receipts.
- Commercial operations: per-environment provider accounts, default account selection, templates, dashboards, monthly usage counters plus a scoped monthly usage export with UTC per-day activity for billing reconciliation, per-environment monthly message quotas and per-minute rate limits (atomic with acceptance, `429`/`42901` on rejection), per-environment message history retention with cascading cleanup, and safe errors.

Non-goals:

- Building a licensed marketing automation/campaign journey engine or A/B experimentation suite in this phase.
- Owning IM chat, conversations, RTC, or generic media storage.
- Storing provider credentials in clear text or returning secrets after write.
- Provider-specific business policy inside `sdkwork-open-libs`.

## 4. Scope

In scope:

- Console backend API under `/backend/v3/api/messaging/push/**`: provider catalog, applications, environments, credentials, provider accounts, messages, deliveries, templates, devices, stats, usage.
- Server-to-server Open API under `/messaging/v3/api/push/**` authenticated by `X-API-Key`, with generated `@sdkwork/messaging-sdk`.
- App API under `/app/v3/api/messaging/push/**` for an authenticated end user to register/update/unregister their own devices and submit receipts.
- Provider channels: APNs, FCM HTTP v1, Huawei Push Kit, Honor Push Kit, Xiaomi MiPush, OPPO Push, vivo Push, Meizu Flyme Push, Web Push (VAPID + RFC 8291 aes128gcm), WNS, Amazon SNS, and Alibaba Cloud Mobile Push.
- PostgreSQL schema (`messaging_push_*`), baseline parity, forward migrations `0018_push_cloud`, `0019_push_dispatch_worker`, `0020_push_quota_and_rate_limit`, and `0021_push_retention`, and database contract.

## 5. User Scenarios

1. An operator creates an application; three environments are created atomically. The operator enables the production environment, configures an APNs provider account with bundle id and `.p8` key, and creates a server key scoped to `push.send`/`push.read`.
2. A customer backend registers an iOS phone and an Android tablet via Open API, then sends a message to `user:42` with `Idempotency-Key`; the service resolves matching endpoints, persists a message plus deliveries, sends each delivery through the matching provider adapter, records provider ids/failures, invalidates rejected tokens, and returns the aggregate message.
3. A mobile client registers its own device with application/environment identifiers through the App API; the server binds the endpoint to the authenticated user and rejects cross-user updates/unregisters.
4. A client reports `delivered`, `opened`, or `clicked`; the delivery advances, message counts refresh, and usage increments once per receipt event.
5. A scheduled message is stored as `scheduled`; the background dispatch worker claims it when due, resolves endpoints at send time, materializes deliveries, and delivers them. Cancellation is allowed before dispatch. A message with no matching active endpoints completes as `failed` with `no_active_targets`. Retryable provider failures are re-queued with exponential backoff up to five attempts.
6. An operator rotates a leaked server key: a new key is returned once and the old key is revoked immediately.
7. An operator sets a lower monthly message quota or per-minute send limit on an environment; excess sends are rejected with HTTP `429` and `ProblemDetail.code = 42901` without creating messages, deliveries, or usage increments.

## 6. Success Metrics

- 100% of cloud push tables and queries bind the full four-part scope; cross-tenant and cross-application reads return not found.
- Server key plaintext appears only in create/rotate responses; provider secrets and device tokens appear only encrypted at rest and are never returned.
- All provider HTTP calls go through `sdkwork-open-libs` adapters; `check-open-libs-standard` passes.
- Sends with duplicate `Idempotency-Key` return the original message without duplicate deliveries or metering.
- Bounded dispatch concurrency (8), durable scheduled/retry queue with expiring leases, per-environment monthly quota and per-minute rate limit enforcement, and bounded target size (1000 explicit users/devices, 20 topics per endpoint, 5000 fan-out endpoints).
- Dashboard/usage values reflect accepted messages, sent/failed deliveries, delivered/opened receipts, and provider/platform breakdowns.

## 7. Phases

- Phase 1 (delivered): schema, domain service, repository, console/Open/App APIs, official open-libs adapters, generated SDK, governance tests, scheduled/retry dispatch worker with leased queue.
- Phase 2: provider callback webhooks with signature verification in open-libs and async bulk file export/invoice-provider settlement integration.
- Phase 3: topic subscription management API, segment/tag audience engine, rich media upload via Drive, and advanced console features such as template test-send tooling (the operations page with limits/usage/messages/device unregister/server API key lifecycle, application creation, provider account create/edit/secret rotation/toggle/delete, template create/edit/delete with live variable preview, and message sending is delivered).

## 8. Linked Requirements

- [REQ-2027-0102-cloud-push.md](../requirements/REQ-2027-0102-cloud-push.md)
- `OPEN_LIBS_SPEC.md`
- `API_SPEC.md`, `DATABASE_SPEC.md`, `SECURITY_SPEC.md`, `MULTI_TENANT_SPEC.md`

## 9. Open Questions

- Provider callback ingress endpoints and signature contracts should be finalized together with the Phase 2 webhook capability in `sdkwork-open-libs`.
- Billing export formats need product sign-off before Phase 2 implementation.
