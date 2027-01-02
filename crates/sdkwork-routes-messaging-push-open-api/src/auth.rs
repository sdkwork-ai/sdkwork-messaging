//! Request context resolver for cloud push application server keys.

use async_trait::async_trait;
use sdkwork_messaging_push_service::domain::PushScope;
use sdkwork_messaging_push_service::{
    PushError, PushErrorKind, PushService, VerifiedPushCredential,
};
use sdkwork_web_core::{
    WebAuthLevel, WebDeploymentMode, WebEnvironment, WebFrameworkError, WebLoginScope,
    WebRequestContextResolver, WebRequestPrincipal, WebSubjectType,
};

/// Resolver that authenticates `X-API-Key` with the cloud push credential store.
#[derive(Clone)]
pub struct PushOpenApiResolver {
    service: std::sync::Arc<PushService>,
}

impl PushOpenApiResolver {
    /// Creates a resolver over the shared push service.
    #[must_use]
    pub fn new(service: std::sync::Arc<PushService>) -> Self {
        Self { service }
    }
}

#[async_trait]
impl WebRequestContextResolver for PushOpenApiResolver {
    fn uses_verified_signatures(&self) -> bool {
        true
    }

    async fn resolve_api_key(
        &self,
        raw_api_key: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        let credential = self
            .service
            .verify_api_key(raw_api_key)
            .await
            .map_err(auth_error)?;
        Ok(principal_from_credential(&credential))
    }

    async fn resolve_dual_token(
        &self,
        _raw_auth_token: &str,
        _raw_access_token: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        Err(WebFrameworkError::invalid_credentials(
            "cloud push open-api accepts only application server keys",
        ))
    }

    async fn resolve_access_token(
        &self,
        _raw_access_token: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        Err(WebFrameworkError::invalid_credentials(
            "cloud push open-api accepts only application server keys",
        ))
    }

    async fn resolve_oauth_bearer(
        &self,
        _raw_bearer_token: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        Err(WebFrameworkError::invalid_credentials(
            "cloud push open-api accepts only application server keys",
        ))
    }

    async fn resolve_bearer_auth_token(
        &self,
        _raw_bearer_token: &str,
    ) -> Result<WebRequestPrincipal, WebFrameworkError> {
        Err(WebFrameworkError::invalid_credentials(
            "cloud push open-api accepts only application server keys",
        ))
    }
}

fn auth_error(error: PushError) -> WebFrameworkError {
    let message = error.message().to_owned();
    match error.kind() {
        PushErrorKind::BadRequest => WebFrameworkError::bad_request(message),
        PushErrorKind::Unauthorized => WebFrameworkError::invalid_credentials(message),
        PushErrorKind::Forbidden => WebFrameworkError::forbidden(message),
        PushErrorKind::NotFound => WebFrameworkError::not_found(message),
        PushErrorKind::Conflict => WebFrameworkError::conflict(message),
        PushErrorKind::TooManyRequests => WebFrameworkError::rate_limit_exceeded(message, 60),
        PushErrorKind::Unavailable => WebFrameworkError::dependency_unavailable(message),
        PushErrorKind::Internal => WebFrameworkError::internal_server_error(message),
    }
}

/// Maps a cloud push credential scope to the framework principal.
#[must_use]
pub fn principal_from_credential(credential: &VerifiedPushCredential) -> WebRequestPrincipal {
    principal_from_parts(
        &credential.scope,
        &credential.credential_id,
        &credential.scopes,
        "Cloud push application server key",
    )
}

/// Builds a framework principal for one cloud push scope.
#[must_use]
pub fn principal_from_parts(
    scope: &PushScope,
    credential_id: &str,
    scopes: &[String],
    display_name: &str,
) -> WebRequestPrincipal {
    let environment = match scope.environment.as_str() {
        "development" => WebEnvironment::Dev,
        "test" => WebEnvironment::Test,
        "production" => WebEnvironment::Prod,
        _ => WebEnvironment::Dev,
    };
    let organization = scope.organization_id.to_string();
    let login_scope = if scope.organization_id == 0 {
        WebLoginScope::Tenant
    } else {
        WebLoginScope::Organization
    };
    WebRequestPrincipal::builder()
        .tenant_id(scope.tenant_id.to_string())
        .organization_id(Some(organization))
        .login_scope(login_scope)
        .user_id(credential_id.to_string())
        .session_id(None)
        .app_id(scope.application_id.clone())
        .environment(environment)
        .deployment_mode(WebDeploymentMode::Saas)
        .auth_level(WebAuthLevel::ApiKey)
        .data_scope(vec!["application".to_string()])
        .permission_scope(scopes.to_vec())
        .subject_type(WebSubjectType::ApiKey)
        .api_key_id(Some(credential_id.to_string()))
        .display_name(Some(display_name.to_string()))
        .build()
}

/// Converts a framework environment to the cloud push environment name.
#[must_use]
pub fn environment_name(environment: &WebEnvironment) -> Option<&'static str> {
    match environment {
        WebEnvironment::Dev => Some("development"),
        WebEnvironment::Test => Some("test"),
        WebEnvironment::Prod => Some("production"),
    }
}
