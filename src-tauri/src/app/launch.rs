//! 按网站串行管理运行，浏览器、截图和日志都不改变服务的所有权。

use super::{Action, Library};
use crate::{
    catalog::{self, Site},
    error::{CANCELLED, Issue, Result},
    history::Run,
    project,
    runtime::{Instance, Live, Server, Slot, Status},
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
    if found.root != root || found.entry != site.entry || found.scope.as_str() != site.scope {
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
        let slot = self.slots.slot(id);
        if action == Action::Stop {
            slot.cancel_pending();
        }
        let mut current = slot.instance.lock().await;
        if self.closing.is_cancelled() {
            return Err(CANCELLED);
        }
        let site = catalog::get(&self.db, id).await?;
        if matches!(action, Action::Stop | Action::Restart) {
            self.stop(&slot, &mut current, "STOPPED", Some(op)).await;
            if action == Action::Stop {
                return Ok(());
            }
        }
        if current.is_none() {
            *current = Some(self.start(&slot, &site, op).await?);
        }
        if action == Action::Open {
            let instance = current.as_ref().expect("打开前服务已就绪");
            let open = self.browser;
            let url = site.url();
            let opened = tokio::task::spawn_blocking(move || open(&url))
                .await
                .unwrap_or(Err(crate::error::OPEN_FAILED));
            let code = opened
                .as_ref()
                .map_or_else(|issue| issue.code, |_| "OPENED");
            self.changes
                .recorded(instance.run.event(&self.db, Some(op), code, false).await);
            opened?;
            self.changes
                .recorded(catalog::mark_opened(&self.db, id).await);
            self.changes.send(crate::runtime::Change::Sites);
        }
        Ok(())
    }

    /// 包括失败在内的每一次真实尝试都分配新的运行 ID。
    async fn start(self: &Arc<Self>, slot: &Arc<Slot>, site: &Site, op: &str) -> Result<Instance> {
        let run = Run::new(&site.id, op);
        let cancel = self.closing.child_token();
        slot.set_pending(Some(cancel.clone()));
        let mut live = Live {
            status: Status::Preparing,
            run_id: Some(run.id.clone()),
            ..Default::default()
        };
        slot.publish(live.clone(), &self.changes);
        self.changes.recorded(run.begin(&self.db, site.port).await);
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
                self.changes
                    .recorded(run.event(&self.db, Some(op), err.code, true).await);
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
        self.changes
            .recorded(run.event(&self.db, Some(op), "READY", false).await);
        slot.publish(live.clone(), &self.changes);
        self.watch_exit(slot.clone(), run.clone(), exit);
        if self.captures.is_some() && !self.covers.join(format!("{}.webp", site.id)).is_file() {
            let _ = self.queue_cover(&site.id, &live);
        }
        Ok(Instance { server, run })
    }

    /// 迟到的退出通知不能把已经重启的新实例改成失败。
    fn watch_exit(self: &Arc<Self>, slot: Arc<Slot>, run: Run, exit: oneshot::Receiver<()>) {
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
                    .is_none_or(|instance| instance.run.id != run.id)
            {
                return;
            }
            current.take();
            app.set_resume(&run.site_id, false).await;
            let issue = Issue::new("SERVICE_EXITED", "网站意外停止，请检查运行日志后重新启动。");
            app.changes
                .recorded(run.event(&app.db, None, issue.code, true).await);
            slot.publish(
                Live {
                    status: Status::Failed,
                    run_id: Some(run.id),
                    error: Some(issue),
                    ..Default::default()
                },
                &app.changes,
            );
        });
    }

    /// 等待已持有的服务释放端口，未运行时停止为幂等操作。
    pub(super) async fn stop(
        &self,
        slot: &Slot,
        current: &mut Option<Instance>,
        reason: &str,
        op: Option<&str>,
    ) {
        if let Some(mut instance) = current.take() {
            // 退出唤页保留就绪名单，用户停止或重启时先取消旧实例的恢复资格。
            if reason != "SHUTDOWN" {
                self.set_resume(&instance.run.site_id, false).await;
            }
            slot.publish(
                Live {
                    status: Status::Stopping,
                    run_id: Some(instance.run.id.clone()),
                    ..Live::default()
                },
                &self.changes,
            );
            instance.server.stop().await;
            self.changes
                .recorded(instance.run.event(&self.db, op, reason, true).await);
        }
        slot.publish(Live::default(), &self.changes);
    }
}
