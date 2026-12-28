//! 数据库只由原生端持有。首版启动时初始化完整 SQLite schema，不承担旧库升级。

pub mod entity;
mod schema;

use crate::error::{DATABASE, Issue, Result};
use sea_orm::{ConnectOptions, Database, DatabaseConnection};
use std::{path::Path, time::Duration};

/// 统计消费者在退出时需要留出一次完整的 SQLite 等锁时间。
pub const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// 对本地小型网站库串行写入。直接传入文件路径，避免中文、空格和 URL 特殊字符被重新解释。
pub async fn connect(folder: &Path) -> Result<DatabaseConnection> {
    tokio::fs::create_dir_all(folder).await.map_err(|error| {
        log::error!("无法创建数据目录 I/O {:?}", error.kind());
        DATABASE
    })?;
    let file = folder.join("wakepage.sqlite3");
    let mut options = ConnectOptions::new("sqlite://wakepage.sqlite3");
    options
        .max_connections(1)
        .sqlx_logging(false)
        .map_sqlx_sqlite_opts(move |opts| {
            opts.filename(&file)
                .create_if_missing(true)
                .foreign_keys(true)
                .busy_timeout(BUSY_TIMEOUT)
        });
    let db = Database::connect(options).await?;
    schema::initialize(&db)
        .await
        .map_err(|error| Issue::database("初始化网站库", error))?;
    Ok(db)
}
