-- sdkwork:migration
-- id: 0020_push_quota_and_rate_limit.down
-- engine: postgres
-- module: messaging
-- purpose: Revert environment quota/rate-limit columns and usage period width.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: access-exclusive
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

DELETE FROM messaging_push_usage WHERE metric = 'rate.minute';

ALTER TABLE messaging_push_usage
    ALTER COLUMN period TYPE VARCHAR(7);

ALTER TABLE messaging_push_environment
    DROP CONSTRAINT IF EXISTS ck_messaging_push_environment_rate_limit;
ALTER TABLE messaging_push_environment
    DROP CONSTRAINT IF EXISTS ck_messaging_push_environment_quota;
ALTER TABLE messaging_push_environment
    DROP COLUMN IF EXISTS rate_limit_per_minute;
ALTER TABLE messaging_push_environment
    DROP COLUMN IF EXISTS monthly_message_quota;

COMMIT;
