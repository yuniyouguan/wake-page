//! 按网站串行管理运行，浏览器、截图和日志都不改变服务的所有权。

use super::{Action, Library};
use crate::{
    catalog::{self, Site},
    error::{CANCELLED, Issue, Result},
    history::{End, Event, Run},
    project,
    runtime::{Change, Instance, Live, Server, Slot, Status},
};
use chrono::Utc;
use std::{path::PathBuf, sync::Arc};
use tokio::sync::oneshot;

/// 准备阶段重新识别已登记的入口，避免目录移动或替换后扩大授权。
async fn check_source(site: &Site) -> Result<()> {
    let root = PathBuf::from(&site.folder);
    let path = if site.scope == "file" {
        root.join(&site.entry)
    } else {
        root.clone()
    };
    let found = project::inspect(path, Some(site.entry.clone())).await?;
    if found.root != root
        || found.entry != site.entry
        || found.scope.as_str() != site.scope
        || found.driver != site.driver
    {
        return Err(Issue::new(
            "PROJECT_NOT_FOUND",
            "网站路径已经改变，请重新定位。",
        ));
    }
    Ok(())
}

impl Library {
    /// 每个站点只有一个运行实例，无论调用来自桌面还是 MCP。
    pub async fn execute(self: &Arc<Self>, id: &str, action: Action, op: &str) -> Result<()> {
        let slot = self.slots.slot(id)?;
        if action == Action::Stop {
            slot.cancel_pending();
        }
        let mut current = slot.instance.lock().await;
        if self.closing.is_cancelled() {
            return Err(CANCELLED);
        }
        if matches!(action, Action::Stop | Action::Restart) {
            self.stop(&slot, &mut current, End::Stopped, Some(op)).await;
            if action == Action::Stop {
                return Ok(());
            }
        }
        let site = catalog::get(&self.db, id).await?;
        if current.is_none() {
            *current = Some(self.start(&slot, &site, op).await?);
        }
        if action == Action::Open {
            let run_id = current.as_ref().expect("打开前服务已就绪").run.id.clone();
            // 系统浏览器的响应不受唤页控制，不能让它挡住同一网站的停止和重启。
            drop(current);
            let open = self.browser;
            let url = site.url();
            let opened = tokio::task::spawn_blocking(move || open(&url))
                .await
                .unwrap_or(Err(crate::error::OPEN_FAILED));
            let current = slot.instance.lock().await;
            let Some(instance) = current.as_ref().filter(|item| item.run.id == run_id) else {
                return Err(CANCELLED);
            };
            self.log_event(&instance.run, Some(op), Event::Browser(opened))
                .await;
            opened?;
            self.changes
                .recorded(Change::Sites, catalog::mark_opened(&self.db, id).await);
        }
        Ok(())
    }

    /// 历史事件写入与通知保持一致，归档失败不影响正在提供的服务。
    pub(crate) async fn log_event(&self, run: &Run, op: Option<&str>, event: Event) {
        self.changes
            .recorded(Change::History, run.event(&self.db, op, event).await);
    }

    /// 包括失败在内的每一次真实尝试都分配新的运行 ID。
    async fn start(self: &Arc<Self>, slot: &Arc<Slot>, site: &Site, op: &str) -> Result<Instance> {
        let run = Run::new(site, op);
        let cancel = self.closing.child_token();
        slot.set_pending(Some(cancel.clone()));
        let mut live = Live {
            status: Status::Preparing,
            run_id: Some(run.id.clone()),
            ..Default::default()
        };
        slot.publish(live.clone(), &self.changes);
        self.changes
            .recorded(Change::History, run.begin(&self.db).await);
        let result = async {
            check_source(site).await?;
            if cancel.is_cancelled() {
                return Err(CANCELLED);
            }
            live.status = Status::Starting;
            slot.publish(live.clone(), &self.changes);
            Server::start(site, self.db.clone(), self.changes.clone(), cancel).await
        }
        .await;
        slot.set_pending(None);
        let (server, exit) = match result {
            Ok(instance) => instance,
            Err(err) => {
                self.log_event(&run, Some(op), Event::Ended(End::Failed(err)))
                    .await;
                live.status = if err == CANCELLED {
                    Status::Stopped
                } else {
                    Status::Failed
                };
                live.error = Some(err);
                slot.publish(live, &self.changes);
                return Err(err);
            }
        };
        live.status = Status::Running;
        live.started_at = Some(Utc::now().timestamp_millis());
        live.url = Some(site.url());
        self.set_resume(&site.id, true).await;
        self.log_event(&run, Some(op), Event::Ready).await;
        slot.publish(live, &self.changes);
        self.watch_exit(slot.clone(), run.id.clone(), exit);
        if self.captures.is_some()
            && !tokio::fs::try_exists(self.covers.join(format!("{}.webp", site.id)))
                .await
                .unwrap_or(false)
        {
            let _ = self.queue_cover(&site.id);
        }
        Ok(Instance { server, run })
    }

    /// 迟到的退出通知不能把已经重启的新实例改成失败。
    fn watch_exit(self: &Arc<Self>, slot: Arc<Slot>, run_id: String, exit: oneshot::Receiver<()>) {
        let library = Arc::downgrade(self);
        tokio::spawn(async move {
            let _ = exit.await;
            let Some(app) = library.upgrade() else {
                return;
            };
            let mut current = slot.instance.lock().await;
            if app.closing.is_cancelled()
                || current
                    .as_ref()
                    .is_none_or(|active| active.run.id != run_id)
            {
                return;
            }
            let issue = Issue::new("SERVICE_EXITED", "网站意外停止，请检查运行日志后重新启动。");
            app.stop(&slot, &mut current, End::Failed(issue), None)
                .await;
        });
    }

    /// 等待已持有的服务释放端口，未运行时停止为幂等操作。
    pub(super) async fn stop(
        &self,
        slot: &Slot,
        current: &mut Option<Instance>,
        reason: End,
        op: Option<&str>,
    ) {
        let Some(mut instance) = current.take() else {
            return;
        };
        let run = instance.run;
        if reason != End::Shutdown {
            self.set_resume(&run.site_id, false).await;
        }
        let next = match reason {
            End::Failed(issue) => Live {
                status: Status::Failed,
                run_id: Some(run.id.clone()),
                error: Some(issue),
                ..Live::default()
            },
            End::Stopped | End::Shutdown => {
                slot.publish(
                    Live {
                        status: Status::Stopping,
                        run_id: Some(run.id.clone()),
                        ..Live::default()
                    },
                    &self.changes,
                );
                Live::default()
            }
        };
        instance.server.stop().await;
        self.log_event(&run, op, Event::Ended(reason)).await;
        slot.publish(next, &self.changes);
    }
}
