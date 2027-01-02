-- sdkwork:migration
-- id: 0018_push_cloud
-- engine: postgres
-- module: messaging
-- purpose: Add the cloud push bounded context: multi-tenant applications,
--   environments, server credentials, provider accounts, device endpoints,
--   templates, messages, deliveries, receipts, and usage metering.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

CREATE TABLE IF NOT EXISTS messaging_push_application (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    application_id VARCHAR(64) NOT NULL,
    app_key VARCHAR(64) NOT NULL,
    name VARCHAR(128) NOT NULL,
    description VARCHAR(512) NOT NULL DEFAULT '',
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    created_by VARCHAR(64) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version BIGINT NOT NULL DEFAULT 0,
    CONSTRAINT pk_messaging_push_application PRIMARY KEY (tenant_id, organization_id, application_id),
    CONSTRAINT uk_messaging_push_application_key UNIQUE (tenant_id, organization_id, app_key),
    CONSTRAINT ck_messaging_push_application_id CHECK (char_length(application_id) BETWEEN 1 AND 64),
    CONSTRAINT ck_messaging_push_application_key CHECK (char_length(app_key) BETWEEN 1 AND 64)
);

CREATE INDEX IF NOT EXISTS idx_messaging_push_application_owner
    ON messaging_push_application (tenant_id, organization_id, created_at DESC, application_id);

CREATE TABLE IF NOT EXISTS messaging_push_environment (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    application_id VARCHAR(64) NOT NULL,
    environment VARCHAR(16) NOT NULL,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version BIGINT NOT NULL DEFAULT 0,
    CONSTRAINT pk_messaging_push_environment
        PRIMARY KEY (tenant_id, organization_id, application_id, environment),
    CONSTRAINT ck_messaging_push_environment_name
        CHECK (environment IN ('development', 'test', 'production')),
    CONSTRAINT fk_messaging_push_environment_application
        FOREIGN KEY (tenant_id, organization_id, application_id)
        REFERENCES messaging_push_application (tenant_id, organization_id, application_id)
);

CREATE TABLE IF NOT EXISTS messaging_push_credential (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    application_id VARCHAR(64) NOT NULL,
    environment VARCHAR(16) NOT NULL,
    credential_id VARCHAR(64) NOT NULL,
    name VARCHAR(128) NOT NULL,
    kind VARCHAR(16) NOT NULL DEFAULT 'server',
    key_prefix VARCHAR(64) NOT NULL,
    secret_hash VARCHAR(128) NOT NULL,
    scopes_json JSONB NOT NULL DEFAULT '[]'::JSONB,
    status VARCHAR(16) NOT NULL DEFAULT 'active',
    created_by VARCHAR(64) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_used_at TIMESTAMPTZ,
    revoked_at TIMESTAMPTZ,
    revoked_by VARCHAR(64),
    CONSTRAINT pk_messaging_push_credential
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, credential_id),
    CONSTRAINT uk_messaging_push_credential_prefix UNIQUE (key_prefix),
    CONSTRAINT ck_messaging_push_credential_kind CHECK (kind IN ('server')),
    CONSTRAINT ck_messaging_push_credential_status CHECK (status IN ('active', 'revoked')),
    CONSTRAINT fk_messaging_push_credential_environment
        FOREIGN KEY (tenant_id, organization_id, application_id, environment)
        REFERENCES messaging_push_environment (tenant_id, organization_id, application_id, environment)
);

CREATE INDEX IF NOT EXISTS idx_messaging_push_credential_scope
    ON messaging_push_credential
        (tenant_id, organization_id, application_id, environment, created_at DESC, credential_id);

