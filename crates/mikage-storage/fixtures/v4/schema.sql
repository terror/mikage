CREATE TABLE events ( sequence INTEGER PRIMARY KEY AUTOINCREMENT, event TEXT NOT NULL, at INTEGER, command_id TEXT, thread_id TEXT ) STRICT
CREATE TABLE receipts ( command_id TEXT PRIMARY KEY, thread_id TEXT, sequence INTEGER NOT NULL, status TEXT NOT NULL, response TEXT, error TEXT, accepted_at INTEGER NOT NULL ) STRICT
CREATE TABLE outbox ( id TEXT PRIMARY KEY, command_id TEXT NOT NULL, thread_id TEXT, lane TEXT NOT NULL, effect TEXT NOT NULL, status TEXT NOT NULL, attempts INTEGER NOT NULL DEFAULT 0, available_at INTEGER NOT NULL, last_error TEXT, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL ) STRICT
CREATE INDEX outbox_claim ON outbox (status, available_at)
CREATE INDEX outbox_thread ON outbox (thread_id, status)
CREATE TABLE metadata ( key TEXT PRIMARY KEY, value TEXT NOT NULL ) STRICT
