-- sdkwork:migration
-- id: 0020_push_quota_and_rate_limit
-- engine: postgres
-- module: messaging
-- purpose: Add per-environment monthly message quota and per-minute request
--   rate limits, and widen the usage period key for minute windows.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

ALTER TABLE messaging_push_environment
    ADD COLUMN IF NOT EXISTS monthly_message_quota BIGINT NOT NULL DEFAULT 0;
ALTER TABLE messaging_push_environment
    ADD COLUMN IF NOT EXISTS rate_limit_per_minute BIGINT NOT NULL DEFAULT 0;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'ck_messaging_push_environment_quota'
    ) THEN
        ALTER TABLE messaging_push_environment
            ADD CONSTRAINT ck_messaging_push_environment_quota
            CHECK (monthly_message_quota >= 0);
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'ck_messaging_push_environment_rate_limit'
    ) THEN
        ALTER TABLE messaging_push_environment
            ADD CONSTRAINT ck_messaging_push_environment_rate_limit
            CHECK (rate_limit_per_minute >= 0);
    END IF;
END
$$;

ALTER TABLE messaging_push_usage
    ALTER COLUMN period TYPE VARCHAR(32);

COMMIT;