CREATE TABLE IF NOT EXISTS messaging_push_provider_account (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    application_id VARCHAR(64) NOT NULL,
    environment VARCHAR(16) NOT NULL,
    provider_account_id VARCHAR(64) NOT NULL,
    provider VARCHAR(32) NOT NULL,
    name VARCHAR(128) NOT NULL,
    config_json JSONB NOT NULL DEFAULT '{}'::JSONB,
    secret_ciphertext TEXT,
    secret_key_id VARCHAR(64),
    secret_fingerprint VARCHAR(128),
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    is_default BOOLEAN NOT NULL DEFAULT FALSE,
    created_by VARCHAR(64) NOT NULL DEFAULT '',
    updated_by VARCHAR(64) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version BIGINT NOT NULL DEFAULT 0,
    deleted_at TIMESTAMPTZ,
    CONSTRAINT pk_messaging_push_provider_account
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, provider_account_id),
    CONSTRAINT ck_messaging_push_provider_account_provider
        CHECK (provider ~ '^[a-z0-9_]{2,32}$'),
    CONSTRAINT fk_messaging_push_provider_account_environment
        FOREIGN KEY (tenant_id, organization_id, application_id, environment)
        REFERENCES messaging_push_environment (tenant_id, organization_id, application_id, environment)
);

CREATE UNIQUE INDEX IF NOT EXISTS uk_messaging_push_provider_account_default
    ON messaging_push_provider_account (tenant_id, organization_id, application_id, environment, provider)
    WHERE is_default AND deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_messaging_push_provider_account_delivery
    ON messaging_push_provider_account
        (tenant_id, organization_id, application_id, environment, provider, enabled, deleted_at);

CREATE TABLE IF NOT EXISTS messaging_push_endpoint (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    application_id VARCHAR(64) NOT NULL,
    environment VARCHAR(16) NOT NULL,
    endpoint_id VARCHAR(64) NOT NULL,
    external_user_id VARCHAR(128) NOT NULL,
    device_key VARCHAR(192) NOT NULL,
    platform VARCHAR(32) NOT NULL,
    device_type VARCHAR(32) NOT NULL,
    provider VARCHAR(32) NOT NULL,
    token_hash VARCHAR(128) NOT NULL,
    token_ciphertext TEXT,
    token_key_id VARCHAR(64),
    package_name VARCHAR(256),
    locale VARCHAR(32),
    timezone VARCHAR(64),
    app_version VARCHAR(64),
    os_version VARCHAR(96),
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    opt_in BOOLEAN NOT NULL DEFAULT TRUE,
    status VARCHAR(16) NOT NULL DEFAULT 'active',
    topics_json JSONB NOT NULL DEFAULT '[]'::JSONB,
    metadata_json JSONB NOT NULL DEFAULT '{}'::JSONB,
    last_seen_at TIMESTAMPTZ,
    invalidated_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version BIGINT NOT NULL DEFAULT 0,
    CONSTRAINT pk_messaging_push_endpoint
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, endpoint_id),
    CONSTRAINT uk_messaging_push_endpoint_device
        UNIQUE (tenant_id, organization_id, application_id, environment, device_key),
    CONSTRAINT ck_messaging_push_endpoint_status
        CHECK (status IN ('active', 'invalidated', 'unregistered')),
    CONSTRAINT fk_messaging_push_endpoint_environment
        FOREIGN KEY (tenant_id, organization_id, application_id, environment)
        REFERENCES messaging_push_environment (tenant_id, organization_id, application_id, environment)
);

CREATE INDEX IF NOT EXISTS idx_messaging_push_endpoint_user
    ON messaging_push_endpoint
        (tenant_id, organization_id, application_id, environment, external_user_id, status, updated_at DESC);

CREATE INDEX IF NOT EXISTS idx_messaging_push_endpoint_resolve
    ON messaging_push_endpoint
        (tenant_id, organization_id, application_id, environment, status, enabled, opt_in, provider);

CREATE INDEX IF NOT EXISTS idx_messaging_push_endpoint_topics
    ON messaging_push_endpoint USING GIN (topics_json);

