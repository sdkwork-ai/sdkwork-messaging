-- sdkwork:migration
-- id: 0017_rename_credential_readiness_function
-- engine: postgres
-- module: messaging
-- purpose: Rename the credential-readiness probe to `messaging_credential_ready`
--   so the messaging schema no longer carries a legacy provider-account prefix.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

CREATE OR REPLACE FUNCTION messaging_credential_ready(p_account_id TEXT)
RETURNS BOOLEAN
LANGUAGE plpgsql
STABLE
AS $$
DECLARE
    ready BOOLEAN := FALSE;
BEGIN
    IF p_account_id IS NULL OR btrim(p_account_id) = '' THEN
        RETURN FALSE;
    END IF;
    IF to_regclass('iam_provider_credential') IS NULL THEN
        RETURN FALSE;
    END IF;
    EXECUTE
        'SELECT EXISTS (SELECT 1 FROM iam_provider_credential c '
        'WHERE c.provider_account_id = $1 AND c.status = ''active'' '
        'AND c.deleted_at IS NULL)'
    INTO ready
    USING p_account_id;
    RETURN COALESCE(ready, FALSE);
END;
$$;

DROP FUNCTION IF EXISTS messaging_provider_account_ready(TEXT);

COMMIT;
