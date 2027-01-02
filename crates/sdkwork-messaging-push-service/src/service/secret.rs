//! AES-256-GCM secret codec for push provider credentials and device tokens.

use sdkwork_utils_rust::{aes_gcm_decrypt, aes_gcm_encrypt, derive_aes_256_key, sha256_hash};

use crate::domain::EncodedPushSecret;
use crate::error::PushError;
use crate::ports::{PushSecretCodec, PushSecretContext};

const KEY_ID_DEV: &str = "dev-local";
const DEFAULT_KEY_SALT: &[u8] = b"sdkwork-messaging-push-secret";
const DEFAULT_KEY_INFO: &[u8] = b"sdkwork-messaging:push-secret:v1";

/// Default AEAD secret codec backed by `sdkwork-utils-rust`.
#[derive(Clone)]
pub struct AesGcmPushSecretCodec {
    key_id: String,
    key: Option<[u8; 32]>,
    misconfiguration: Option<String>,
}

impl AesGcmPushSecretCodec {
    /// Creates a codec from a master secret.
    #[must_use]
    pub fn new(key_id: impl Into<String>, master_secret: &[u8]) -> Self {
        let key = derive_aes_256_key(master_secret, DEFAULT_KEY_SALT, DEFAULT_KEY_INFO);
        Self {
            key_id: key_id.into(),
            key: Some(key),
            misconfiguration: None,
        }
    }

    /// Reads `SDKWORK_MESSAGING_PUSH_SECRET_ENCRYPTION_KEY`.
    ///
    /// Production refuses to fall back to the development key.
    #[must_use]
    pub fn from_env() -> Self {
        match std::env::var("SDKWORK_MESSAGING_PUSH_SECRET_ENCRYPTION_KEY") {
            Ok(master) if !master.trim().is_empty() => Self::new(
                format!("key-{}", sha256_hash(master.trim().as_bytes())),
                master.trim().as_bytes(),
            ),
            _ if is_production() => Self {
                key_id: KEY_ID_DEV.to_owned(),
                key: None,
                misconfiguration: Some(
                    "SDKWORK_MESSAGING_PUSH_SECRET_ENCRYPTION_KEY must be set before the \
                     production deployment stores or reads push secrets"
                        .to_owned(),
                ),
            },
            _ => Self::new(
                KEY_ID_DEV,
                b"sdkwork-messaging-push-dev-master-secret-do-not-use-in-prod",
            ),
        }
    }

    fn active_key(&self) -> Result<&[u8; 32], PushError> {
        self.key.as_ref().ok_or_else(|| {
            PushError::unavailable(
                self.misconfiguration
                    .clone()
                    .unwrap_or_else(|| "push secret key is not configured".to_owned()),
            )
        })
    }
}

fn is_production() -> bool {
    std::env::var("SDKWORK_MESSAGING_ENVIRONMENT")
        .map(|value| value.trim().eq_ignore_ascii_case("production"))
        .unwrap_or(false)
}

impl PushSecretCodec for AesGcmPushSecretCodec {
    fn encode(
        &self,
        _context: &PushSecretContext,
        plaintext: &str,
    ) -> Result<EncodedPushSecret, PushError> {
        let key = self.active_key()?;
        let ciphertext = aes_gcm_encrypt(key, plaintext.as_bytes()).map_err(|error| {
            PushError::unavailable(format!("encrypt push secret failed: {error}"))
        })?;
        Ok(EncodedPushSecret {
            ciphertext,
            key_id: self.key_id.clone(),
            fingerprint: sha256_hash(plaintext.as_bytes()),
        })
    }

    fn decode(
        &self,
        _context: &PushSecretContext,
        key_id: &str,
        ciphertext: &str,
    ) -> Result<String, PushError> {
        let key = self.active_key()?;
        if key_id != self.key_id {
            return Err(PushError::unavailable(format!(
                "push secret was encrypted with key `{key_id}` which is no longer active"
            )));
        }
        let plaintext = aes_gcm_decrypt(key, ciphertext).map_err(|error| {
            PushError::unavailable(format!("decrypt push secret failed: {error}"))
        })?;
        String::from_utf8(plaintext)
            .map_err(|_| PushError::unavailable("push secret is not valid UTF-8".to_string()))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]
    use super::*;

    fn context() -> PushSecretContext {
        PushSecretContext {
            tenant_id: 100001,
            organization_id: 0,
            application_id: "app_1".to_string(),
            environment: "production".to_string(),
            purpose: "provider_account".to_string(),
        }
    }

    #[test]
    fn round_trips_push_secret() {
        let codec = AesGcmPushSecretCodec::new("test-key", b"test-master-secret");
        let encoded = codec
            .encode(&context(), "{\"token\":\"secret\"}")
            .expect("encode");
        let decoded = codec
            .decode(&context(), &encoded.key_id, &encoded.ciphertext)
            .expect("decode");
        assert_eq!(decoded, "{\"token\":\"secret\"}");
        assert_eq!(encoded.fingerprint.len(), 64);
    }
}