CREATE TABLE IF NOT EXISTS messaging_push_template (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    application_id VARCHAR(64) NOT NULL,
    environment VARCHAR(16) NOT NULL,
    template_id VARCHAR(64) NOT NULL,
    template_code VARCHAR(64) NOT NULL,
    name VARCHAR(128) NOT NULL,
    title_template VARCHAR(256),
    body_template TEXT,
    default_options_json JSONB NOT NULL DEFAULT '{}'::JSONB,
    status VARCHAR(16) NOT NULL DEFAULT 'draft',
    created_by VARCHAR(64) NOT NULL DEFAULT '',
    updated_by VARCHAR(64) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version BIGINT NOT NULL DEFAULT 0,
    deleted_at TIMESTAMPTZ,
    CONSTRAINT pk_messaging_push_template
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, template_id),
    CONSTRAINT ck_messaging_push_template_status
        CHECK (status IN ('draft', 'active', 'disabled')),
    CONSTRAINT fk_messaging_push_template_environment
        FOREIGN KEY (tenant_id, organization_id, application_id, environment)
        REFERENCES messaging_push_environment (tenant_id, organization_id, application_id, environment)
);

CREATE UNIQUE INDEX IF NOT EXISTS uk_messaging_push_template_code
    ON messaging_push_template
        (tenant_id, organization_id, application_id, environment, template_code)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_messaging_push_template_list
    ON messaging_push_template
        (tenant_id, organization_id, application_id, environment, updated_at DESC, template_id)
    WHERE deleted_at IS NULL;

CREATE TABLE IF NOT EXISTS messaging_push_message (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    application_id VARCHAR(64) NOT NULL,
    environment VARCHAR(16) NOT NULL,
    message_id VARCHAR(64) NOT NULL,
    message_key VARCHAR(64) NOT NULL,
    idempotency_key VARCHAR(256) NOT NULL,
    source VARCHAR(32) NOT NULL,
    title VARCHAR(256),
    body TEXT,
    data_json JSONB NOT NULL DEFAULT '{}'::JSONB,
    options_json JSONB NOT NULL DEFAULT '{}'::JSONB,
    target_type VARCHAR(32) NOT NULL,
    target_json JSONB NOT NULL DEFAULT '{}'::JSONB,
    template_code VARCHAR(64),
    status VARCHAR(16) NOT NULL DEFAULT 'accepted',
    total_count BIGINT NOT NULL DEFAULT 0,
    sent_count BIGINT NOT NULL DEFAULT 0,
    delivered_count BIGINT NOT NULL DEFAULT 0,
    failed_count BIGINT NOT NULL DEFAULT 0,
    opened_count BIGINT NOT NULL DEFAULT 0,
    failure_code VARCHAR(128),
    failure_message TEXT,
    scheduled_at TIMESTAMPTZ,
    started_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ,
    created_by VARCHAR(64) NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version BIGINT NOT NULL DEFAULT 0,
    CONSTRAINT pk_messaging_push_message
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, message_id),
    CONSTRAINT uk_messaging_push_message_idempotency
        UNIQUE (tenant_id, organization_id, application_id, environment, idempotency_key),
    CONSTRAINT uk_messaging_push_message_key
        UNIQUE (tenant_id, organization_id, application_id, environment, message_key),
    CONSTRAINT ck_messaging_push_message_status
        CHECK (status IN ('accepted', 'scheduled', 'queued', 'sending', 'sent', 'partial', 'failed', 'cancelled', 'expired')),
    CONSTRAINT ck_messaging_push_message_counts
        CHECK (total_count >= 0 AND sent_count >= 0 AND delivered_count >= 0
               AND failed_count >= 0 AND opened_count >= 0),
    CONSTRAINT fk_messaging_push_message_environment
        FOREIGN KEY (tenant_id, organization_id, application_id, environment)
        REFERENCES messaging_push_environment (tenant_id, organization_id, application_id, environment)
);

CREATE INDEX IF NOT EXISTS idx_messaging_push_message_list
    ON messaging_push_message
        (tenant_id, organization_id, application_id, environment, created_at DESC, message_id);

