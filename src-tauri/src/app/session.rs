//! Windows 登录时恢复上次在运行的网站，不启动浏览器或重放用户的打开操作。

use super::{Action, Library, Operation};
use crate::{db::entity::resume, error::Issue, runtime::Change};
use sea_orm::{ActiveValue::Set, EntityTrait};
use std::sync::Arc;

impl Library {
    /// 用一条 DELETE RETURNING 取出上一轮的名单。手动启动也会开启新一轮，不继承旧站点。
    pub async fn begin_session(self: &Arc<Self>, autostart: bool) {
        let Ok(previous) = resume::Entity::delete_many()
            .exec_with_returning(&self.db)
            .await
            .map_err(|error| Issue::database("读取登录恢复名单", error))
        else {
            self.changes.send(Change::StorageWarning);
            return;
        };
        if !autostart {
            return;
        }
        for site in previous {
            let app = self.clone();
            tokio::spawn(async move {
                if let Err(issue) = app
                    .execute(&site.site_id, Action::Start, &Operation::new_id())
                    .await
                {
                    log::warn!("登录时恢复网站失败 {}", issue.code);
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
