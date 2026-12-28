//! 将服务标识保存到运行本身，事件按网站倒序索引，运行期间也执行保留上限。

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
            ALTER TABLE site_runs ADD COLUMN service_key TEXT NOT NULL DEFAULT 'main';
            UPDATE site_runs SET service_key = COALESCE((
                SELECT service_key FROM site_events
                WHERE run_id = site_runs.id ORDER BY id LIMIT 1
            ), 'main');

            CREATE UNIQUE INDEX runs_identity ON site_runs(site_id, id);
            CREATE TABLE next_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                site_id TEXT NOT NULL,
                run_id TEXT NOT NULL,
                operation_id TEXT,
                occurred_at INTEGER NOT NULL,
                level TEXT NOT NULL,
                code TEXT NOT NULL,
                FOREIGN KEY(site_id, run_id) REFERENCES site_runs(site_id, id) ON DELETE CASCADE
            );

            INSERT INTO next_events(id, site_id, run_id, operation_id, occurred_at, level, code)
            SELECT id, site_id, run_id, operation_id, occurred_at, level, code FROM (
                SELECT e.id, r.site_id, e.run_id, e.operation_id, e.occurred_at, e.level, e.code,
                       ROW_NUMBER() OVER (PARTITION BY r.site_id ORDER BY e.id DESC) AS n
                FROM site_events e JOIN site_runs r ON r.id = e.run_id
            ) WHERE n <= 500;
            DROP TABLE site_events;
            ALTER TABLE next_events RENAME TO site_events;
            CREATE INDEX events_by_run ON site_events(run_id, id DESC);
            CREATE INDEX events_by_site ON site_events(site_id, id DESC);

            CREATE TRIGGER limit_site_events AFTER INSERT ON site_events
            BEGIN
                DELETE FROM site_events
                WHERE site_id = NEW.site_id AND id <= (
                    SELECT id FROM site_events WHERE site_id = NEW.site_id
                    ORDER BY id DESC LIMIT 1 OFFSET 500
                );
            END;
        "#,
            )
            .await?;
        Ok(())
    }
}
