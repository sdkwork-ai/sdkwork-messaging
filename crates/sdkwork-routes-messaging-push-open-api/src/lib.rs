//! Cloud push Open API route crate (`/messaging/v3/api/push`).

#![warn(missing_docs)]

pub mod auth;
pub mod handlers;
pub mod manifest;
pub mod paths;

pub use auth::{PushOpenApiResolver, principal_from_credential, principal_from_parts};
pub use handlers::{PushOpenRouterState, build_open_api_router};
pub use manifest::{API_SURFACE, ROUTES, route_manifest};
pub use paths::PREFIX;

use std::sync::Arc;

use axum::Router;
use sdkwork_messaging_push_service::PushService;
use sdkwork_web_axum::{WebFrameworkLayer, with_web_request_context};
use sdkwork_web_core::WebRequestContextProfile;

/// Wraps the cloud push Open API router with the standard framework pipeline.
pub fn wrap_open_api_router(service: Arc<PushService>, router: Router) -> Router {
    let resolver = PushOpenApiResolver::new(service);
    let profile = WebRequestContextProfile {
        open_api_prefixes: vec!["/messaging/v3/api".to_string()],
        public_path_prefixes: Vec::new(),
        ..WebRequestContextProfile::default()
    };
    let layer = WebFrameworkLayer::new(resolver)
        .with_profile(profile)
        .with_route_manifest(route_manifest());
    with_web_request_context(router, layer)
}

/// Builds the public cloud push Open API router.
pub fn build_public_app(service: Arc<PushService>) -> Router {
    let router = build_open_api_router(service.clone());
    wrap_open_api_router(service, router)
}

/// Business router export used by the application API assembly.
pub fn gateway_mount_business(service: Arc<PushService>) -> Router {
    build_public_app(service)
}

/// Manifest export used by the application API assembly.
#[must_use]
pub fn gateway_route_manifest() -> sdkwork_web_core::HttpRouteManifest {
    route_manifest()
}
