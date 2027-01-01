/**
 * Catalog of the email providers supported by the multi-provider channel
 * configuration.
 *
 * Two families exist:
 * - Consumer mailbox services (`tencent_mail`, `mail_139`, `gmail`,
 *   `microsoft`) document both a send endpoint and an inbound IMAP/POP3
 *   endpoint. Their whole connection profile is preset here so an operator only
 *   supplies the mailbox account and its authorization code/app password.
 * - Delivery services (`aliyun`, `tencent`, `amazon_ses`, `sendgrid`,
 *   `mailgun`, `postmark`, `resend`) and the generic `smtp` fallback are
 *   send-only; their inbound side resolves to `receiveProtocol: "none"`.
 *
 * Presets are initialization data, not policy: every value stays editable in
 * the account drawer. The same presets are seeded as default database rows by
 * `database/seeds/common/002_email_provider_defaults.sql`, and
 * `emailProviderCatalog.test.ts` keeps both sides in sync.
 */

import type {
  EmailEndpoint,
  EmailEncryption,
  EmailSendTransport,
} from "./emailAccountConfig";
import type { MessagingEmailProvider, MessagingEmailSendScenario } from "./notifyAdminService";
import { MESSAGING_EMAIL_API_BASE_URLS } from "./generated/messagingProviderEndpoints";

export interface EmailProviderReceivePreset {
  /** Preferred inbound protocol shipped by the provider. */
  protocol: "imap" | "pop3";
  imap: EmailEndpoint;
  /**
   * POP3 endpoint. Optional because some providers document IMAP + SMTP only
   * (Lark/Feishu has no POP3 service), so a missing profile is expected.
   */
  pop3?: EmailEndpoint;
}

export interface EmailProviderCatalogEntry {
  provider: MessagingEmailProvider;
  transport: EmailSendTransport;
  /** i18n key of the display name (`admin.notify.emailProviders.<id>.name`). */
  nameKey: string;
  /** i18n key of the short provider description. */
  descriptionKey: string;
  /** i18n key of the secret material stored for this provider. */
  secretLabelKey: string;
  /** i18n key of the provider-specific setup step (auth code, app password…). */
  setupHintKey?: string;
  /** Official console page where the operator obtains the credential. */
  consoleUrl?: string;
  /**
   * Default login mailbox pre-filled for the provider. Optional and normally
   * absent: the selected OEM seed fills the installation mailbox domain.
   */
  username?: string;
  /** Send endpoint preset; `null` for HTTP API transports. */
  send: EmailEndpoint | null;
  /** Send API base URL preset; set for HTTP API transports. */
  apiBaseUrl?: string;
  /** Fixed provider region (`us` / `eu` / cloud region). */
  region?: string;
  /** Receive (IMAP/POP3) preset; absent for send-only providers. */
  receive?: EmailProviderReceivePreset;
}

const SSL = "ssl" satisfies EmailEncryption;
const STARTTLS = "starttls" satisfies EmailEncryption;

