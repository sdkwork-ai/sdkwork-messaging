-- OEM email brand identity for birdcoder (birdcoder.com).
--
-- Shared common seeds create OEM-neutral provider accounts and routing rules.
-- This OEM seed fills the installation mailbox username and sender identities
-- from the selected OEM binding. It never stores a credential or secret.
-- Idempotent: fills username only while empty and inserts senders with
-- ON CONFLICT DO NOTHING so operator edits are never overwritten.

UPDATE messaging_email_account
SET config_json = jsonb_set(config_json, '{username}', to_jsonb('no-reply@birdcoder.com'::text), true),
    updated_at = CURRENT_TIMESTAMP
WHERE uuid = 'seed-messaging-email-account-enterprise-mail'
  AND COALESCE(config_json->>'username', '') = '';

-- 2. One sender identity per provider account, all on the installation email
--    domain (birdcoder.com). The enterprise identity is the active default
--    sender; every other identity stays disabled until its provider is
--    configured. The operator replaces the local part only when their mailbox
--    differs.
--
--    The account is resolved by uuid, not by the reserved id. An installation
--    that already holds an operator-authored account with the same provider
--    name keeps it: the unique `(tenant_id, organization_id, name)` index makes
--    the account insert above skip the seeded row, so a sender must attach to
--    the row that actually exists. A provider the operator owns therefore gets
--    no seeded identity, which is what leaves their configuration untouched.
INSERT INTO messaging_email_sender (
    id, uuid, tenant_id, organization_id, account_id, from_address, from_name,
    enabled, created_at, updated_at
)
SELECT v.id, v.uuid, v.tenant_id, v.organization_id, a.id, v.from_address,
       v.from_name, v.enabled, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP
FROM (VALUES
    (950000000201, 'seed-messaging-email-sender-tencent-mail', 100001, 0, 'seed-messaging-email-account-tencent-mail', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000202, 'seed-messaging-email-sender-mail-139', 100001, 0, 'seed-messaging-email-account-mail-139', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000203, 'seed-messaging-email-sender-gmail', 100001, 0, 'seed-messaging-email-account-gmail', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000204, 'seed-messaging-email-sender-microsoft', 100001, 0, 'seed-messaging-email-account-microsoft', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000205, 'seed-messaging-email-sender-aliyun', 100001, 0, 'seed-messaging-email-account-aliyun', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000206, 'seed-messaging-email-sender-tencent', 100001, 0, 'seed-messaging-email-account-tencent', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000207, 'seed-messaging-email-sender-amazon-ses', 100001, 0, 'seed-messaging-email-account-amazon-ses', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000208, 'seed-messaging-email-sender-sendgrid', 100001, 0, 'seed-messaging-email-account-sendgrid', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000209, 'seed-messaging-email-sender-mailgun', 100001, 0, 'seed-messaging-email-account-mailgun', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000210, 'seed-messaging-email-sender-postmark', 100001, 0, 'seed-messaging-email-account-postmark', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000211, 'seed-messaging-email-sender-resend', 100001, 0, 'seed-messaging-email-account-resend', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000212, 'seed-messaging-email-sender-smtp', 100001, 0, 'seed-messaging-email-account-smtp', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000213, 'seed-messaging-email-sender-enterprise-mail', 100001, 0, 'seed-messaging-email-account-enterprise-mail', 'no-reply@birdcoder.com', 'BirdCoder Notifications', TRUE),
    (950000000214, 'seed-messaging-email-sender-tencent-exmail', 100001, 0, 'seed-messaging-email-account-tencent-exmail', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000215, 'seed-messaging-email-sender-aliyun-mail', 100001, 0, 'seed-messaging-email-account-aliyun-mail', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000216, 'seed-messaging-email-sender-netease-qiye', 100001, 0, 'seed-messaging-email-account-netease-qiye', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000217, 'seed-messaging-email-sender-mail-263', 100001, 0, 'seed-messaging-email-account-mail-263', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000218, 'seed-messaging-email-sender-coremail', 100001, 0, 'seed-messaging-email-account-coremail', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000219, 'seed-messaging-email-sender-lark-mail', 100001, 0, 'seed-messaging-email-account-lark-mail', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000220, 'seed-messaging-email-sender-exchange-online', 100001, 0, 'seed-messaging-email-account-exchange-online', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000221, 'seed-messaging-email-sender-sohu-mail', 100001, 0, 'seed-messaging-email-account-sohu-mail', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000222, 'seed-messaging-email-sender-huawei-mail', 100001, 0, 'seed-messaging-email-account-huawei-mail', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000223, 'seed-messaging-email-sender-sina-mail', 100001, 0, 'seed-messaging-email-account-sina-mail', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000224, 'seed-messaging-email-sender-exchange-cn', 100001, 0, 'seed-messaging-email-account-exchange-cn', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE),
    (950000000225, 'seed-messaging-email-sender-google-workspace', 100001, 0, 'seed-messaging-email-account-google-workspace', 'no-reply@birdcoder.com', 'BirdCoder Notifications', FALSE)
) AS v(id, uuid, tenant_id, organization_id, account_uuid, from_address, from_name, enabled)
JOIN messaging_email_account a ON a.uuid = v.account_uuid
ON CONFLICT DO NOTHING;
