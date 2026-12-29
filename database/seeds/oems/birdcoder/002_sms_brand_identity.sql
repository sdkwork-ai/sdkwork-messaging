-- OEM SMS signature identity for birdcoder.
--
-- Shared common seeds create OEM-neutral SMS accounts and routing rules.
-- This OEM seed binds the installation signature placeholder to the selected
-- OEM brand. It never stores a credential or secret.
-- Idempotent: inserts signatures with ON CONFLICT DO NOTHING.

-- 2. One signature identity per provider account on the BirdCoder brand — every
--    supported provider gets exactly one row so the operator never has to
--    create the shape by hand. All of them are enabled, matching the accounts
--    above: the installation ships fully initialized and the operator edits the
--    `BirdCoder` placeholder into the signature their carrier approved.
--
--    `provider_account_id` (the IAM cloud-account binding, migration 0010) is
--    deliberately left NULL: credentials must never be pre-seeded, and the IAM
--    account center owns those rows. The operator either supplies the provider
--    account credential in "编辑" or binds the signature to an IAM cloud account.
--    Without a binding the send path uses the provider account's own stored
--    credential.
--
--    The account is resolved by uuid, not by the reserved id. An installation
--    that already holds an operator-authored account with the same name keeps
--    it: the account insert above is skipped by the unique scope/name index, so
--    a signature must attach to the row that actually exists. A provider the
--    operator owns therefore gets no seeded identity, which is what leaves their
--    configuration untouched.
INSERT INTO messaging_sms_signature (
    id, uuid, tenant_id, organization_id, account_id, sign_name, enabled,
    is_default, created_at, updated_at
)
SELECT v.id, v.uuid, v.tenant_id, v.organization_id, a.id, v.sign_name,
       v.enabled, v.is_default, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP
FROM (VALUES
    (950000000501, 'seed-messaging-sms-signature-aliyun', 100001, 0, 'seed-messaging-sms-account-aliyun', 'BirdCoder', TRUE, FALSE),
    (950000000502, 'seed-messaging-sms-signature-tencent', 100001, 0, 'seed-messaging-sms-account-tencent', 'BirdCoder', TRUE, TRUE),
    (950000000503, 'seed-messaging-sms-signature-huawei', 100001, 0, 'seed-messaging-sms-account-huawei', 'BirdCoder', TRUE, FALSE),
    (950000000504, 'seed-messaging-sms-signature-yuntongxun', 100001, 0, 'seed-messaging-sms-account-yuntongxun', 'BirdCoder', TRUE, FALSE),
    (950000000505, 'seed-messaging-sms-signature-submail', 100001, 0, 'seed-messaging-sms-account-submail', 'BirdCoder', TRUE, FALSE),
    (950000000506, 'seed-messaging-sms-signature-chuanglan', 100001, 0, 'seed-messaging-sms-account-chuanglan', 'BirdCoder', TRUE, FALSE),
    (950000000507, 'seed-messaging-sms-signature-twilio', 100001, 0, 'seed-messaging-sms-account-twilio', 'BirdCoder', TRUE, FALSE),
    (950000000508, 'seed-messaging-sms-signature-generic-http', 100001, 0, 'seed-messaging-sms-account-generic-http', 'BirdCoder', TRUE, FALSE)
) AS v(id, uuid, tenant_id, organization_id, account_uuid, sign_name, enabled, is_default)
JOIN messaging_sms_account a ON a.uuid = v.account_uuid
ON CONFLICT DO NOTHING;
