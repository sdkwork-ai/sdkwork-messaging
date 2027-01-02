//! Cloud push domain service for the SDKWork messaging module.
//!
//! Owns application/environment scoping, provider credential policy, device
//! registration, message orchestration, bounded fan-out dispatch through
//! `sdkwork-open-libs` adapters, receipts, usage metering, and dashboards.

#![warn(missing_docs)]

pub mod domain;
pub mod error;
pub mod ports;
pub mod service;

pub use error::{PushError, PushErrorKind, validate_environment};
pub use ports::{
    PushProviderFactory, PushSecretCodec, PushSecretContext, PushStore,
};
pub use service::{
    AesGcmPushSecretCodec, OpenLibsPushProviderFactory, PushService, VerifiedPushCredential,
};
