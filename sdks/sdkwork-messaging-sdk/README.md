# sdkwork-messaging-sdk

Server-to-server cloud push API authenticated by application server keys (X-API-Key): devices, templates, messages, deliveries, and usage.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=dd58af1f54961f84a0efe5e6a69a5e24b50599494a5dcea846f650417e25ad17 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Messaging Cloud Push Open API |
| SDK family | `sdkwork-messaging-sdk` |
| SDK owner | `sdkwork-messaging` |
| API authority | `sdkwork-messaging-open-api` |
| Surface | `open-api` |
| API prefix | `/messaging/v3/api` |
| Protocol | `http-openapi` |
| Auth | api-key |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `push.pushMessages` | `list` | `GET /messaging/v3/api/push/messages` | api-key | `push.pushMessages.list` | pushMessages.list |
| `push.pushMessages` | `create` | `POST /messaging/v3/api/push/messages` | api-key | `push.pushMessages.create` | pushMessages.send |
| `push.pushMessages` | `retrieve` | `GET /messaging/v3/api/push/messages/{messageId}` | api-key | `push.pushMessages.retrieve` | pushMessages.retrieve |
| `push.pushMessages.deliveries` | `list` | `GET /messaging/v3/api/push/messages/{messageId}/deliveries` | api-key | `push.pushMessages.deliveries.list` | pushMessages.deliveries.list |
| `push.pushMessages` | `cancel` | `POST /messaging/v3/api/push/messages/{messageId}/cancel` | api-key | `push.pushMessages.cancel` | pushMessages.cancel |
| `push.pushDevices` | `list` | `GET /messaging/v3/api/push/devices` | api-key | `push.pushDevices.list` | pushDevices.list |
| `push.pushDevices` | `create` | `POST /messaging/v3/api/push/devices` | api-key | `push.pushDevices.create` | pushDevices.register |
| `push.pushDevices` | `retrieve` | `GET /messaging/v3/api/push/devices/{deviceId}` | api-key | `push.pushDevices.retrieve` | pushDevices.retrieve |
| `push.pushDevices` | `update` | `PATCH /messaging/v3/api/push/devices/{deviceId}` | api-key | `push.pushDevices.update` | pushDevices.update |
| `push.pushDevices` | `delete` | `DELETE /messaging/v3/api/push/devices/{deviceId}` | api-key | `push.pushDevices.delete` | pushDevices.unregister |
| `push.pushTemplates` | `list` | `GET /messaging/v3/api/push/templates` | api-key | `push.pushTemplates.list` | pushTemplates.list |
| `push.pushTemplates` | `create` | `POST /messaging/v3/api/push/templates` | api-key | `push.pushTemplates.create` | pushTemplates.create |
| `push.pushTemplates` | `update` | `PUT /messaging/v3/api/push/templates/{templateId}` | api-key | `push.pushTemplates.update` | pushTemplates.update |
| `push.pushTemplates` | `delete` | `DELETE /messaging/v3/api/push/templates/{templateId}` | api-key | `push.pushTemplates.delete` | pushTemplates.delete |
| `push.pushUsage` | `retrieve` | `GET /messaging/v3/api/push/usage` | api-key | `push.pushUsage.retrieve` | pushUsage.retrieve |
| `push.pushUsage` | `list` | `GET /messaging/v3/api/push/usage/export` | api-key | `push.pushUsage.list` | pushUsage.export |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/messaging-sdk` | `npm install @sdkwork/messaging-sdk` | `sdkwork-messaging-sdk-typescript` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [messaging-sdk-integration/SKILL.md](skills/messaging-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-messaging-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
