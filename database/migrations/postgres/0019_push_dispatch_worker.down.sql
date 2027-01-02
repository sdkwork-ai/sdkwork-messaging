-- sdkwork:migration
-- id: 0019_push_dispatch_worker.down
-- engine: postgres
-- module: messaging
-- purpose: Revert cloud push worker lease and retry columns.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: access-exclusive
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

DROP INDEX IF EXISTS idx_messaging_push_delivery_due;
DROP INDEX IF EXISTS idx_messaging_push_message_lease;
DROP INDEX IF EXISTS idx_messaging_push_message_due;

ALTER TABLE messaging_push_delivery
    DROP COLUMN IF EXISTS lock_owner;
ALTER TABLE messaging_push_delivery
    DROP COLUMN IF EXISTS locked_until;
ALTER TABLE messaging_push_delivery
    DROP COLUMN IF EXISTS next_attempt_at;

ALTER TABLE messaging_push_message
    DROP COLUMN IF EXISTS lock_owner;
ALTER TABLE messaging_push_message
    DROP COLUMN IF EXISTS locked_until;

COMMIT;
