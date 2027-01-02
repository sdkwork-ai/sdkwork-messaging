-- sdkwork:migration
-- id: 0021_push_retention
-- engine: postgres
-- module: messaging
-- purpose: Add per-environment message history retention and cascade
--   delivery/receipt cleanup when retained messages are purged.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

ALTER TABLE messaging_push_environment
    ADD COLUMN IF NOT EXISTS message_retention_days BIGINT NOT NULL DEFAULT 0;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'ck_messaging_push_environment_message_retention'
    ) THEN
        ALTER TABLE messaging_push_environment
            ADD CONSTRAINT ck_messaging_push_environment_message_retention
            CHECK (message_retention_days >= 0 AND message_retention_days <= 3650);
    END IF;
END
$$;

ALTER TABLE messaging_push_delivery
    DROP CONSTRAINT IF EXISTS fk_messaging_push_delivery_message;
ALTER TABLE messaging_push_delivery
    ADD CONSTRAINT fk_messaging_push_delivery_message
    FOREIGN KEY (tenant_id, organization_id, application_id, environment, message_id)
    REFERENCES messaging_push_message (tenant_id, organization_id, application_id, environment, message_id)
    ON DELETE CASCADE;

ALTER TABLE messaging_push_receipt
    DROP CONSTRAINT IF EXISTS fk_messaging_push_receipt_delivery;
ALTER TABLE messaging_push_receipt
    ADD CONSTRAINT fk_messaging_push_receipt_delivery
    FOREIGN KEY (tenant_id, organization_id, application_id, environment, delivery_id)
    REFERENCES messaging_push_delivery (tenant_id, organization_id, application_id, environment, delivery_id)
    ON DELETE CASCADE;

CREATE INDEX IF NOT EXISTS idx_messaging_push_message_retention
    ON messaging_push_message (status, updated_at, message_id);

COMMIT;
