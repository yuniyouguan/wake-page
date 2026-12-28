//! 静态网站端口的绑定、就绪检查、取消和统计排空。

mod request;

use crate::{
    catalog::Site,
    changes::{Change, Signals},
    error::{CANCELLED, PORT_BUSY, Result, START_FAILED},
    statistics,
};
use sea_orm::DatabaseConnection;
use std::{io, net::Ipv4Addr, time::Duration};
use tokio::{
    net::TcpListener,
    sync::{mpsc, oneshot},
    task::JoinHandle,
    time::timeout,
};
use tokio_util::sync::CancellationToken;

/// 释放实例时停止监听并等待已接收的统计写入。
pub struct Server {
    /// 只有显式停止或取消才会被触发。
    cancel: CancellationToken,
    /// 监听任务的所有权用于确认端口已释放。
    task: JoinHandle<()>,
    /// 消费已接受的统计，关停时排空。
    recorder: JoinHandle<()>,
    /// 手动停止时通知界面，应用退出后仍保留独立诊断。
    changes: Signals,
}

impl Server {
    /// 测试时只中断监听任务，走真实的意外退出通知和统计收尾流程。
    #[cfg(test)]
    pub fn interrupt_listener(&self) {
        self.task.abort();
    }

    /// 返回意外退出通知，正常取消不会作为故障报告。
    pub async fn start(
        site: &Site,
        db: DatabaseConnection,
        changes: Signals,
        cancel: CancellationToken,
    ) -> Result<(Self, oneshot::Receiver<()>)> {
        let bind = if site.service.allow_lan {
            Ipv4Addr::UNSPECIFIED
        } else {
            Ipv4Addr::LOCALHOST
        };
        let listener = TcpListener::bind((bind, site.service.port))
            .await
            .map_err(|e| {
                if e.kind() == io::ErrorKind::AddrInUse {
                    PORT_BUSY
                } else {
                    START_FAILED
                }
            })?;
        let (visits, pending) = mpsc::channel(512);
        let id = site.id.clone();
        let legacy_day = statistics::legacy_day(&db, &id).await.unwrap_or_default();
        let recorder = tokio::spawn(statistics::record(db, id, pending, changes.clone()));
        let app = request::router(site, visits, legacy_day, changes.clone());
        let (exited, rx) = oneshot::channel();
        let shutdown = cancel.clone();
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app)
                .with_graceful_shutdown(shutdown.clone().cancelled_owned())
                .await;
            if !shutdown.is_cancelled() {
                let _ = exited.send(());
            }
        });
        let mut server = Self {
            cancel,
            task,
            recorder,
            changes,
        };
        let ready = tokio::select! {
            biased;
            _ = server.cancel.cancelled() => Err(CANCELLED),
            result = probe(site) => result,
        };
        if let Err(issue) = ready {
            server.stop().await;
            return Err(issue);
        }
        Ok((server, rx))
    }

    /// 先停止接收请求，再等待统计队列耗尽。数据库等锁不受浏览器连接时限影响。
    pub async fn stop(&mut self) {
        self.cancel.cancel();
        finish(&mut self.task, Duration::from_secs(2), "停止静态监听").await;
        let drain = crate::db::BUSY_TIMEOUT + Duration::from_secs(1);
        if !finish(&mut self.recorder, drain, "排空访问统计").await {
            self.changes.send(Change::StorageWarning);
        }
    }
}

/// HEAD 与实际请求经过同一访问边界，不计入访问次数。
async fn probe(site: &Site) -> Result<()> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(5))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| START_FAILED)?;
    let url = site.url().replacen("localhost", "127.0.0.1", 1);
    let response = client.head(url).send().await.map_err(|_| START_FAILED)?;
    if !response.status().is_success() {
        return Err(START_FAILED);
    }
    Ok(())
}

/// 超时后等待任务实际释放资源。只有统计任务未完成时才提示写入缺失。
async fn finish(task: &mut JoinHandle<()>, limit: Duration, phase: &str) -> bool {
    match timeout(limit, &mut *task).await {
        Ok(Ok(())) => return true,
        Ok(Err(_)) => log::warn!("{phase}任务异常结束"),
        Err(_) => {
            log::warn!("{phase}超时，终止未完成任务");
            task.abort();
            let _ = task.await;
        }
    }
    false
}

impl Drop for Server {
    /// 意外释放时也通知监听器停止接受新请求。
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}
