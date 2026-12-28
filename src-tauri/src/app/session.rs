//! Windows 登录或安装更新后恢复上次在运行的网站，不重放用户的打开操作。

use super::{Action, Library};
use crate::{changes::Change, db::entity::resume, error::Issue};
use sea_orm::{ActiveValue::Set, EntityTrait, TransactionTrait};
use std::sync::Arc;

impl Library {
    /// 在一个事务中取出并清空上一轮的名单。手动启动也会开启新一轮，不继承旧站点。
    pub async fn begin_session(self: &Arc<Self>, restore: bool) {
        let previous = match async {
            let txn = self.db.begin().await?;
            let previous = resume::Entity::find().all(&txn).await?;
            resume::Entity::delete_many().exec(&txn).await?;
            txn.commit().await?;
            Ok::<_, sea_orm::DbErr>(previous)
        }
        .await
        {
            Ok(previous) => previous,
            Err(error) => {
                Issue::database("读取登录恢复名单", error);
                self.changes.send(Change::StorageWarning);
                return;
            }
        };
        if !restore {
            return;
        }
        for site in previous {
            let app = self.clone();
            tokio::spawn(async move {
                if let Err(issue) = app.control(&site.site_id, Action::Start).await {
                    log::warn!("恢复网站失败 {}", issue.code);
                }
            });
        }
    }

    /// 随就绪、停止和意外中断更新名单，系统关机时无需等待退出回调落盘。
    pub(super) async fn set_resume(&self, id: &str, active: bool) {
        let saved = if active {
            resume::Entity::insert(resume::ActiveModel {
                site_id: Set(id.into()),
            })
            .exec_without_returning(&self.db)
            .await
            .map(|_| ())
        } else {
            resume::Entity::delete_by_id(id)
                .exec(&self.db)
                .await
                .map(|_| ())
        };
        if let Err(error) = saved {
            Issue::database("保存登录恢复名单", error);
            self.changes.send(Change::StorageWarning);
        }
    }
}
