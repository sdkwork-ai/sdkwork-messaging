# SDKWork Cloud Push Open API Routes

Exposes `/messaging/v3/api/push/**` for server-to-server cloud push integrations:

- `X-API-Key` server keys (`pushsk_...`) are resolved by the framework through `PushOpenApiResolver`.
- Every operation derives its `(tenant_id, organization_id, application_id, environment)` scope from the verified key record; no client field selects tenant, organization, application, or environment.
- Scopes: `push.read` for reads and `push.send` for send/registration mutations.
- Sends require `Idempotency-Key`; repeated keys return the original message.
- `GET /messaging/v3/api/push/usage/export?period=YYYY-MM` returns the scoped monthly usage totals plus a bounded UTC daily breakdown for billing reconciliation.
- Response envelopes, ProblemDetail errors, and route manifests are aligned with `API_SPEC.md` and the generated `@sdkwork/messaging-sdk` family.
