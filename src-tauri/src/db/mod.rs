//! 数据库只由原生端持有。SQLite 的迁移历史和业务数据一起提交。

pub mod entity;
mod migration;

use sea_orm::{ConnectOptions, Database, DatabaseConnection, DbErr};
use std::{path::Path, time::Duration};

/// 对本地小型网站库串行写入。直接传入文件路径，避免中文、空格和 URL 特殊字符被重新解释。
pub async fn connect(folder: &Path) -> Result<DatabaseConnection, DbErr> {
    tokio::fs::create_dir_all(folder)
        .await
        .map_err(|_| DbErr::Custom("无法创建数据目录".into()))?;
    let file = folder.join("wakepage.sqlite3");
    let mut options = ConnectOptions::new("sqlite://wakepage.sqlite3");
    options
        .max_connections(1)
        .sqlx_logging(false)
        .map_sqlx_sqlite_opts(move |opts| {
            opts.filename(&file)
                .create_if_missing(true)
                .foreign_keys(true)
                .busy_timeout(Duration::from_secs(5))
        });
    let db = Database::connect(options).await?;
    migration::apply(&db).await?;
    Ok(db)
}
