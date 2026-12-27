-- sdkwork:migration
-- id: 0016_messaging_reference_indexes
-- engine: postgres
-- module: messaging
-- purpose: Add leading supporting indexes for foreign-key/reference columns
--   (DATABASE_SPEC.md section 10.1, DB180) so parent mutations and joins do not
--   scan child tables.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (concurrent builds; does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min
--
-- Run each statement outside a transaction (CREATE INDEX CONCURRENTLY is
-- rejected inside one). An interrupted build may leave an invalid index; drop
-- that exact invalid index and rerun.

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_messaging_notification_recipient_notification_id
    ON messaging_notification_recipient (notification_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_messaging_announcement_audience_announcement_id
    ON messaging_announcement_audience (announcement_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_messaging_announcement_receipt_announcement_id
    ON messaging_announcement_receipt (announcement_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_messaging_push_delivery_push_message_id
    ON messaging_push_delivery (push_message_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_messaging_push_delivery_push_device_id
    ON messaging_push_delivery (push_device_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_messaging_outbound_delivery_outbound_message_id
    ON messaging_outbound_delivery (outbound_message_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_messaging_verification_challenge_outbound_message_id
    ON messaging_verification_challenge (outbound_message_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_messaging_verification_attempt_challenge_id
    ON messaging_verification_attempt (challenge_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_messaging_template_provider_template_id
    ON messaging_template_provider (template_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_messaging_email_sender_account_id
    ON messaging_email_sender (account_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_messaging_sms_signature_account_id
    ON messaging_sms_signature (account_id);