/** Consumer mailbox presets documented by each provider. */
const MAILBOX_PRESETS = {
  enterprise_mail: {
    protocol: "imap",
    imap: { host: "imap.exmail.qq.com", port: "993", encryption: SSL },
    pop3: { host: "pop.exmail.qq.com", port: "995", encryption: SSL },
  },
  // Enterprise-mailbox vendors. Each keeps the vendor's documented hosts so the
  // operator only supplies the mailbox address and its authorization code.
  tencent_exmail: {
    protocol: "imap",
    imap: { host: "imap.exmail.qq.com", port: "993", encryption: SSL },
    pop3: { host: "pop.exmail.qq.com", port: "995", encryption: SSL },
  },
  aliyun_mail: {
    protocol: "imap",
    imap: { host: "imap.qiye.aliyun.com", port: "993", encryption: SSL },
    pop3: { host: "pop3.qiye.aliyun.com", port: "995", encryption: SSL },
  },
  netease_qiye: {
    protocol: "imap",
    imap: { host: "imap.qiye.163.com", port: "993", encryption: SSL },
    pop3: { host: "pop.qiye.163.com", port: "995", encryption: SSL },
  },
  mail_263: {
    protocol: "imap",
    imap: { host: "imap.263.net", port: "993", encryption: SSL },
    pop3: { host: "pop.263.net", port: "995", encryption: SSL },
  },
  coremail: {
    protocol: "imap",
    imap: { host: "imap.coremail.cn", port: "993", encryption: SSL },
    pop3: { host: "pop.coremail.cn", port: "995", encryption: SSL },
  },
  lark_mail: {
    // Lark/Feishu documents IMAP + SMTP only; there is no POP3 endpoint.
    protocol: "imap",
    imap: { host: "imap.larksuite.com", port: "993", encryption: SSL },
  },
  exchange_online: {
    protocol: "imap",
    imap: { host: "outlook.office365.com", port: "993", encryption: SSL },
    pop3: { host: "outlook.office365.com", port: "995", encryption: SSL },
  },
  exchange_cn: {
    // Microsoft 365 operated by 21Vianet (China cloud).
    protocol: "imap",
    imap: { host: "partner.outlook.cn", port: "993", encryption: SSL },
    pop3: { host: "partner.outlook.cn", port: "995", encryption: SSL },
  },
  huawei_mail: {
    protocol: "imap",
    imap: { host: "imap.sparkspace.huaweicloud.com", port: "993", encryption: SSL },
    pop3: { host: "pop3.sparkspace.huaweicloud.com", port: "995", encryption: SSL },
  },
  sina_mail: {
    protocol: "imap",
    imap: { host: "imap.sina.net", port: "993", encryption: SSL },
    pop3: { host: "pop3.sina.net", port: "995", encryption: SSL },
  },
  google_workspace: {
    protocol: "imap",
    imap: { host: "imap.gmail.com", port: "993", encryption: SSL },
    pop3: { host: "pop.gmail.com", port: "995", encryption: SSL },
  },
  sohu_mail: {
    protocol: "imap",
    imap: { host: "imap.sohu.com", port: "993", encryption: SSL },
    pop3: { host: "pop.sohu.com", port: "995", encryption: SSL },
  },
  tencent_mail: {
    protocol: "imap",
    imap: { host: "imap.qq.com", port: "993", encryption: SSL },
    pop3: { host: "pop.qq.com", port: "995", encryption: SSL },
  },
  mail_139: {
    protocol: "imap",
    imap: { host: "imap.139.com", port: "993", encryption: SSL },
    pop3: { host: "pop.139.com", port: "995", encryption: SSL },
  },
  gmail: {
    protocol: "imap",
    imap: { host: "imap.gmail.com", port: "993", encryption: SSL },
    pop3: { host: "pop.gmail.com", port: "995", encryption: SSL },
  },
  microsoft: {
    protocol: "imap",
    imap: { host: "outlook.office365.com", port: "993", encryption: SSL },
    pop3: { host: "outlook.office365.com", port: "995", encryption: SSL },
  },
} as const satisfies Record<string, EmailProviderReceivePreset>;

