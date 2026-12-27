#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const baseline = readFileSync(path.join(ROOT, 'database/ddl/baseline/postgres/0001_messaging_baseline.sql'), 'utf8');
const up = readFileSync(path.join(ROOT, 'database/migrations/postgres/0016_messaging_reference_indexes.up.sql'), 'utf8');
const down = readFileSync(path.join(ROOT, 'database/migrations/postgres/0016_messaging_reference_indexes.down.sql'), 'utf8');
const expected = ["idx_messaging_notification_recipient_notification_id","idx_messaging_announcement_audience_announcement_id","idx_messaging_announcement_receipt_announcement_id","idx_messaging_push_delivery_push_message_id","idx_messaging_push_delivery_push_device_id","idx_messaging_outbound_delivery_outbound_message_id","idx_messaging_verification_challenge_outbound_message_id","idx_messaging_verification_attempt_challenge_id","idx_messaging_template_provider_template_id","idx_messaging_email_sender_account_id","idx_messaging_sms_signature_account_id"];
for (const name of expected) {
  assert.ok(name.length <= 63, `index name too long: ${name}`);
  assert.ok(baseline.includes(`CREATE INDEX IF NOT EXISTS ${name}`), `baseline missing ${name}`);
  assert.ok(up.includes(`CREATE INDEX CONCURRENTLY IF NOT EXISTS ${name}`), `up missing ${name}`);
  assert.ok(down.includes(`DROP INDEX CONCURRENTLY IF EXISTS ${name}`), `down missing ${name}`);
}
process.stdout.write('messaging-reference-indexes.contract.test.mjs passed (' + expected.length + ' indexes)\n');