CREATE TABLE IF NOT EXISTS messaging_push_delivery (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    application_id VARCHAR(64) NOT NULL,
    environment VARCHAR(16) NOT NULL,
    delivery_id VARCHAR(64) NOT NULL,
    message_id VARCHAR(64) NOT NULL,
    endpoint_id VARCHAR(64) NOT NULL,
    external_user_id VARCHAR(128) NOT NULL,
    provider VARCHAR(32) NOT NULL,
    provider_message_id VARCHAR(256),
    status VARCHAR(16) NOT NULL DEFAULT 'queued',
    attempt_count INTEGER NOT NULL DEFAULT 0,
    error_code VARCHAR(128),
    error_message TEXT,
    queued_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    sent_at TIMESTAMPTZ,
    delivered_at TIMESTAMPTZ,
    opened_at TIMESTAMPTZ,
    failed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version BIGINT NOT NULL DEFAULT 0,
    CONSTRAINT pk_messaging_push_delivery
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, delivery_id),
    CONSTRAINT uk_messaging_push_delivery_endpoint
        UNIQUE (tenant_id, organization_id, application_id, environment, message_id, endpoint_id),
    CONSTRAINT ck_messaging_push_delivery_status
        CHECK (status IN ('accepted', 'queued', 'sending', 'sent', 'delivered', 'failed', 'opened', 'clicked', 'cancelled', 'expired')),
    CONSTRAINT ck_messaging_push_delivery_attempts CHECK (attempt_count >= 0),
    CONSTRAINT fk_messaging_push_delivery_message
        FOREIGN KEY (tenant_id, organization_id, application_id, environment, message_id)
        REFERENCES messaging_push_message (tenant_id, organization_id, application_id, environment, message_id),
    CONSTRAINT fk_messaging_push_delivery_endpoint
        FOREIGN KEY (tenant_id, organization_id, application_id, environment, endpoint_id)
        REFERENCES messaging_push_endpoint (tenant_id, organization_id, application_id, environment, endpoint_id)
);

CREATE INDEX IF NOT EXISTS idx_messaging_push_delivery_message
    ON messaging_push_delivery
        (tenant_id, organization_id, application_id, environment, message_id, created_at, delivery_id);

CREATE INDEX IF NOT EXISTS idx_messaging_push_delivery_endpoint
    ON messaging_push_delivery
        (tenant_id, organization_id, application_id, environment, endpoint_id, created_at DESC);

CREATE TABLE IF NOT EXISTS messaging_push_receipt (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    application_id VARCHAR(64) NOT NULL,
    environment VARCHAR(16) NOT NULL,
    receipt_id VARCHAR(64) NOT NULL,
    message_id VARCHAR(64) NOT NULL,
    delivery_id VARCHAR(64) NOT NULL,
    endpoint_id VARCHAR(64) NOT NULL,
    event_type VARCHAR(16) NOT NULL,
    external_user_id VARCHAR(128),
    payload_json JSONB NOT NULL DEFAULT '{}'::JSONB,
    received_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_messaging_push_receipt
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, receipt_id),
    CONSTRAINT uk_messaging_push_receipt_event
        UNIQUE (tenant_id, organization_id, application_id, environment, delivery_id, event_type),
    CONSTRAINT ck_messaging_push_receipt_event
        CHECK (event_type IN ('delivered', 'opened', 'clicked')),
    CONSTRAINT fk_messaging_push_receipt_delivery
        FOREIGN KEY (tenant_id, organization_id, application_id, environment, delivery_id)
        REFERENCES messaging_push_delivery (tenant_id, organization_id, application_id, environment, delivery_id)
);

CREATE INDEX IF NOT EXISTS idx_messaging_push_receipt_message
    ON messaging_push_receipt
        (tenant_id, organization_id, application_id, environment, message_id, received_at DESC);

CREATE TABLE IF NOT EXISTS messaging_push_usage (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    application_id VARCHAR(64) NOT NULL,
    environment VARCHAR(16) NOT NULL,
    metric VARCHAR(64) NOT NULL,
    period VARCHAR(7) NOT NULL,
    count BIGINT NOT NULL DEFAULT 0,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_messaging_push_usage
        PRIMARY KEY (tenant_id, organization_id, application_id, environment, metric, period),
    CONSTRAINT ck_messaging_push_usage_count CHECK (count >= 0),
    CONSTRAINT fk_messaging_push_usage_environment
        FOREIGN KEY (tenant_id, organization_id, application_id, environment)
        REFERENCES messaging_push_environment (tenant_id, organization_id, application_id, environment)
);

COMMIT;
