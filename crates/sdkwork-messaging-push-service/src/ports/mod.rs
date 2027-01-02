//! Ports consumed by the cloud push application service.

mod store;

pub use store::PushStore;

use std::sync::Arc;

use async_trait::async_trait;
use sdkwork_open::push::PushProvider;
use serde_json::Value;

use crate::domain::EncodedPushSecret;
use crate::error::PushError;

/// Context bound into secret encryption for domain separation.
#[derive(Clone, Debug)]
pub struct PushSecretContext {
    /// Tenant id.
    pub tenant_id: i64,
    /// Organization id.
    pub organization_id: i64,
    /// Application id.
    pub application_id: String,
    /// Environment.
    pub environment: String,
    /// Secret purpose (for example `provider_account` or `endpoint_token`).
    pub purpose: String,
}

/// Secret encryption port.
pub trait PushSecretCodec: Send + Sync {
    /// Encrypts UTF-8 secret material.
    ///
    /// # Errors
    ///
    /// Returns a safe error when the key is unavailable or encryption fails.
    fn encode(
        &self,
        context: &PushSecretContext,
        plaintext: &str,
    ) -> Result<EncodedPushSecret, PushError>;

    /// Decrypts previously encoded secret material.
    ///
    /// # Errors
    ///
    /// Returns a safe error when the key is unavailable, the key id is stale,
    /// or the ciphertext fails authentication.
    fn decode(
        &self,
        context: &PushSecretContext,
        key_id: &str,
        ciphertext: &str,
    ) -> Result<String, PushError>;
}

/// Provider adapter factory resolving tenant configuration to open-libs clients.
#[async_trait]
pub trait PushProviderFactory: Send + Sync {
    /// Builds a provider client from non-secret config and secret JSON.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when configuration is missing or invalid.
    fn build(
        &self,
        provider: &str,
        config: &Value,
        secret: &Value,
    ) -> Result<Arc<dyn PushProvider>, PushError>;
}
