//! Open-libs provider adapter factory.

use std::sync::Arc;
use std::time::Duration;

use sdkwork_open::apple::apns::ApnsEnvironment;
use sdkwork_open::apple::ApnsClient;
use sdkwork_open::apple::ApnsClientConfig;
use sdkwork_open::aws::{AwsCredentials, SnsClient};
use sdkwork_open::core::{transport::ReqwestTransport, HttpTransport};
use sdkwork_open::google::FcmClient;
use sdkwork_open::honor::{HonorClient, HonorCredentials};
use sdkwork_open::huawei::{HmsClient, HmsCredentials};
use sdkwork_open::meizu::{MeizuClient, MeizuCredentials};
use sdkwork_open::oppo::{OppoClient, OppoCredentials};
use sdkwork_open::push::PushProvider;
use sdkwork_open::vivo::{VivoClient, VivoCredentials};
use sdkwork_open::webpush::{WebPushClient, WebPushConfig};
use sdkwork_open::wns::{WnsClient, WnsCredentials};
use sdkwork_open::xiaomi::XiaomiClient;
use serde_json::Value;

use crate::error::PushError;
use crate::ports::PushProviderFactory;

/// Factory that builds provider clients from `sdkwork-open-libs` adapters.
pub struct OpenLibsPushProviderFactory {
    transport: Arc<dyn HttpTransport>,
}

impl OpenLibsPushProviderFactory {
    /// Builds a factory backed by the default reqwest transport.
    ///
    /// # Errors
    ///
    /// Returns an unavailable error if the transport cannot be constructed.
    pub fn new() -> Result<Self, PushError> {
        let transport = ReqwestTransport::new(Duration::from_secs(10)).map_err(|error| {
            PushError::unavailable(format!("initialize push transport failed: {error}"))
        })?;
        Ok(Self {
            transport: Arc::new(transport),
        })
    }

    /// Builds a factory with an injected transport (tests or custom networking).
    #[must_use]
    pub fn with_transport(transport: Arc<dyn HttpTransport>) -> Self {
        Self { transport }
    }
}

fn require_str<'a>(object: &'a Value, key: &str, field: &str) -> Result<&'a str, PushError> {
    object
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| PushError::bad_request(format!("{field} is required")))
}

fn optional_str<'a>(object: &'a Value, key: &str) -> Option<&'a str> {
    object
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn require_i64(object: &Value, key: &str, field: &str) -> Result<i64, PushError> {
    match object.get(key) {
        Some(Value::Number(number)) => number
            .as_i64()
            .ok_or_else(|| PushError::bad_request(format!("{field} must be an integer"))),
        Some(Value::String(text)) => text
            .trim()
            .parse::<i64>()
            .map_err(|_| PushError::bad_request(format!("{field} must be an integer"))),
        _ => Err(PushError::bad_request(format!("{field} is required"))),
    }
}

