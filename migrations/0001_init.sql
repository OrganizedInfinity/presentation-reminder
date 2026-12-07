PRAGMA journal_mode = WAL;

CREATE TABLE IF NOT EXISTS schema_migrations (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS schedule_messages (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    guild_id        INTEGER NOT NULL,
    channel_id      INTEGER NOT NULL,
    message_id      INTEGER,
    title           TEXT NOT NULL,
    class_weekday   INTEGER NOT NULL,
    timezone        TEXT NOT NULL DEFAULT 'UTC',
    start_date      TEXT NOT NULL,
    log_channel_id  INTEGER,
    status          TEXT NOT NULL DEFAULT 'active'
                    CHECK (status IN ('active', 'archived')),
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    archived_at     TEXT,
    UNIQUE (channel_id, message_id)
);

CREATE TABLE IF NOT EXISTS presentation_items (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    schedule_id     INTEGER NOT NULL REFERENCES schedule_messages(id),
    position        INTEGER NOT NULL,
    who             TEXT NOT NULL,
    theme           TEXT NOT NULL DEFAULT '',
    scheduled_date  TEXT,
    status          TEXT NOT NULL DEFAULT 'pending'
                    CHECK (status IN ('pending', 'done', 'skipped', 'archived')),
    source          TEXT NOT NULL DEFAULT 'manual'
                    CHECK (source IN ('manual', 'csv')),
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    done_at         TEXT,
    archived_at     TEXT
);

CREATE INDEX IF NOT EXISTS idx_items_schedule
    ON presentation_items (schedule_id, status, position);

CREATE TABLE IF NOT EXISTS transition_log (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    schedule_id  INTEGER NOT NULL,
    item_id      INTEGER,
    action       TEXT NOT NULL,
    detail       TEXT,
    actor_id     INTEGER,
    created_at   TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_log_schedule
    ON transition_log (schedule_id, created_at);

CREATE TABLE IF NOT EXISTS guild_config (
    guild_id        INTEGER PRIMARY KEY,
    log_channel_id  INTEGER,
    updated_at      TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS presentation_mentions (
    item_id     INTEGER NOT NULL REFERENCES presentation_items(id),
    user_id     INTEGER NOT NULL,
    muted       INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    PRIMARY KEY (item_id, user_id)
);

CREATE INDEX IF NOT EXISTS idx_mentions_user
    ON presentation_mentions (user_id);

CREATE TABLE IF NOT EXISTS reminder_deliveries (
    item_id     INTEGER NOT NULL REFERENCES presentation_items(id),
    kind        TEXT NOT NULL,
    sent_at     TEXT NOT NULL,
    PRIMARY KEY (item_id, kind)
);

INSERT OR IGNORE INTO schema_migrations (version, applied_at)
VALUES (1, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'));
