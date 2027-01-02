//! HTTP route manifest for the messaging app API surface.

use sdkwork_web_core::{HttpMethod, HttpRoute, HttpRouteManifest};

const HTTP_ROUTES: &[HttpRoute] = &[
    // Verification codes are pre-session commands used by IAM login,
    // registration, and password reset. They carry the bootstrap Access-Token
    // only; requiring a user session or RBAC permission would break the
    // unauthenticated login/registration flow.
    HttpRoute::credential_entry_bootstrap(
        HttpMethod::Post,
        "/app/v3/api/messaging/verification_codes",
        "messaging",
        "messaging.verificationCodes.create",
    )
    .with_idempotent(true),
    HttpRoute::credential_entry_bootstrap(
        HttpMethod::Post,
        "/app/v3/api/messaging/verification_codes/verify",
        "messaging",
        "messaging.verificationCodes.verify",
    )
    .with_idempotent(true),
    HttpRoute::dual_token(
        HttpMethod::Get,
        "/app/v3/api/messaging/push/devices",
        "messaging",
        "pushDevices.my.list",
    ),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/app/v3/api/messaging/push/devices",
        "messaging",
        "pushDevices.my.register",
    ),
    HttpRoute::dual_token(
        HttpMethod::Patch,
        "/app/v3/api/messaging/push/devices/{deviceId}",
        "messaging",
        "pushDevices.my.update",
    ),
    HttpRoute::dual_token(
        HttpMethod::Delete,
        "/app/v3/api/messaging/push/devices/{deviceId}",
        "messaging",
        "pushDevices.my.unregister",
    ),
    HttpRoute::dual_token(
        HttpMethod::Post,
        "/app/v3/api/messaging/push/receipts",
        "messaging",
        "pushReceipts.create",
    ),
];

pub fn app_route_manifest() -> HttpRouteManifest {
    HttpRouteManifest::new(HTTP_ROUTES)
}

pub fn route_definitions() -> &'static [HttpRoute] {
    HTTP_ROUTES
}

#[cfg(test)]
mod tests {
    use super::*;
    use sdkwork_web_core::RouteAuth;

    #[test]
    fn verification_routes_are_credential_entry_bootstrap() {
        for route in route_definitions()
            .iter()
            .filter(|route| route.path.contains("/verification_codes"))
        {
            assert_eq!(
                route.auth,
                RouteAuth::CredentialEntryBootstrap,
                "{} must accept bootstrap Access-Token without a user session",
                route.operation_id
            );
            assert!(
                route.forbid_credential_headers,
                "{} must reject session credential headers",
                route.operation_id
            );
            assert!(
                route.required_permission.is_none(),
                "{} must not require an RBAC permission before login",
                route.operation_id
            );
        }
    }

    #[test]
    fn route_manifest_validates_auth_for_app_surface() {
        app_route_manifest()
            .validate_route_auth_for_surfaces(&sdkwork_web_core::WebRequestContextProfile::default())
            .expect("messaging app routes must pass surface auth validation");
    }
}
