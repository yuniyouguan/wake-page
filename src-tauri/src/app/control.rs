//! 单站点命令串行变更实例。在释放锁前固定运行标识，打开浏览器后只回写那次运行。

use super::{Action, Library, Operation};
use crate::{
    catalog,
    changes::Change,
    error::{CANCELLED, OPEN_FAILED, Result},
    history::{End, Event},
    runtime::{Instance, Slot, Status},
};
use std::sync::Arc;

impl Library {
    pub async fn control(self: &Arc<Self>, id: &str, action: Action) -> Result<()> {
        self.execute(action, &mut Operation::new(id)).await
    }

    pub(super) async fn execute(
        self: &Arc<Self>,
        action: Action,
        op: &mut Operation,
    ) -> Result<()> {
        let slot = self.slots.slot(&op.site_id)?;
        if action == Action::Stop {
            slot.cancel_pending();
        }

        let mut current = slot.instance.lock().await;
        let result = self.transition(&slot, &mut current, action, op).await;
        op.observe(slot.snapshot());
        result?;
        if action != Action::Open {
            return Ok(());
        }
        drop(current);
        self.progress(op);

        let open = self.browser;
        let url = op.url.clone().expect("就绪实例有访问地址");
        let opened = tokio::task::spawn_blocking(move || open(&url))
            .await
            .unwrap_or(Err(OPEN_FAILED));
        let current = slot.instance.lock().await;
        let Some(instance) = current
            .as_ref()
            .filter(|item| Some(&item.run.id) == op.run_id.as_ref())
        else {
            op.status = Status::Stopped;
            op.url = None;
            return Err(CANCELLED);
        };
        self.log_event(
            &instance.run,
            Some(&op.operation_id),
            Event::Browser(opened),
        )
        .await;
        opened?;
        self.changes.recorded(
            Change::Sites,
            catalog::mark_opened(&self.db, &op.site_id).await,
        );
        Ok(())
    }

    async fn transition(
        self: &Arc<Self>,
        slot: &Arc<Slot>,
        current: &mut Option<Instance>,
        action: Action,
        op: &mut Operation,
    ) -> Result<()> {
        self.accepting()?;
        if matches!(action, Action::Stop | Action::Restart) {
            op.run_id = current.as_ref().map(|instance| instance.run.id.clone());
            self.stop(slot, current, End::Stopped, Some(&op.operation_id))
                .await;
            if action == Action::Stop {
                return Ok(());
            }
        }
        // 已经就绪时复用该实例的实际地址，无需重新查询数据库。
        if current.is_none() {
            *current = Some(self.start(slot, op).await?);
        }
        Ok(())
    }
}
