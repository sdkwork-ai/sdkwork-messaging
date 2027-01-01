// GENERATED FILE - DO NOT EDIT BY HAND.
// Source of truth: sdkwork-open-libs crates/sdkwork-open-messaging/src/providers.rs.
// Regenerate: node scripts/generate-messaging-provider-endpoints.mjs --write
// Verify:     node scripts/generate-messaging-provider-endpoints.mjs --check

export const MESSAGING_EMAIL_API_BASE_URLS = {
  "sendgrid": "https://api.sendgrid.com",
  "mailgun": "https://api.mailgun.net",
  "postmark": "https://api.postmarkapp.com",
  "resend": "https://api.resend.com",
} as const;

export const MESSAGING_SMS_ENDPOINTS = {
  "tencent": "https://sms.tencentcloudapi.com",
  "aliyun": "https://dysmsapi.aliyuncs.com",
  "huawei": "https://smsapi.cn-north-4.myhuaweicloud.com",
  "yuntongxun": "https://app.cloopen.com:8883",
  "submail": "https://api-v4.mysubmail.com",
  "chuanglan": "https://smssh1.253.com",
  "twilio": "https://api.twilio.com",
} as const;
