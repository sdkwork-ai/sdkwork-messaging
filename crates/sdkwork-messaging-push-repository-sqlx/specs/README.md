# SDKWork Cloud Push PostgreSQL Repository

Implements the `PushStore` port with SQLx/PostgreSQL queries over the `messaging_push_*` tables added by migration `0018_push_cloud`, the lease/retry columns and due indexes added by `0019_push_dispatch_worker`, the environment quota/rate-limit columns plus wide usage period added by `0020_push_quota_and_rate_limit`, and the retention column plus cascading delivery/receipt cleanup added by `0021_push_retention`.

Every query binds `(tenant_id, organization_id, application_id, environment)` and never accepts a missing scope value. Migration, schema contract, and baseline evidence are owned by the repository `database/` directory.