fn optional_bool(object: &Value, key: &str) -> bool {
    object.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn validate_https_or_local(value: &str, field: &str) -> Result<String, PushError> {
    let trimmed = value.trim();
    let allowed_local = trimmed.starts_with("http://localhost")
        || trimmed.starts_with("http://127.0.0.1")
        || trimmed.starts_with("http://[::1]");
    if trimmed.starts_with("https://") || allowed_local {
        Ok(trimmed.trim_end_matches('/').to_string())
    } else {
        Err(PushError::bad_request(format!(
            "{field} must use https (loopback http is allowed only for local tests)"
        )))
    }
}

fn optional_endpoint(object: &Value, key: &str) -> Result<Option<String>, PushError> {
    optional_str(object, key)
        .map(|value| validate_https_or_local(value, key))
        .transpose()
}

impl PushProviderFactory for OpenLibsPushProviderFactory {
    fn build(
        &self,
        provider: &str,
        config: &Value,
        secret: &Value,
    ) -> Result<Arc<dyn PushProvider>, PushError> {
        let normalized = provider.trim().to_ascii_lowercase();
        if !config.is_object() {
            return Err(PushError::bad_request("config must be a JSON object"));
        }
        if !secret.is_object() {
            return Err(PushError::bad_request("secret must be a JSON object"));
        }
        let client: Arc<dyn PushProvider> = match normalized.as_str() {
            "apns" => {
                let mut client = ApnsClient::new(
                    ApnsClientConfig {
                        team_id: require_str(config, "teamId", "config.teamId")?.to_string(),
                        key_id: require_str(config, "keyId", "config.keyId")?.to_string(),
                        private_key_pem: require_str(secret, "privateKey", "secret.privateKey")?
                            .to_string(),
                        topic: require_str(config, "topic", "config.topic")?.to_string(),
                        environment: ApnsEnvironment::from_sandbox(optional_bool(
                            config, "sandbox",
                        )),
                    },
                    self.transport.clone(),
                )
                .map_err(|error| {
                    PushError::bad_request(format!("invalid APNs credentials: {error}"))
                })?;
                if let Some(origin) = optional_endpoint(config, "apiOrigin")? {
                    client = client.with_origin(origin);
                }
                Arc::new(client)
            }
            "fcm" => Arc::new(
                FcmClient::from_service_account(
                    require_str(config, "projectId", "config.projectId")?,
                    require_str(secret, "serviceAccountJson", "secret.serviceAccountJson")?,
                    self.transport.clone(),
                )
                .map_err(|error| {
                    PushError::bad_request(format!("invalid FCM service account: {error}"))
                })?,
            ),
            "hms" => {
                let mut client = HmsClient::new(
                    require_str(config, "appId", "config.appId")?,
                    HmsCredentials::new(
                        require_str(secret, "clientId", "secret.clientId")?,
                        require_str(secret, "clientSecret", "secret.clientSecret")?,
                    ),
                    self.transport.clone(),
                );
                if let Some(origin) = optional_endpoint(config, "apiOrigin")? {
                    client = client.with_endpoint_origin(origin);
                }
                if let Some(token_url) = optional_endpoint(config, "tokenUrl")? {
                    client = client.with_token_url(token_url);
                }
                Arc::new(client)
            }
            "honor" => {
                let mut client = HonorClient::new(
                    require_str(config, "appId", "config.appId")?,
                    HonorCredentials::new(
                        require_str(secret, "clientId", "secret.clientId")?,
                        require_str(secret, "clientSecret", "secret.clientSecret")?,
                    ),
                    self.transport.clone(),
                );
                if let Some(origin) = optional_endpoint(config, "apiOrigin")? {
                    client = client.with_endpoint_origin(origin);
                }
                if let Some(token_url) = optional_endpoint(config, "tokenUrl")? {
                    client = client.with_token_url(token_url);
                }
                Arc::new(client)
            }
            "xiaomi" => {
                let mut client = XiaomiClient::new(
                    require_str(secret, "appSecret", "secret.appSecret")?,
                    self.transport.clone(),
                );
                if let Some(package) = optional_str(config, "packageName") {
                    client = client.with_package_name(package);
                }
                if let Some(origin) = optional_endpoint(config, "apiOrigin")? {
                    client = client.with_origin(origin);
                }
                Arc::new(client)
            }
            "oppo" => {
                let mut client = OppoClient::new(
                    OppoCredentials::new(
                        require_str(config, "appKey", "config.appKey")?,
                        require_str(secret, "masterSecret", "secret.masterSecret")?,
                    ),
                    self.transport.clone(),
                );
                if let Some(channel) = optional_str(config, "channelId") {
                    client = client.with_channel_id(channel);
                }
                if let Some(origin) = optional_endpoint(config, "apiOrigin")? {
                    client = client.with_origin(origin);
                }
                Arc::new(client)
            }
            "vivo" => {
                let mut client = VivoClient::new(
                    VivoCredentials::new(
                        require_i64(config, "appId", "config.appId")?,
                        require_str(config, "appKey", "config.appKey")?,
                        require_str(secret, "appSecret", "secret.appSecret")?,
                    ),
                    self.transport.clone(),
                );
                if let Some(origin) = optional_endpoint(config, "apiOrigin")? {
                    client = client.with_origin(origin);
                }
                Arc::new(client)
            }
            "meizu" => {
                let mut client = MeizuClient::new(
                    MeizuCredentials::new(
                        require_str(config, "appId", "config.appId")?,
                        require_str(secret, "appSecret", "secret.appSecret")?,
                    ),
                    self.transport.clone(),
                );
                if let Some(origin) = optional_endpoint(config, "apiOrigin")? {
                    client = client.with_origin(origin);
                }
                Arc::new(client)
            }
            "web_push" => Arc::new(
                WebPushClient::new(
                    WebPushConfig {
                        subject: require_str(config, "subject", "config.subject")?.to_string(),
                        public_key: require_str(config, "publicKey", "config.publicKey")?
                            .to_string(),
                        private_key: require_str(secret, "privateKey", "secret.privateKey")?
                            .to_string(),
                    },
                    self.transport.clone(),
                )
                .map_err(|error| {
                    PushError::bad_request(format!("invalid Web Push VAPID config: {error}"))
                })?,
            ),
            "wns" => {
                let mut client = WnsClient::new(
                    WnsCredentials::new(
                        require_str(secret, "packageSid", "secret.packageSid")?,
                        require_str(secret, "clientSecret", "secret.clientSecret")?,
                    ),
                    self.transport.clone(),
                );
                if let Some(token_url) = optional_endpoint(config, "tokenUrl")? {
                    client = client.with_token_url(token_url);
                }
                Arc::new(client)
            }
            "amazon_sns" => {
                let mut credentials = AwsCredentials::new(
                    require_str(secret, "accessKeyId", "secret.accessKeyId")?,
                    require_str(secret, "secretAccessKey", "secret.secretAccessKey")?,
                );
                if let Some(token) = optional_str(secret, "sessionToken") {
                    credentials = credentials.with_session_token(token);
                }
                let mut client = SnsClient::new(
                    require_str(config, "region", "config.region")?,
                    credentials,
                    self.transport.clone(),
                );
                if let Some(endpoint) = optional_endpoint(config, "endpoint")? {
                    client = client.with_endpoint(endpoint);
                }
                Arc::new(client)
            }
            "aliyun_push" => {
                use sdkwork_open::aliyun::{AliyunCredentials, AliyunPushClient};
                let mut credentials = AliyunCredentials::new(
                    require_str(secret, "accessKeyId", "secret.accessKeyId")?,
                    require_str(secret, "accessKeySecret", "secret.accessKeySecret")?,
                );
                if let Some(token) = optional_str(secret, "securityToken") {
                    credentials = credentials.with_security_token(token);
                }
                let mut client = AliyunPushClient::new(
                    require_str(config, "appKey", "config.appKey")?,
                    credentials,
                    self.transport.clone(),
                );
                if let Some(endpoint) = optional_endpoint(config, "endpoint")? {
                    client = client.with_endpoint(endpoint);
                }
                Arc::new(client)
            }
            other => {
                return Err(PushError::bad_request(format!(
                    "unsupported push provider `{other}`"
                )));
            }
        };
        Ok(client)
    }
}
