-- sdkwork:migration
-- id: 0021_push_retention.down
-- engine: postgres
-- module: messaging
-- purpose: Revert message retention and cascade cleanup constraints.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: access-exclusive
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

DROP INDEX IF EXISTS idx_messaging_push_message_retention;

ALTER TABLE messaging_push_receipt
    DROP CONSTRAINT IF EXISTS fk_messaging_push_receipt_delivery;
ALTER TABLE messaging_push_receipt
    ADD CONSTRAINT fk_messaging_push_receipt_delivery
    FOREIGN KEY (tenant_id, organization_id, application_id, environment, delivery_id)
    REFERENCES messaging_push_delivery (tenant_id, organization_id, application_id, environment, delivery_id);

ALTER TABLE messaging_push_delivery
    DROP CONSTRAINT IF EXISTS fk_messaging_push_delivery_message;
ALTER TABLE messaging_push_delivery
    ADD CONSTRAINT fk_messaging_push_delivery_message
    FOREIGN KEY (tenant_id, organization_id, application_id, environment, message_id)
    REFERENCES messaging_push_message (tenant_id, organization_id, application_id, environment, message_id);

ALTER TABLE messaging_push_environment
    DROP CONSTRAINT IF EXISTS ck_messaging_push_environment_message_retention;
ALTER TABLE messaging_push_environment
    DROP COLUMN IF EXISTS message_retention_days;

COMMIT;
