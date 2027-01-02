# sdkwork-messaging-backend-sdk

Backend/admin contract for notification creation, announcement publishing, app push delivery, SMS/email sends, verification policies, channel configuration, and message templates.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=2ffc46e14b74150c7c1d2d1ae308c3a3e1028cb3cbe9b57738a083ca5bf4fd86 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Messaging Backend API |
| SDK family | `sdkwork-messaging-backend-sdk` |
| SDK owner | `sdkwork-messaging` |
| API authority | `sdkwork-messaging-backend-api` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `messaging.notifications` | `list` | `GET /backend/v3/api/messaging/notifications` | dual-token | `messaging.notifications.list` | messaging.notifications.list |
| `messaging.notifications` | `create` | `POST /backend/v3/api/messaging/notifications` | dual-token | `messaging.notifications.create` | messaging.notifications.create |
| `messaging.announcements` | `list` | `GET /backend/v3/api/messaging/announcements` | dual-token | `messaging.announcements.list` | messaging.announcements.list |
| `messaging.announcements` | `create` | `POST /backend/v3/api/messaging/announcements` | dual-token | `messaging.announcements.create` | messaging.announcements.publish |
| `messaging.pushMessages` | `list` | `GET /backend/v3/api/messaging/push_messages` | dual-token | `messaging.pushMessages.list` | messaging.pushMessages.list |
| `messaging.pushMessages` | `create` | `POST /backend/v3/api/messaging/push_messages` | dual-token | `messaging.pushMessages.create` | messaging.pushMessages.send |
| `messaging.outboundMessages` | `list` | `GET /backend/v3/api/messaging/outbound_messages` | dual-token | `messaging.outboundMessages.list` | messaging.outboundMessages.list |
| `messaging.outboundMessages` | `create` | `POST /backend/v3/api/messaging/outbound_messages` | dual-token | `messaging.outboundMessages.create` | messaging.outboundMessages.send |
| `messaging.emailSendRecords` | `list` | `GET /backend/v3/api/messaging/email/send_records` | dual-token | `messaging.emailSendRecords.list` | messaging.emailSendRecords.list |
| `messaging.emailSendRecords` | `retrieve` | `GET /backend/v3/api/messaging/email/send_records/{recordId}` | dual-token | `messaging.emailSendRecords.retrieve` | messaging.emailSendRecords.retrieve |
| `messaging.emailSendRecords` | `create` | `POST /backend/v3/api/messaging/email/send_records/{recordId}/resend` | dual-token | `messaging.emailSendRecords.create` | messaging.emailSendRecords.redispatch |
| `messaging.smsSendRecords` | `list` | `GET /backend/v3/api/messaging/sms/send_records` | dual-token | `messaging.smsSendRecords.list` | messaging.smsSendRecords.list |
| `messaging.smsSendRecords` | `retrieve` | `GET /backend/v3/api/messaging/sms/send_records/{recordId}` | dual-token | `messaging.smsSendRecords.retrieve` | messaging.smsSendRecords.retrieve |
| `messaging.smsSendRecords` | `create` | `POST /backend/v3/api/messaging/sms/send_records/{recordId}/resend` | dual-token | `messaging.smsSendRecords.create` | messaging.smsSendRecords.redispatch |
| `messaging.dashboard` | `retrieve` | `GET /backend/v3/api/messaging/dashboard` | dual-token | `messaging.dashboard.retrieve` | messaging.dashboard.retrieve |
| `messaging.verificationPolicies` | `list` | `GET /backend/v3/api/messaging/verification_policies` | dual-token | `messaging.verificationPolicies.list` | messaging.verificationPolicies.list |
| `messaging.verificationPolicies` | `update` | `PUT /backend/v3/api/messaging/verification_policies/{policyId}` | dual-token | `messaging.verificationPolicies.update` | messaging.verificationPolicies.update |
| `messaging.emailAccounts` | `list` | `GET /backend/v3/api/messaging/email/accounts` | dual-token | `messaging.emailAccounts.list` | messaging.emailAccounts.list |
| `messaging.emailAccounts` | `create` | `POST /backend/v3/api/messaging/email/accounts` | dual-token | `messaging.emailAccounts.create` | messaging.emailAccounts.create |
| `messaging.emailAccounts` | `retrieve` | `GET /backend/v3/api/messaging/email/accounts/{accountId}` | dual-token | `messaging.emailAccounts.retrieve` | messaging.emailAccounts.retrieve |
| `messaging.emailAccounts` | `update` | `PUT /backend/v3/api/messaging/email/accounts/{accountId}` | dual-token | `messaging.emailAccounts.update` | messaging.emailAccounts.update |
| `messaging.emailAccounts` | `delete` | `DELETE /backend/v3/api/messaging/email/accounts/{accountId}` | dual-token | `messaging.emailAccounts.delete` | messaging.emailAccounts.delete |
| `messaging.emailProviders` | `initialize` | `POST /backend/v3/api/messaging/email/providers/{provider}/initialize` | dual-token | `messaging.emailProviders.initialize` | messaging.emailProviders.initialize |
| `messaging.emailSenders` | `list` | `GET /backend/v3/api/messaging/email/senders` | dual-token | `messaging.emailSenders.list` | messaging.emailSenders.list |
| `messaging.emailSenders` | `create` | `POST /backend/v3/api/messaging/email/senders` | dual-token | `messaging.emailSenders.create` | messaging.emailSenders.create |
| `messaging.emailSenders` | `retrieve` | `GET /backend/v3/api/messaging/email/senders/{senderId}` | dual-token | `messaging.emailSenders.retrieve` | messaging.emailSenders.retrieve |
| `messaging.emailSenders` | `update` | `PUT /backend/v3/api/messaging/email/senders/{senderId}` | dual-token | `messaging.emailSenders.update` | messaging.emailSenders.update |
| `messaging.emailSenders` | `delete` | `DELETE /backend/v3/api/messaging/email/senders/{senderId}` | dual-token | `messaging.emailSenders.delete` | messaging.emailSenders.delete |
| `messaging.emailSendRules` | `list` | `GET /backend/v3/api/messaging/email/send_rules` | dual-token | `messaging.emailSendRules.list` | messaging.emailSendRules.list |
| `messaging.emailSendRules` | `update` | `PUT /backend/v3/api/messaging/email/send_rules/{scenario}` | dual-token | `messaging.emailSendRules.update` | messaging.emailSendRules.update |
| `messaging.smsAccounts` | `list` | `GET /backend/v3/api/messaging/sms/accounts` | dual-token | `messaging.smsAccounts.list` | messaging.smsAccounts.list |
| `messaging.smsAccounts` | `create` | `POST /backend/v3/api/messaging/sms/accounts` | dual-token | `messaging.smsAccounts.create` | messaging.smsAccounts.create |
| `messaging.smsAccounts` | `retrieve` | `GET /backend/v3/api/messaging/sms/accounts/{accountId}` | dual-token | `messaging.smsAccounts.retrieve` | messaging.smsAccounts.retrieve |
| `messaging.smsAccounts` | `update` | `PUT /backend/v3/api/messaging/sms/accounts/{accountId}` | dual-token | `messaging.smsAccounts.update` | messaging.smsAccounts.update |
| `messaging.smsAccounts` | `delete` | `DELETE /backend/v3/api/messaging/sms/accounts/{accountId}` | dual-token | `messaging.smsAccounts.delete` | messaging.smsAccounts.delete |
| `messaging.smsProviders` | `initialize` | `POST /backend/v3/api/messaging/sms/providers/{provider}/initialize` | dual-token | `messaging.smsProviders.initialize` | messaging.smsProviders.initialize |
| `messaging.smsSignatures` | `list` | `GET /backend/v3/api/messaging/sms/signatures` | dual-token | `messaging.smsSignatures.list` | messaging.smsSignatures.list |
| `messaging.smsSignatures` | `create` | `POST /backend/v3/api/messaging/sms/signatures` | dual-token | `messaging.smsSignatures.create` | messaging.smsSignatures.create |
| `messaging.smsSignatures` | `retrieve` | `GET /backend/v3/api/messaging/sms/signatures/{signatureId}` | dual-token | `messaging.smsSignatures.retrieve` | messaging.smsSignatures.retrieve |
| `messaging.smsSignatures` | `update` | `PUT /backend/v3/api/messaging/sms/signatures/{signatureId}` | dual-token | `messaging.smsSignatures.update` | messaging.smsSignatures.update |
| `messaging.smsSignatures` | `delete` | `DELETE /backend/v3/api/messaging/sms/signatures/{signatureId}` | dual-token | `messaging.smsSignatures.delete` | messaging.smsSignatures.delete |
| `messaging.smsSendRules` | `list` | `GET /backend/v3/api/messaging/sms/send_rules` | dual-token | `messaging.smsSendRules.list` | messaging.smsSendRules.list |
| `messaging.smsSendRules` | `update` | `PUT /backend/v3/api/messaging/sms/send_rules/{scenario}` | dual-token | `messaging.smsSendRules.update` | messaging.smsSendRules.update |
| `messaging.templates` | `list` | `GET /backend/v3/api/messaging/templates` | dual-token | `messaging.templates.list` | messaging.templates.list |
| `messaging.templates` | `create` | `POST /backend/v3/api/messaging/templates` | dual-token | `messaging.templates.create` | messaging.templates.create |
| `messaging.templates` | `retrieve` | `GET /backend/v3/api/messaging/templates/{templateId}` | dual-token | `messaging.templates.retrieve` | messaging.templates.retrieve |
| `messaging.templates` | `update` | `PUT /backend/v3/api/messaging/templates/{templateId}` | dual-token | `messaging.templates.update` | messaging.templates.update |
| `messaging.templates` | `delete` | `DELETE /backend/v3/api/messaging/templates/{templateId}` | dual-token | `messaging.templates.delete` | messaging.templates.delete |
| `messaging.templateProviders` | `list` | `GET /backend/v3/api/messaging/templates/{templateId}/providers` | dual-token | `messaging.templateProviders.list` | messaging.templateProviders.list |
| `messaging.templateProviders` | `sync` | `POST /backend/v3/api/messaging/templates/{templateId}/providers/sync` | dual-token | `messaging.templateProviders.sync` | messaging.templateProviders.sync |
| `messaging.templateProviders` | `update` | `PUT /backend/v3/api/messaging/templates/{templateId}/providers/{provider}` | dual-token | `messaging.templateProviders.update` | messaging.templateProviders.update |
| `messaging.pushCloud.providers` | `list` | `GET /backend/v3/api/messaging/push/providers` | dual-token | `messaging.pushCloud.providers.list` | pushCloud.providers.list |
| `messaging.pushCloud.applications` | `list` | `GET /backend/v3/api/messaging/push/applications` | dual-token | `messaging.pushCloud.applications.list` | pushCloud.applications.list |
| `messaging.pushCloud.applications` | `create` | `POST /backend/v3/api/messaging/push/applications` | dual-token | `messaging.pushCloud.applications.create` | pushCloud.applications.create |
| `messaging.pushCloud.applications` | `retrieve` | `GET /backend/v3/api/messaging/push/applications/{applicationId}` | dual-token | `messaging.pushCloud.applications.retrieve` | pushCloud.applications.retrieve |
| `messaging.pushCloud.applications` | `update` | `PATCH /backend/v3/api/messaging/push/applications/{applicationId}` | dual-token | `messaging.pushCloud.applications.update` | pushCloud.applications.update |
| `messaging.pushCloud.environments` | `list` | `GET /backend/v3/api/messaging/push/applications/{applicationId}/environments` | dual-token | `messaging.pushCloud.environments.list` | pushCloud.environments.list |
| `messaging.pushCloud.environments` | `update` | `PATCH /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}` | dual-token | `messaging.pushCloud.environments.update` | pushCloud.environments.update |
| `messaging.pushCloud.credentials` | `list` | `GET /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials` | dual-token | `messaging.pushCloud.credentials.list` | pushCloud.credentials.list |
| `messaging.pushCloud.credentials` | `create` | `POST /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials` | dual-token | `messaging.pushCloud.credentials.create` | pushCloud.credentials.create |
| `messaging.pushCloud.credentials` | `revoke` | `POST /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/revoke` | dual-token | `messaging.pushCloud.credentials.revoke` | pushCloud.credentials.revoke |
| `messaging.pushCloud.credentials` | `rotate` | `POST /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/credentials/{credentialId}/rotate` | dual-token | `messaging.pushCloud.credentials.rotate` | pushCloud.credentials.rotate |
| `messaging.pushCloud.providers.accounts` | `list` | `GET /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/providers` | dual-token | `messaging.pushCloud.providers.accounts.list` | pushCloud.providers.accounts.list |
| `messaging.pushCloud.providers.accounts` | `create` | `POST /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/providers` | dual-token | `messaging.pushCloud.providers.accounts.create` | pushCloud.providers.accounts.create |
| `messaging.pushCloud.providers.accounts` | `update` | `PUT /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/providers/{providerAccountId}` | dual-token | `messaging.pushCloud.providers.accounts.update` | pushCloud.providers.accounts.update |
| `messaging.pushCloud.providers.accounts` | `delete` | `DELETE /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/providers/{providerAccountId}` | dual-token | `messaging.pushCloud.providers.accounts.delete` | pushCloud.providers.accounts.delete |
| `messaging.pushCloud.messages` | `list` | `GET /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages` | dual-token | `messaging.pushCloud.messages.list` | pushCloud.messages.list |
| `messaging.pushCloud.messages` | `create` | `POST /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages` | dual-token | `messaging.pushCloud.messages.create` | pushCloud.messages.send |
| `messaging.pushCloud.messages` | `retrieve` | `GET /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages/{messageId}` | dual-token | `messaging.pushCloud.messages.retrieve` | pushCloud.messages.retrieve |
| `messaging.pushCloud.messages` | `cancel` | `POST /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages/{messageId}/cancel` | dual-token | `messaging.pushCloud.messages.cancel` | pushCloud.messages.cancel |
| `messaging.pushCloud.messages.deliveries` | `list` | `GET /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/messages/{messageId}/deliveries` | dual-token | `messaging.pushCloud.messages.deliveries.list` | pushCloud.messages.deliveries.list |
| `messaging.pushCloud.templates` | `list` | `GET /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/templates` | dual-token | `messaging.pushCloud.templates.list` | pushCloud.templates.list |
| `messaging.pushCloud.templates` | `create` | `POST /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/templates` | dual-token | `messaging.pushCloud.templates.create` | pushCloud.templates.create |
| `messaging.pushCloud.templates` | `update` | `PUT /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/templates/{templateId}` | dual-token | `messaging.pushCloud.templates.update` | pushCloud.templates.update |
| `messaging.pushCloud.templates` | `delete` | `DELETE /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/templates/{templateId}` | dual-token | `messaging.pushCloud.templates.delete` | pushCloud.templates.delete |
| `messaging.pushCloud.devices` | `list` | `GET /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/devices` | dual-token | `messaging.pushCloud.devices.list` | pushCloud.devices.list |
| `messaging.pushCloud.devices` | `delete` | `DELETE /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/devices/{deviceId}` | dual-token | `messaging.pushCloud.devices.delete` | pushCloud.devices.delete |
| `messaging.pushCloud.stats` | `retrieve` | `GET /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/stats` | dual-token | `messaging.pushCloud.stats.retrieve` | pushCloud.stats.retrieve |
| `messaging.pushCloud.usage` | `retrieve` | `GET /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/usage` | dual-token | `messaging.pushCloud.usage.retrieve` | pushCloud.usage.retrieve |
| `messaging.pushCloud.usage` | `list` | `GET /backend/v3/api/messaging/push/applications/{applicationId}/environments/{environment}/usage/export` | dual-token | `messaging.pushCloud.usage.list` | pushCloud.usage.export |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/messaging-backend-sdk` | `npm install @sdkwork/messaging-backend-sdk` | `sdkwork-messaging-backend-sdk-typescript` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [messaging-backend-sdk-integration/SKILL.md](skills/messaging-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-messaging-backend-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
