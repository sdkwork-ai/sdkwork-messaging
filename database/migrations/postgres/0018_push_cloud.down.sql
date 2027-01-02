-- sdkwork:migration
-- id: 0018_push_cloud.down
-- engine: postgres
-- module: messaging
-- purpose: Revert the cloud push schema. Destroys all cloud push state.
-- reversible: false
-- rollback: forward-fix
-- transactional: true
-- lock: access-exclusive
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

DROP TABLE IF EXISTS messaging_push_usage;
DROP TABLE IF EXISTS messaging_push_receipt;
DROP TABLE IF EXISTS messaging_push_delivery;
DROP TABLE IF EXISTS messaging_push_message;
DROP TABLE IF EXISTS messaging_push_template;
DROP TABLE IF EXISTS messaging_push_endpoint;
DROP TABLE IF EXISTS messaging_push_provider_account;
DROP TABLE IF EXISTS messaging_push_credential;
DROP TABLE IF EXISTS messaging_push_environment;
DROP TABLE IF EXISTS messaging_push_application;

COMMIT;
