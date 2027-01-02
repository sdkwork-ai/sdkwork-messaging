//! Cloud push Open API route inventory.

use sdkwork_web_core::{HttpMethod, HttpRoute, HttpRouteManifest};

use crate::paths;

/// API surface classification.
pub const API_SURFACE: &str = "open-api";

const fn route(method: HttpMethod, path: &'static str, operation_id: &'static str) -> HttpRoute {
    HttpRoute::api_key(method, path, "push", operation_id)
}

/// Protected cloud push Open API routes.
pub const ROUTES: &[HttpRoute] = &[
    route(HttpMethod::Get, paths::MESSAGES, "pushMessages.list"),
    route(HttpMethod::Post, paths::MESSAGES, "pushMessages.send"),
    route(HttpMethod::Get, paths::MESSAGE, "pushMessages.retrieve"),
    route(
        HttpMethod::Get,
        paths::MESSAGE_DELIVERIES,
        "pushMessages.deliveries.list",
    ),
    route(
        HttpMethod::Post,
        paths::MESSAGE_CANCEL,
        "pushMessages.cancel",
    ),
    route(HttpMethod::Get, paths::DEVICES, "pushDevices.list"),
    route(HttpMethod::Post, paths::DEVICES, "pushDevices.register"),
    route(HttpMethod::Get, paths::DEVICE, "pushDevices.retrieve"),
    route(HttpMethod::Patch, paths::DEVICE, "pushDevices.update"),
    route(HttpMethod::Delete, paths::DEVICE, "pushDevices.unregister"),
    route(HttpMethod::Get, paths::TEMPLATES, "pushTemplates.list"),
    route(HttpMethod::Post, paths::TEMPLATES, "pushTemplates.create"),
    route(HttpMethod::Put, paths::TEMPLATE, "pushTemplates.update"),
    route(HttpMethod::Delete, paths::TEMPLATE, "pushTemplates.delete"),
    route(HttpMethod::Get, paths::USAGE, "pushUsage.retrieve"),
    route(HttpMethod::Get, paths::USAGE_EXPORT, "pushUsage.export"),
];

/// Returns the route manifest for the Open API surface.
#[must_use]
pub fn route_manifest() -> HttpRouteManifest {
    HttpRouteManifest::new(ROUTES)
}
