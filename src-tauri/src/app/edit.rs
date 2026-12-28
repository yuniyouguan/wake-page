//! 网站、分类、收藏和历史的写入与通知。桌面和 MCP 不再各自安排刷新。

use super::{Library, Operation};
use crate::{
    catalog::{
        self, CategoryDraft, Import, ImportResult, ServiceOptions, ServiceOptionsPatch, Update,
        categories,
    },
    changes::Change,
    error::{RUNNING, Result},
    history::{self, End},
    runtime::{Phase, Status},
};

use tokio_util::task::task_tracker::TaskTrackerToken;

impl Library {
    /// 先登记再检查关停标志，避免两者之间有写入漏过退出等待。
    fn begin_edit(&self) -> Result<TaskTrackerToken> {
        let token = self.edits.token();
        self.accepting()?;
        Ok(token)
    }

    /// 先完成数据库提交，再通知桌面。重复导入不覆盖自定义字段。
    pub async fn import(&self, input: Import) -> Result<ImportResult> {
        let _edit = self.begin_edit()?;
        let saved = catalog::import(&self.db, input).await?;
        if saved.created {
            self.slots.register(saved.site.id.clone());
            self.changes.send(Change::Sites);
        }
        Ok(saved)
    }

    /// 运行中只修改展示信息。停机重新定位后原封面不再代表当前入口。
    pub async fn update(&self, draft: Update) -> Result<()> {
        let _edit = self.begin_edit()?;
        let id = draft.id.clone();
        let slot = self.slots.slot(&id)?;
        let _instance = slot.instance.lock().await;
        let moved = draft.path.is_some();
        let launch_changed = moved
            || draft.port.is_some()
            || draft.allow_lan.is_some()
            || draft.header_timeout_seconds.is_some()
            || draft.max_connections.is_some()
            || draft.max_connections_per_peer.is_some();
        if launch_changed && !matches!(slot.snapshot().status, Status::Stopped | Status::Failed) {
            return Err(RUNNING);
        }
        catalog::update(&self.db, draft).await?;
        if moved {
            self.covers.remove(&id).await;
        }
        // 只修改展示信息时，原来的故障及其运行 ID 仍有效。
        if launch_changed {
            slot.publish(Phase::Stopped, &self.changes);
        } else {
            self.changes.send(Change::Sites);
        }
        Ok(())
    }

    /// 访问范围变更复用写入、停止和恢复流程，桌面与 MCP 共用同一条链路。
    pub async fn set_service_options(
        self: &std::sync::Arc<Self>,
        id: &str,
        patch: ServiceOptionsPatch,
    ) -> Result<()> {
        let _edit = self.begin_edit()?;
        let slot = self.slots.slot(id)?;
        let mut current = slot.instance.lock().await;
        let site = catalog::get(&self.db, id).await?;
        let options = ServiceOptions {
            allow_lan: patch.allow_lan,
            header_timeout_seconds: patch
                .header_timeout_seconds
                .unwrap_or(site.service.header_timeout_seconds),
            max_connections: patch
                .max_connections
                .unwrap_or(site.service.max_connections),
            max_connections_per_peer: patch
                .max_connections_per_peer
                .unwrap_or(site.service.max_connections_per_peer),
        };
        if site.service.allow_lan == options.allow_lan
            && site.service.header_timeout_seconds == options.header_timeout_seconds
            && site.service.max_connections == options.max_connections
            && site.service.max_connections_per_peer == options.max_connections_per_peer
        {
            return Ok(());
        }
        if current.is_none() {
            catalog::update_service_options(&self.db, id, options).await?;
            slot.publish(Phase::Stopped, &self.changes);
            return Ok(());
        }

        catalog::update_service_options(&self.db, id, options).await?;
        let mut op = Operation::new(id);
        op.run_id = current.as_ref().map(|instance| instance.run.id.clone());
        self.stop(&slot, &mut current, End::Stopped, Some(&op.operation_id))
            .await;
        *current = Some(self.start(&slot, &mut op).await?);
        Ok(())
    }

    /// 停止受管服务后仅清理唤页登记及对应缓存，保留用户项目。
    pub async fn remove(&self, id: &str) -> Result<()> {
        let _edit = self.begin_edit()?;
        let slot = self.slots.slot(id)?;
        slot.cancel_pending();
        let mut instance = slot.instance.lock().await;
        self.stop(&slot, &mut instance, End::Stopped, None).await;
        catalog::remove(&self.db, id).await?;
        self.slots.forget(id);
        self.covers.remove(id).await;
        self.changes.send(Change::Sites);
        Ok(())
    }

    /// 分类及收藏都会影响网站快照，仅在事务提交后通知。
    async fn change_catalog(&self, write: impl Future<Output = Result<()>>) -> Result<()> {
        let _edit = self.begin_edit()?;
        write.await.inspect(|_| self.changes.send(Change::Sites))
    }

    /// 新建或编辑一个自定义分类。
    pub async fn save_category(&self, input: CategoryDraft) -> Result<()> {
        self.change_catalog(categories::save(&self.db, input)).await
    }

    /// 保存完整的分类顺序。
    pub async fn reorder_categories(&self, ids: Vec<String>) -> Result<()> {
        self.change_catalog(categories::reorder(&self.db, ids))
            .await
    }

    /// 被移除分类中的网站随事务一起变为未分类。
    pub async fn remove_category(&self, id: String) -> Result<()> {
        self.change_catalog(categories::remove(&self.db, id)).await
    }

    /// 收藏变更和拖动排序共用同一份顺序。
    pub async fn save_favorites(&self, ids: Vec<String>) -> Result<()> {
        self.change_catalog(catalog::favorites(&self.db, ids)).await
    }

    /// 用户主动清理时需要知道失败结果，不能当作后台日志降级处理。
    pub async fn clear_history(&self, id: &str) -> Result<()> {
        let _edit = self.begin_edit()?;
        history::clear_finished(&self.db, id).await?;
        self.changes.send(Change::History);
        Ok(())
    }
}
