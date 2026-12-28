//! 按网站串行管理运行，浏览器、截图和日志都不改变服务的所有权。

use super::{Library, Operation};
use crate::{
    catalog::{self, Site},
    changes::Change,
    error::{CANCELLED, Issue, Result},
    history::{End, Event, Run},
    project,
    runtime::{Instance, Phase, Server, Slot, site_url},
};
use std::{path::PathBuf, sync::Arc};
use tokio::sync::oneshot;
use uuid::Uuid;

/// 准备阶段重新识别已登记的入口，避免目录移动或替换后扩大授权。
async fn check_source(site: &Site) -> Result<()> {
    let root = PathBuf::from(&site.folder);
    let path = if site.service.scope == project::Scope::File {
        root.join(&site.entry)
    } else {
        root.clone()
    };
    let found = project::inspect(path, Some(site.entry.clone())).await?;
    if found.root != root
        || found.entry != site.entry
        || found.scope != site.service.scope
        || found.driver != site.service.driver
    {
        return Err(Issue::new(
            "PROJECT_NOT_FOUND",
            "网站路径已经改变，请重新定位。",
        ));
    }
    Ok(())
}

impl Library {
    /// 历史事件写入与通知保持一致，归档失败不影响正在提供的服务。
    pub(crate) async fn log_event(&self, run: &Run, op: Option<&str>, event: Event) {
        self.changes
            .recorded(Change::History, run.event(&self.db, op, event).await);
    }

    /// 包括失败在内的每一次真实尝试都分配新的运行 ID。
    pub(super) async fn start(
        self: &Arc<Self>,
        slot: &Arc<Slot>,
        op: &mut Operation,
    ) -> Result<Instance> {
        let run_id = format!("run_{}", Uuid::new_v4().simple());
        let cancel = self.closing.child_token();
        slot.publish(
            Phase::Preparing {
                run_id: run_id.clone(),
                cancel: cancel.clone(),
            },
            &self.changes,
        );
        op.observe(slot.snapshot());
        self.progress(op);
        let site = catalog::get(&self.db, &op.site_id)
            .await
            .inspect_err(|&error| {
                slot.publish(
                    Phase::Failed {
                        run_id: run_id.clone(),
                        error,
                    },
                    &self.changes,
                );
            })?;
        let run = Run::new(run_id, &site, &op.operation_id);
        self.changes
            .recorded(Change::History, run.begin(&self.db).await);
        let result = async {
            tokio::select! {
                biased;
                _ = cancel.cancelled() => return Err(CANCELLED),
                result = check_source(&site) => result?,
            }
            slot.publish(
                Phase::Starting {
                    run_id: run.id.clone(),
                    cancel: cancel.clone(),
                },
                &self.changes,
            );
            op.observe(slot.snapshot());
            self.progress(op);
            let url = site_url(&site);
            let (mut server, exit) = Server::start(
                &site,
                url.clone(),
                self.db.clone(),
                self.changes.clone(),
                cancel,
            )
            .await?;
            if let Err(error) = slot.ready(url, &self.changes) {
                server.stop().await;
                return Err(error);
            }
            Ok((server, exit))
        }
        .await;
        let (server, exit) = match result {
            Ok(instance) => instance,
            Err(error) => {
                self.log_event(
                    &run,
                    Some(&op.operation_id),
                    Event::Ended(End::Failed(error)),
                )
                .await;
                let phase = if error == CANCELLED {
                    Phase::Stopped
                } else {
                    Phase::Failed {
                        run_id: run.id,
                        error,
                    }
                };
                slot.publish(phase, &self.changes);
                return Err(error);
            }
        };
        self.set_resume(&site.id, true).await;
        self.log_event(&run, Some(&op.operation_id), Event::Ready)
            .await;
        self.watch_exit(slot.clone(), run.id.clone(), exit);
        self.queue_missing_cover(&site.id).await;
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
        slot.publish(
            Phase::Stopping {
                run_id: run.id.clone(),
            },
            &self.changes,
        );
        if reason != End::Shutdown {
            self.set_resume(&run.site_id, false).await;
        }
        instance.server.stop().await;
        self.log_event(&run, op, Event::Ended(reason)).await;
        let next = match reason {
            End::Failed(error) => Phase::Failed {
                run_id: run.id,
                error,
            },
            End::Stopped | End::Shutdown => Phase::Stopped,
        };
        slot.publish(next, &self.changes);
    }
}
