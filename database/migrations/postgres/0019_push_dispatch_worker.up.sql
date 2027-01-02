-- sdkwork:migration
-- id: 0019_push_dispatch_worker
-- engine: postgres
-- module: messaging
-- purpose: Add lease and retry scheduling columns for durable scheduled
--   message dispatch and delivery retries handled by the cloud push worker.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

ALTER TABLE messaging_push_message
    ADD COLUMN IF NOT EXISTS locked_until TIMESTAMPTZ;
ALTER TABLE messaging_push_message
    ADD COLUMN IF NOT EXISTS lock_owner VARCHAR(64);

ALTER TABLE messaging_push_delivery
    ADD COLUMN IF NOT EXISTS next_attempt_at TIMESTAMPTZ;
ALTER TABLE messaging_push_delivery
    ADD COLUMN IF NOT EXISTS locked_until TIMESTAMPTZ;
ALTER TABLE messaging_push_delivery
    ADD COLUMN IF NOT EXISTS lock_owner VARCHAR(64);

CREATE INDEX IF NOT EXISTS idx_messaging_push_message_due
    ON messaging_push_message (scheduled_at, message_id)
    WHERE status = 'scheduled';

CREATE INDEX IF NOT EXISTS idx_messaging_push_message_lease
    ON messaging_push_message (locked_until, message_id)
    WHERE status = 'sending';

CREATE INDEX IF NOT EXISTS idx_messaging_push_delivery_due
    ON messaging_push_delivery
        (tenant_id, organization_id, application_id, environment, status, next_attempt_at, delivery_id)
    WHERE status = 'queued';

COMMIT;
