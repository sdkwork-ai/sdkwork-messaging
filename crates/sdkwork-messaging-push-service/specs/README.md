# SDKWork Cloud Push Domain Service

Owns multi-tenant cloud push domain policy for the messaging module:

- application (`application_id`, `app_key`) and environment (`development`, `test`, `production`) scoping;
- server API keys (`pushsk_...`) hashed at rest, created/rotated/revoked and verified against the credential store;
- provider account validation and adapter construction through `sdkwork-open-libs` (never local protocol code);
- device endpoint registration validations (platform, device type, provider capability, topics, ownership);
- template rendering, target fan-out validation, bounded concurrent inline dispatch, receipt progression, usage metering, and dashboards;
- durable scheduled/retry dispatch (`PushDispatchWorker` / `PushService::run_dispatch_cycle`) with leased claims, exponential backoff, and bounded attempt counts;
- per-environment commercial limits (`monthlyMessageQuota`, `rateLimitPerMinute`, `messageRetentionDays`; `0` = unlimited) validated as decimal int64 strings; quotas/rate limits are enforced atomically at message acceptance with `429`/`42901` rejections, and bounded retention sweeps purge terminal message history per environment;
- encryption of provider secrets and device tokens through the `PushSecretCodec` port.

Persistence and provider adapters are injected ports; this crate contains no SQL and no hard-coded provider endpoint. Canonical standards are linked from `component.spec.json`.
