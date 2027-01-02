# sdkwork-messaging-app-sdk

App/client contract for in-app notifications, announcements, app push device registration, and verification codes.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=da061f9277f77238001544fb181cf66a0e1e53580a1b047c0a6b26da79ef0090 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Messaging App API |
| SDK family | `sdkwork-messaging-app-sdk` |
| SDK owner | `sdkwork-messaging` |
| API authority | `sdkwork-messaging-app-api` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | credential-entry-bootstrap, dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `messaging.notifications` | `list` | `GET /app/v3/api/messaging/notifications` | dual-token | `messaging.notifications.list` | messaging.notifications.list |
| `messaging.notifications` | `read` | `POST /app/v3/api/messaging/notifications/{notificationId}/read` | dual-token | `messaging.notifications.read` | messaging.notifications.markRead |
| `messaging.announcements` | `list` | `GET /app/v3/api/messaging/announcements` | dual-token | `messaging.announcements.list` | messaging.announcements.list |
| `messaging.announcements` | `acknowledge` | `POST /app/v3/api/messaging/announcements/{announcementId}/acknowledge` | dual-token | `messaging.announcements.acknowledge` | messaging.announcements.acknowledge |
| `messaging.pushDevices` | `create` | `POST /app/v3/api/messaging/push_devices` | dual-token | `messaging.pushDevices.create` | messaging.pushDevices.register |
| `messaging.pushDevices` | `delete` | `DELETE /app/v3/api/messaging/push_devices/{deviceId}` | dual-token | `messaging.pushDevices.delete` | messaging.pushDevices.unregister |
| `messaging.verificationCodes` | `create` | `POST /app/v3/api/messaging/verification_codes` | credential-entry-bootstrap | `messaging.verificationCodes.create` | messaging.verificationCodes.create |
| `messaging.verificationCodes` | `verify` | `POST /app/v3/api/messaging/verification_codes/verify` | credential-entry-bootstrap | `messaging.verificationCodes.verify` | messaging.verificationCodes.verify |
| `messaging.pushDevices.my` | `list` | `GET /app/v3/api/messaging/push/devices` | dual-token | `messaging.pushDevices.my.list` | pushDevices.my.list |
| `messaging.pushDevices.my` | `create` | `POST /app/v3/api/messaging/push/devices` | dual-token | `messaging.pushDevices.my.create` | pushDevices.my.register |
| `messaging.pushDevices.my` | `update` | `PATCH /app/v3/api/messaging/push/devices/{deviceId}` | dual-token | `messaging.pushDevices.my.update` | pushDevices.my.update |
| `messaging.pushDevices.my` | `delete` | `DELETE /app/v3/api/messaging/push/devices/{deviceId}` | dual-token | `messaging.pushDevices.my.delete` | pushDevices.my.unregister |
| `messaging.pushReceipts` | `create` | `POST /app/v3/api/messaging/push/receipts` | dual-token | `messaging.pushReceipts.create` | pushReceipts.create |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/messaging-app-sdk` | `npm install @sdkwork/messaging-app-sdk` | `sdkwork-messaging-app-sdk-typescript` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [messaging-app-sdk-integration/SKILL.md](skills/messaging-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-messaging-app-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
