//! HTTP route manifest for the messaging app API surface.

use sdkwork_web_core::{HttpMethod, HttpRoute, HttpRouteManifest};

const HTTP_ROUTES: &[HttpRoute] = &[
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/app/v3/api/messaging/verification_codes",
        "messaging",
        "messaging.verificationCodes.create",
    )
    .with_required_permission("messaging.verificationCodes.post")
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/app/v3/api/messaging/verification_codes/verify",
        "messaging",
        "messaging.verificationCodes.verify",
    )
    .with_required_permission("messaging.verificationCodes.post")
    .with_idempotent(true),
];

pub fn app_route_manifest() -> HttpRouteManifest {
    HttpRouteManifest::new(HTTP_ROUTES)
}

pub fn route_definitions() -> &'static [HttpRoute] {
    HTTP_ROUTES
}
