-- sdkwork:migration
-- id: 0016_messaging_reference_indexes
-- engine: postgres
-- module: messaging
-- purpose: Revert the reference/FK supporting indexes.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_messaging_notification_recipient_notification_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_messaging_announcement_audience_announcement_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_messaging_announcement_receipt_announcement_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_messaging_push_delivery_push_message_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_messaging_push_delivery_push_device_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_messaging_outbound_delivery_outbound_message_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_messaging_verification_challenge_outbound_message_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_messaging_verification_attempt_challenge_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_messaging_template_provider_template_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_messaging_email_sender_account_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_messaging_sms_signature_account_id;
