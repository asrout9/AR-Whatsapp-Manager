INSERT OR REPLACE INTO metadata (key, value) VALUES ('last_active_account', 'test-acct-1');
UPDATE accounts SET last_active_at = '2026-11-22T13:00:00Z' WHERE id = 'test-acct-1';