export const EMAIL_PROVIDER_CATALOG: readonly EmailProviderCatalogEntry[] = [
  {
    // Default provider for new installations: enterprise mailbox endpoints
    // default to the Tencent Exmail profile and stay fully editable. The
    // installation mailbox domain is filled by the OEM seed for the selected
    // binding so no single OEM brand is baked into shared initialization data.
    provider: "enterprise_mail",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.enterprise_mail.name",
    descriptionKey: "admin.notify.emailProviders.enterprise_mail.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.enterprise_mail.setupHint",
    consoleUrl: "https://exmail.qq.com/",
    send: { host: "smtp.exmail.qq.com", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.enterprise_mail,
  },
  // Enterprise-mailbox vendors, so the customer can pick their own provider
  // instead of hand-editing the generic profile above.
  {
    provider: "tencent_exmail",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.tencent_exmail.name",
    descriptionKey: "admin.notify.emailProviders.tencent_exmail.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.tencent_exmail.setupHint",
    consoleUrl: "https://exmail.qq.com/",
    send: { host: "smtp.exmail.qq.com", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.tencent_exmail,
  },
  {
    provider: "aliyun_mail",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.aliyun_mail.name",
    descriptionKey: "admin.notify.emailProviders.aliyun_mail.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.aliyun_mail.setupHint",
    consoleUrl: "https://mail.aliyun.com/",
    send: { host: "smtp.qiye.aliyun.com", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.aliyun_mail,
  },
  {
    provider: "netease_qiye",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.netease_qiye.name",
    descriptionKey: "admin.notify.emailProviders.netease_qiye.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.netease_qiye.setupHint",
    consoleUrl: "https://qiye.163.com/",
    send: { host: "smtp.qiye.163.com", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.netease_qiye,
  },
  {
    provider: "mail_263",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.mail_263.name",
    descriptionKey: "admin.notify.emailProviders.mail_263.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.mail_263.setupHint",
    consoleUrl: "https://www.263.net/",
    send: { host: "smtp.263.net", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.mail_263,
  },
  {
    provider: "coremail",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.coremail.name",
    descriptionKey: "admin.notify.emailProviders.coremail.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.coremail.setupHint",
    consoleUrl: "https://www.coremail.cn/",
    send: { host: "smtp.coremail.cn", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.coremail,
  },
  {
    provider: "lark_mail",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.lark_mail.name",
    descriptionKey: "admin.notify.emailProviders.lark_mail.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.lark_mail.setupHint",
    consoleUrl: "https://www.larksuite.com/",
    send: { host: "smtp.larksuite.com", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.lark_mail,
  },
  {
    provider: "exchange_online",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.exchange_online.name",
    descriptionKey: "admin.notify.emailProviders.exchange_online.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.exchange_online.setupHint",
    consoleUrl: "https://outlook.office.com/",
    send: { host: "smtp.office365.com", port: "587", encryption: STARTTLS },
    receive: MAILBOX_PRESETS.exchange_online,
  },
  {
    provider: "sohu_mail",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.sohu_mail.name",
    descriptionKey: "admin.notify.emailProviders.sohu_mail.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.sohu_mail.setupHint",
    consoleUrl: "https://mail.sohu.com/",
    send: { host: "smtp.sohu.com", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.sohu_mail,
  },
  {
    provider: "huawei_mail",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.huawei_mail.name",
    descriptionKey: "admin.notify.emailProviders.huawei_mail.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.huawei_mail.setupHint",
    consoleUrl: "https://mail.sparkspace.huaweicloud.com/",
    send: { host: "smtp.sparkspace.huaweicloud.com", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.huawei_mail,
  },
  {
    provider: "sina_mail",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.sina_mail.name",
    descriptionKey: "admin.notify.emailProviders.sina_mail.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.sina_mail.setupHint",
    consoleUrl: "https://www.sina.net/",
    send: { host: "smtp.sina.net", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.sina_mail,
  },
  {
    provider: "exchange_cn",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.exchange_cn.name",
    descriptionKey: "admin.notify.emailProviders.exchange_cn.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.exchange_cn.setupHint",
    consoleUrl: "https://portal.partner.microsoftonline.cn/",
    send: { host: "smtp.partner.outlook.cn", port: "587", encryption: STARTTLS },
    receive: MAILBOX_PRESETS.exchange_cn,
  },
  {
    provider: "google_workspace",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.google_workspace.name",
    descriptionKey: "admin.notify.emailProviders.google_workspace.description",
    secretLabelKey: "admin.notify.email.secretLabel.appPassword",
    setupHintKey: "admin.notify.emailProviders.google_workspace.setupHint",
    consoleUrl: "https://admin.google.com/",
    send: { host: "smtp.gmail.com", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.google_workspace,
  },
  {
    provider: "tencent_mail",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.tencent_mail.name",
    descriptionKey: "admin.notify.emailProviders.tencent_mail.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.tencent_mail.setupHint",
    consoleUrl: "https://mail.qq.com/",
    send: { host: "smtp.qq.com", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.tencent_mail,
  },
  {
    provider: "mail_139",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.mail_139.name",
    descriptionKey: "admin.notify.emailProviders.mail_139.description",
    secretLabelKey: "admin.notify.email.secretLabel.authCode",
    setupHintKey: "admin.notify.emailProviders.mail_139.setupHint",
    consoleUrl: "https://mail.10086.cn/",
    send: { host: "smtp.139.com", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.mail_139,
  },
  {
    provider: "gmail",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.gmail.name",
    descriptionKey: "admin.notify.emailProviders.gmail.description",
    secretLabelKey: "admin.notify.email.secretLabel.appPassword",
    setupHintKey: "admin.notify.emailProviders.gmail.setupHint",
    consoleUrl: "https://myaccount.google.com/apppasswords",
    send: { host: "smtp.gmail.com", port: "465", encryption: SSL },
    receive: MAILBOX_PRESETS.gmail,
  },
  {
    provider: "microsoft",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.microsoft.name",
    descriptionKey: "admin.notify.emailProviders.microsoft.description",
    secretLabelKey: "admin.notify.email.secretLabel.appPassword",
    setupHintKey: "admin.notify.emailProviders.microsoft.setupHint",
    consoleUrl: "https://account.microsoft.com/security",
    send: { host: "smtp.office365.com", port: "587", encryption: STARTTLS },
    receive: MAILBOX_PRESETS.microsoft,
  },
  {
    provider: "aliyun",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.aliyun.name",
    descriptionKey: "admin.notify.emailProviders.aliyun.description",
    secretLabelKey: "admin.notify.email.secretLabel.accessKeySecret",
    setupHintKey: "admin.notify.emailProviders.aliyun.setupHint",
    consoleUrl: "https://dm.console.aliyun.com/",
    send: { host: "smtpdm.aliyun.com", port: "465", encryption: SSL },
  },
  {
    provider: "tencent",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.tencent.name",
    descriptionKey: "admin.notify.emailProviders.tencent.description",
    secretLabelKey: "admin.notify.email.secretLabel.smtpPassword",
    setupHintKey: "admin.notify.emailProviders.tencent.setupHint",
    consoleUrl: "https://console.cloud.tencent.com/ses",
    send: { host: "smtp.qcloudmail.com", port: "465", encryption: SSL },
  },
  {
    provider: "amazon_ses",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.amazon_ses.name",
    descriptionKey: "admin.notify.emailProviders.amazon_ses.description",
    secretLabelKey: "admin.notify.email.secretLabel.smtpPassword",
    setupHintKey: "admin.notify.emailProviders.amazon_ses.setupHint",
    consoleUrl: "https://console.aws.amazon.com/ses/",
    send: { host: "email-smtp.us-east-1.amazonaws.com", port: "465", encryption: SSL },
    region: "us-east-1",
  },
  {
    provider: "sendgrid",
    transport: "http_api",
    nameKey: "admin.notify.emailProviders.sendgrid.name",
    descriptionKey: "admin.notify.emailProviders.sendgrid.description",
    secretLabelKey: "admin.notify.email.secretLabel.apiKey",
    setupHintKey: "admin.notify.emailProviders.sendgrid.setupHint",
    consoleUrl: "https://app.sendgrid.com/settings/api_keys",
    send: null,
    apiBaseUrl: MESSAGING_EMAIL_API_BASE_URLS.sendgrid,
  },
  {
    provider: "mailgun",
    transport: "http_api",
    nameKey: "admin.notify.emailProviders.mailgun.name",
    descriptionKey: "admin.notify.emailProviders.mailgun.description",
    secretLabelKey: "admin.notify.email.secretLabel.apiKey",
    setupHintKey: "admin.notify.emailProviders.mailgun.setupHint",
    consoleUrl: "https://app.mailgun.com/app/account/security/api_keys",
    send: null,
    apiBaseUrl: MESSAGING_EMAIL_API_BASE_URLS.mailgun,
    region: "us",
  },
  {
    provider: "postmark",
    transport: "http_api",
    nameKey: "admin.notify.emailProviders.postmark.name",
    descriptionKey: "admin.notify.emailProviders.postmark.description",
    secretLabelKey: "admin.notify.email.secretLabel.serverToken",
    setupHintKey: "admin.notify.emailProviders.postmark.setupHint",
    consoleUrl: "https://account.postmarkapp.com/servers",
    send: null,
    apiBaseUrl: MESSAGING_EMAIL_API_BASE_URLS.postmark,
  },
  {
    provider: "resend",
    transport: "http_api",
    nameKey: "admin.notify.emailProviders.resend.name",
    descriptionKey: "admin.notify.emailProviders.resend.description",
    secretLabelKey: "admin.notify.email.secretLabel.apiKey",
    setupHintKey: "admin.notify.emailProviders.resend.setupHint",
    consoleUrl: "https://resend.com/api-keys",
    send: null,
    apiBaseUrl: MESSAGING_EMAIL_API_BASE_URLS.resend,
  },
  {
    provider: "smtp",
    transport: "smtp",
    nameKey: "admin.notify.emailProviders.smtp.name",
    descriptionKey: "admin.notify.emailProviders.smtp.description",
    secretLabelKey: "admin.notify.email.secretLabel.smtpPassword",
    send: { host: "", port: "465", encryption: SSL },
  },
];

export const EMAIL_PROVIDER_IDS: readonly MessagingEmailProvider[] = EMAIL_PROVIDER_CATALOG.map(
  (entry) => entry.provider,
);

export function emailProviderCatalogEntry(
  provider: string,
): EmailProviderCatalogEntry | undefined {
  return EMAIL_PROVIDER_CATALOG.find((entry) => entry.provider === provider);
}

/**
 * Initialization config for a provider: exactly the JSON persisted in
 * `messaging_email_account.config_json`. It mirrors the seeded default rows.
 */
export function providerConfigDefaults(
  entry: EmailProviderCatalogEntry,
): Record<string, string> {
  const config: Record<string, string> = { transport: entry.transport };
  if (entry.transport === "smtp" && entry.send) {
    config.host = entry.send.host;
    config.port = entry.send.port;
    config.encryption = entry.send.encryption;
  } else if (entry.apiBaseUrl) {
    config.apiBaseUrl = entry.apiBaseUrl;
  }
  if (entry.region) {
    config.region = entry.region;
  }
  if (entry.username) {
    config.username = entry.username;
  }
  config.receiveProtocol = entry.receive ? entry.receive.protocol : "none";
  if (entry.receive) {
    config.imapHost = entry.receive.imap.host;
    config.imapPort = entry.receive.imap.port;
    config.imapEncryption = entry.receive.imap.encryption;
    // Only emit a POP3 profile when the provider documents one.
    if (entry.receive.pop3) {
      config.pop3Host = entry.receive.pop3.host;
      config.pop3Port = entry.receive.pop3.port;
      config.pop3Encryption = entry.receive.pop3.encryption;
    }
  }
  return config;
}

/** Fixed scenario vocabulary for per-scenario routing chains. */
export const EMAIL_SEND_SCENARIOS: readonly MessagingEmailSendScenario[] = [
  "default",
  "verification_code",
  "system_notification",
  "marketing",
];
