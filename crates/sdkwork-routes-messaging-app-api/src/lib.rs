//! Route crate for the messaging app API (`sdkwork-routes-messaging-app-api`).
//!
//! Owns the pre-auth verification-code surface the IAM PC/H5 runtimes
//! call through the generated messaging app SDK
//! (`messaging.verificationCodes.create/verify`). Issuance and dispatch
//! reuse the shared record-first contract in `sdkwork-iam-web-adapter`
//! against the co-deployed `messaging_*` tables.

pub mod handlers;
pub mod manifest;
pub mod push_handlers;

pub use handlers::{
    app_messaging_router_with_pool, app_messaging_router_with_pool_and_push,
    MessagingAppRouterState, MessagingAppSubject,
};
pub use manifest::{app_route_manifest, route_definitions};
