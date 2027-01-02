//! Canonical cloud push Open API paths (`/messaging/v3/api/push`).

/// Mount root of the cloud push Open API.
pub const PREFIX: &str = "/messaging/v3/api/push";
/// Messages collection.
pub const MESSAGES: &str = "/messaging/v3/api/push/messages";
/// One message.
pub const MESSAGE: &str = "/messaging/v3/api/push/messages/{messageId}";
/// Deliveries of one message.
pub const MESSAGE_DELIVERIES: &str = "/messaging/v3/api/push/messages/{messageId}/deliveries";
/// Cancel one message.
pub const MESSAGE_CANCEL: &str = "/messaging/v3/api/push/messages/{messageId}/cancel";
/// Devices collection.
pub const DEVICES: &str = "/messaging/v3/api/push/devices";
/// One device endpoint.
pub const DEVICE: &str = "/messaging/v3/api/push/devices/{deviceId}";
/// Templates collection.
pub const TEMPLATES: &str = "/messaging/v3/api/push/templates";
/// One template.
pub const TEMPLATE: &str = "/messaging/v3/api/push/templates/{templateId}";
/// Usage summary.
pub const USAGE: &str = "/messaging/v3/api/push/usage";
/// Monthly usage export with per-day activity.
pub const USAGE_EXPORT: &str = "/messaging/v3/api/push/usage/export";
