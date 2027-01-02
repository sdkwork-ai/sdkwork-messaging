//! Application API assembly bootstrap for sdkwork-messaging.

use std::sync::Arc;

use sdkwork_database_sqlx::DatabasePool;
use sdkwork_messaging_push_repository_sqlx::PostgresPushStore;
use sdkwork_messaging_push_service::{
    AesGcmPushSecretCodec, OpenLibsPushProviderFactory, PushService,
};
use sdkwork_routes_messaging_backend_api::{
    gateway_mount_with_push, gateway_route_manifest, wrap_router_with_web_framework_from_env,
    MessageIdGenerator, MessagingAdminStore,
};
use sdkwork_web_bootstrap::{
    ApiAssemblyContribution, DatabasePoolReadinessCheck, ReadinessCheck, WebModule,
};
use sdkwork_web_core::HttpRouteManifest;

/// Indivisible host-neutral API assembly contribution (web-bootstrap contract,
/// API_ASSEMBLY_SPEC.md section 4).
pub type ApiAssembly = ApiAssemblyContribution;

pub(crate) fn readiness_check(pool: &DatabasePool) -> Arc<dyn ReadinessCheck> {
    // PostgreSQL-only by DATABASE_SPEC; the canonical pool check keeps the
    // assembly compiling when the unified feature graph enables sqlite.
    Arc::new(DatabasePoolReadinessCheck::new(pool.clone()))
}

/// Allocates the process-shared platform snowflake generator (§6.1/DB049)
/// and falls back to the documented local generator when the node registry
/// is unavailable, so bootstrapping never hard-fails on ID infrastructure.
async fn allocate_admin_store(
    pool: DatabasePool,
) -> Result<Arc<dyn MessagingAdminStore + Send + Sync>, String> {
    // PostgreSQL-only by DATABASE_SPEC (authoritative-server persistence);
    // other engines are rejected at runtime instead of failing to compile.
    let Some(pg_pool) = pool.as_postgres() else {
        return Err("messaging requires a PostgreSQL database pool".to_owned());
    };
    let generator: Arc<dyn MessageIdGenerator> =
        match sdkwork_database_id::SnowflakeNodeAllocator::allocate_process_generator(
            &pool,
            &sdkwork_database_id::NodeAllocatorConfig::from_service_name("messaging"),
        )
        .await
        {
            Ok((generator, _lease)) => Arc::new(
                sdkwork_routes_messaging_backend_api::PlatformSnowflakeIdGenerator::new(generator),
            ),
            Err(error) => {
                eprintln!(
                    "messaging: platform ID node allocation unavailable ({error}); \
                     using the local monotonic generator fallback"
                );
                Arc::new(sdkwork_routes_messaging_backend_api::LocalMonotonicIdGenerator::new())
            }
        };

    Ok(Arc::new(
        sdkwork_routes_messaging_backend_api::PostgresMessagingAdminStore::with_id_generator(
            pg_pool.clone(),
            generator,
        ),
    ))
}

/// Builds the cloud push service over the shared PostgreSQL pool and
/// `sdkwork-open-libs` provider adapters.
pub(crate) fn build_push_service(pool: &sqlx::PgPool) -> Result<Arc<PushService>, String> {
    let store = Arc::new(PostgresPushStore::new(pool.clone()));
    let codec = Arc::new(AesGcmPushSecretCodec::from_env());
    let factory = Arc::new(
        OpenLibsPushProviderFactory::new()
            .map_err(|error| format!("build push provider factory failed: {error}"))?,
    );
    Ok(Arc::new(PushService::new(store, codec, factory)))
}

/// Spawns the durable cloud push dispatch worker owned by the API host
/// process. Disable with `SDKWORK_MESSAGING_PUSH_WORKER_ENABLED=false`.
pub(crate) fn spawn_push_worker(service: Arc<PushService>) {
    let config = sdkwork_messaging_push_service::PushDispatchWorkerConfig::from_env();
    if !config.enabled {
        return;
    }
    let Ok(handle) = tokio::runtime::Handle::try_current() else {
        eprintln!("messaging push dispatch worker skipped: no Tokio runtime available");
        return;
    };
    let worker_id = sdkwork_messaging_push_service::push_worker_id();
    handle.spawn(sdkwork_messaging_push_service::run_push_dispatch_worker(
        service, worker_id, config,
    ));
}

pub async fn assemble_business_routes() -> Result<ApiAssembly, String> {
    let host = sdkwork_messaging_database_host::bootstrap_messaging_database_from_env()
        .await
        .map_err(|error| format!("bootstrap messaging database failed: {error}"))?;
    let pool = host.pool();

    let admin_store = allocate_admin_store(pool.clone()).await?;

    let Some(app_pool) = pool.as_postgres().cloned() else {
        return Err("messaging requires a PostgreSQL database pool".to_owned());
    };
    let push_service = build_push_service(&app_pool)?;
    spawn_push_worker(push_service.clone());
    let app_router = sdkwork_routes_messaging_app_api::app_messaging_router_with_pool_and_push(
        app_pool,
        push_service.clone(),
    );
    let iam_router = wrap_router_with_web_framework_from_env(
        gateway_mount_with_push(admin_store, push_service.clone()).merge(app_router),
    )
    .await;
    let open_api_router =
        sdkwork_routes_messaging_push_open_api::gateway_mount_business(push_service);
    let router = iam_router.merge(open_api_router);
    let mut routes = gateway_route_manifest().routes().to_vec();
    routes.extend(
        sdkwork_routes_messaging_app_api::app_route_manifest()
            .routes()
            .iter()
            .cloned(),
    );
    routes.extend(
        sdkwork_routes_messaging_push_open_api::gateway_route_manifest()
            .routes()
            .iter()
            .cloned(),
    );

    ApiAssemblyContribution::from_manifest(
        "sdkwork-messaging",
        "SDKWork Messaging API",
        router,
        HttpRouteManifest::from_owned_routes(routes),
        Vec::new(),
        readiness_check(pool),
    )
}

pub async fn assemble_api_router() -> Result<ApiAssembly, String> {
    assemble_business_routes().await
}

/// Canonical Web Module definition for this application
/// (API_ASSEMBLY_SPEC §4.1.1): the complete HTTP surface — every route,
/// manifest, and OpenAPI document of this owner — as one installable module.
pub async fn web_module() -> Result<WebModule, String> {
    Ok(WebModule::from_contribution(assemble_api_router().await?))
}
