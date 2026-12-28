//! 静态网站端口的绑定、就绪检查、取消和统计排空。

mod request;

use crate::{
    catalog::Site,
    changes::{Change, Signals},
    error::{CANCELLED, PORT_BUSY, Result, START_FAILED},
    statistics,
};
use axum::{Router, body::Body, extract::Request};
use hyper::{body::Incoming, server::conn::http1, service::service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use sea_orm::DatabaseConnection;
use std::{
    collections::HashMap,
    io,
    net::{IpAddr, Ipv4Addr},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    net::TcpListener,
    sync::{OwnedSemaphorePermit, Semaphore, mpsc, oneshot},
    task::{JoinHandle, JoinSet},
    time::timeout,
};
use tokio_util::sync::CancellationToken;
use tower::{Service, ServiceExt};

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
        let recorder = tokio::spawn(statistics::record(db, id, pending, changes.clone()));
        let app = request::router(site, visits, changes.clone());
        let header_timeout_seconds = site.service.header_timeout_seconds;
        let max_connections = site.service.max_connections;
        let max_connections_per_peer = site.service.max_connections_per_peer;
        let (exited, rx) = oneshot::channel();
        let shutdown = cancel.clone();
        let task = tokio::spawn(async move {
            serve_connections(
                listener,
                app,
                shutdown.clone(),
                header_timeout_seconds,
                max_connections,
                max_connections_per_peer,
            )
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

/// 使用 Hyper 的连接级配置服务静态站点，避免慢速局域网客户端长期占用连接。
async fn serve_connections(
    listener: TcpListener,
    app: Router,
    shutdown: CancellationToken,
    header_timeout_seconds: u32,
    max_connections: u32,
    max_connections_per_peer: u32,
) {
    let mut make_service = app.into_make_service();
    let limiter =
        ConnectionLimiter::new(max_connections as usize, max_connections_per_peer as usize);
    let header_timeout = Duration::from_secs(header_timeout_seconds.into());
    let mut connections = JoinSet::new();
    let listener = listener;
    loop {
        tokio::select! {
            _ = shutdown.cancelled() => break,
            accepted = listener.accept() => {
                let (stream, peer) = match accepted {
                    Ok(accepted) => accepted,
                    Err(error) => {
                        log::warn!("静态监听接受连接失败: {error}");
                        tokio::time::sleep(Duration::from_secs(1)).await;
                        continue;
                    }
                };
                while connections.try_join_next().is_some() {}
                let Some(permit) = limiter.try_acquire(peer.ip()) else {
                    drop(stream);
                    continue;
                };
                let service = match make_service.call(()).await {
                    Ok(service) => service,
                    Err(error) => match error {},
                };
                let connection_shutdown = shutdown.clone();
                connections.spawn(async move {
                    let _permit = permit;
                    let service = service_fn(move |request: Request<Incoming>| {
                        service.clone().oneshot(request.map(Body::new))
                    });
                    let mut builder = http1::Builder::new();
                    builder
                        .timer(TokioTimer::new())
                        .header_read_timeout(Some(header_timeout));
                    let connection = builder.serve_connection(TokioIo::new(stream), service);
                    tokio::pin!(connection);
                    tokio::select! {
                        _ = connection_shutdown.cancelled() => {}
                        result = &mut connection => {
                            if let Err(error) = result {
                                log::debug!("静态连接结束: {error}");
                            }
                        }
                    }
                });
            }
        }
    }

    drop(listener);
    connections.abort_all();
    while connections.join_next().await.is_some() {}
}

/// 同时限制总连接数和单个 IP 的连接数，避免局域网中一个客户端耗尽监听资源。
struct ConnectionLimiter {
    global: Arc<Semaphore>,
    max_connections_per_peer: usize,
    peers: Arc<Mutex<HashMap<IpAddr, usize>>>,
}

impl ConnectionLimiter {
    fn new(max_connections: usize, max_connections_per_peer: usize) -> Self {
        Self {
            global: Arc::new(Semaphore::new(max_connections)),
            max_connections_per_peer,
            peers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    fn try_acquire(&self, peer: IpAddr) -> Option<ConnectionPermit> {
        let global = self.global.clone().try_acquire_owned().ok()?;
        let mut peers = self.peers.lock().ok()?;
        let count = peers.entry(peer).or_default();
        if *count >= self.max_connections_per_peer {
            return None;
        }
        *count += 1;
        Some(ConnectionPermit {
            _global: global,
            peer,
            peers: self.peers.clone(),
        })
    }
}

struct ConnectionPermit {
    _global: OwnedSemaphorePermit,
    peer: IpAddr,
    peers: Arc<Mutex<HashMap<IpAddr, usize>>>,
}

impl Drop for ConnectionPermit {
    fn drop(&mut self) {
        let Ok(mut peers) = self.peers.lock() else {
            return;
        };
        let Some(count) = peers.get_mut(&self.peer) else {
            return;
        };
        *count -= 1;
        if *count == 0 {
            peers.remove(&self.peer);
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{IpAddr, Ipv4Addr};

    #[test]
    fn connection_limiter_enforces_global_and_peer_limits() {
        let limiter = ConnectionLimiter::new(2, 1);
        let first = limiter
            .try_acquire(IpAddr::V4(Ipv4Addr::LOCALHOST))
            .unwrap();
        assert!(
            limiter
                .try_acquire(IpAddr::V4(Ipv4Addr::LOCALHOST))
                .is_none()
        );
        let second = limiter
            .try_acquire(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20)))
            .unwrap();
        assert!(
            limiter
                .try_acquire(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 21)))
                .is_none()
        );
        drop(first);
        assert!(
            limiter
                .try_acquire(IpAddr::V4(Ipv4Addr::LOCALHOST))
                .is_some()
        );
        drop(second);
    }
}
