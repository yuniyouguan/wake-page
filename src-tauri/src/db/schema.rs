//! 首版网站库的完整结构。当前版本只初始化新库，不承担旧数据库升级。

use sea_orm::{
    ConnectionTrait, DatabaseBackend, DatabaseConnection, DbErr, Statement, TransactionTrait,
};

const INITIAL_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS categories (
    id TEXT PRIMARY KEY NOT NULL,
    builtin_key TEXT UNIQUE,
    name TEXT,
    icon TEXT NOT NULL,
    color TEXT NOT NULL,
    sort_order INTEGER NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    CHECK(name IS NOT NULL OR builtin_key IS NOT NULL)
);
INSERT OR IGNORE INTO categories VALUES
    ('tools','tools',NULL,'wrench','blue',0,unixepoch()*1000,unixepoch()*1000),
    ('life','life',NULL,'heart','green',1,unixepoch()*1000,unixepoch()*1000),
    ('design','design',NULL,'palette','purple',2,unixepoch()*1000,unixepoch()*1000);

CREATE TABLE IF NOT EXISTS sites (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    root_path TEXT NOT NULL,
    entry TEXT NOT NULL,
    category_id TEXT REFERENCES categories(id) ON DELETE SET NULL,
    open_mode TEXT NOT NULL DEFAULT 'browser',
    favorite_order INTEGER,
    last_opened_at INTEGER,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE(root_path, entry)
);
CREATE INDEX IF NOT EXISTS sites_recent ON sites(last_opened_at DESC);
CREATE INDEX IF NOT EXISTS sites_category ON sites(category_id);

CREATE TABLE IF NOT EXISTS site_services (
    site_id TEXT NOT NULL REFERENCES sites(id) ON DELETE CASCADE,
    service_key TEXT NOT NULL,
    driver TEXT NOT NULL,
    working_dir TEXT NOT NULL,
    port INTEGER NOT NULL UNIQUE CHECK(port BETWEEN 1 AND 65535),
    serve_scope TEXT NOT NULL CHECK(serve_scope IN ('file', 'directory')),
    allow_lan BOOLEAN NOT NULL DEFAULT FALSE,
    header_timeout_seconds INTEGER NOT NULL DEFAULT 10 CHECK(header_timeout_seconds BETWEEN 1 AND 300),
    max_connections INTEGER NOT NULL DEFAULT 64 CHECK(max_connections BETWEEN 1 AND 1024),
    max_connections_per_peer INTEGER NOT NULL DEFAULT 16 CHECK(max_connections_per_peer BETWEEN 1 AND 64 AND max_connections_per_peer <= max_connections),
    PRIMARY KEY(site_id, service_key)
);

CREATE TABLE IF NOT EXISTS site_runs (
    id TEXT PRIMARY KEY NOT NULL,
    site_id TEXT NOT NULL REFERENCES sites(id) ON DELETE CASCADE,
    service_key TEXT NOT NULL,
    started_at INTEGER NOT NULL,
    ready_at INTEGER,
    ended_at INTEGER,
    interrupted_at INTEGER,
    reason TEXT,
    port INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS runs_by_site ON site_runs(site_id, started_at DESC);
CREATE UNIQUE INDEX IF NOT EXISTS runs_identity ON site_runs(site_id, id);

CREATE TABLE IF NOT EXISTS site_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    site_id TEXT NOT NULL,
    run_id TEXT NOT NULL,
    operation_id TEXT,
    occurred_at INTEGER NOT NULL,
    level TEXT NOT NULL,
    code TEXT NOT NULL,
    FOREIGN KEY(site_id, run_id) REFERENCES site_runs(site_id, id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS events_by_run ON site_events(run_id, id DESC);
CREATE INDEX IF NOT EXISTS events_by_site ON site_events(site_id, id DESC);
CREATE TRIGGER IF NOT EXISTS limit_site_events AFTER INSERT ON site_events
BEGIN
    DELETE FROM site_events
    WHERE site_id = NEW.site_id AND id <= (
        SELECT id FROM site_events WHERE site_id = NEW.site_id
        ORDER BY id DESC LIMIT 1 OFFSET 500
    );
END;

CREATE TABLE IF NOT EXISTS site_daily_stats (
    site_id TEXT NOT NULL REFERENCES sites(id) ON DELETE CASCADE,
    day TEXT NOT NULL,
    visitor TEXT NOT NULL,
    views INTEGER NOT NULL,
    PRIMARY KEY(site_id, day, visitor)
);
CREATE INDEX IF NOT EXISTS traffic_by_day ON site_daily_stats(day);
-- 局域网访问可由陌生客户端发起，限制每天每站点的匿名访客摘要数量。
CREATE TRIGGER IF NOT EXISTS limit_daily_visitors AFTER INSERT ON site_daily_stats
WHEN (
    SELECT COUNT(*) FROM site_daily_stats
    WHERE site_id = NEW.site_id AND day = NEW.day
) > 10000
BEGIN
    DELETE FROM site_daily_stats
    WHERE rowid = NEW.rowid;
END;

CREATE TABLE IF NOT EXISTS site_resume (
    site_id TEXT PRIMARY KEY NOT NULL REFERENCES sites(id) ON DELETE CASCADE
);
"#;

/// 初始化首版 schema。已经存在的同版本数据库直接复用，不尝试补齐旧结构。
pub async fn initialize(db: &DatabaseConnection) -> Result<(), DbErr> {
    let exists = db
        .query_one_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'categories' LIMIT 1",
        ))
        .await?
        .is_some();
    if exists {
        return Ok(());
    }

    let txn = db.begin().await?;
    txn.execute_unprepared(INITIAL_SCHEMA).await?;
    txn.commit().await
}
