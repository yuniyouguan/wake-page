//! 网站、分类和独立的服务配置。登记网站不复制用户源码。

use sea_orm_migration::prelude::*;

/// 每次导入同时写入网站和主服务，预留同一网站下的不同服务键。
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    /// 使用 SQLite 的联合约束确保重复导入和端口竞争不会产生两份记录。
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
            CREATE TABLE categories (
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
            INSERT INTO categories VALUES
                ('tools','tools',NULL,'wrench','blue',0,unixepoch()*1000,unixepoch()*1000),
                ('life','life',NULL,'heart','green',1,unixepoch()*1000,unixepoch()*1000),
                ('design','design',NULL,'palette','purple',2,unixepoch()*1000,unixepoch()*1000);
            CREATE TABLE sites (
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
            CREATE INDEX sites_recent ON sites(last_opened_at DESC);
            CREATE INDEX sites_category ON sites(category_id);
            CREATE TABLE site_services (
                site_id TEXT NOT NULL REFERENCES sites(id) ON DELETE CASCADE,
                service_key TEXT NOT NULL,
                driver TEXT NOT NULL,
                working_dir TEXT NOT NULL,
                port INTEGER NOT NULL UNIQUE CHECK(port BETWEEN 1 AND 65535),
                serve_scope TEXT NOT NULL CHECK(serve_scope IN ('file', 'directory')),
                PRIMARY KEY(site_id, service_key)
            );
        "#,
            )
            .await?;
        Ok(())
    }
}
