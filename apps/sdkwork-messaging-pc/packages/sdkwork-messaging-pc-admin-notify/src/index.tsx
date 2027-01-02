//! Messaging notify admin page exports for the cloudrouter admin host.

import type { NotifyAdminService } from "./notifyAdminService";
import type { SdkworkMessagingTemplateListPageProps } from "./pages/TemplateListPage";
import { TemplateListPage } from "./pages/TemplateListPage";

export { EmailChannelPage } from "./pages/EmailChannelPage";
export { SmsChannelPage } from "./pages/SmsChannelPage";
export { TemplateListPage } from "./pages/TemplateListPage";
export { NotificationDashboardPage } from "./pages/NotificationDashboardPage";
export { PushConsolePage } from "./pages/PushConsolePage";
export { createPushAdminService, defaultPushAdminService } from "./pushAdminService";
export {
  EmailSendRecordsPage,
  SendRecordsPage,
  SmsSendRecordsPage,
} from "./pages/SendRecordsPage";
export { configureMessagingBackendSdkClient } from "./sdk-client";

export type { SdkworkMessagingEmailChannelPageProps } from "./pages/EmailChannelPage";
export type { SdkworkMessagingSmsChannelPageProps } from "./pages/SmsChannelPage";
export type { SdkworkMessagingTemplateListPageProps } from "./pages/TemplateListPage";
export type { SdkworkMessagingNotificationDashboardPageProps } from "./pages/NotificationDashboardPage";
export type { SdkworkMessagingPushConsolePageProps } from "./pages/PushConsolePage";
export type { SdkworkMessagingSendRecordsPageProps } from "./pages/SendRecordsPage";
export type { NotifyAdminService };
export type { PushAdminService } from "./pushAdminService";

/** Email template management page (screen `email-templates`). */
export function EmailTemplatesPage({ service }: SdkworkMessagingTemplateListPageProps) {
  return <TemplateListPage channel="email" service={service} />;
}

/** SMS template management page (screen `sms-templates`). */
export function SmsTemplatesPage({ service }: SdkworkMessagingTemplateListPageProps) {
  return <TemplateListPage channel="sms" service={service} />;
}
