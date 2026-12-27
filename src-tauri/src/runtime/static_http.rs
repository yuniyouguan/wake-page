//! 真实静态服务。先绑定回环端口，再由受管监听器提供选定的网页和静态资源。

use super::{Change, Signals};
use crate::{
    catalog::Site,
    error::{CANCELLED, PORT_BUSY, Result, START_FAILED},
    project, statistics,
};
use axum::{
    Router,
    body::Body,
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header, uri::Authority},
    response::{IntoResponse, Response},
    routing::get,
};
use percent_encoding::percent_decode_str;
use sea_orm::DatabaseConnection;
use std::{io, net::Ipv4Addr, path::PathBuf, sync::Arc, time::Duration};
use tokio::{
    net::TcpListener,
    sync::{mpsc, oneshot},
    task::JoinHandle,
    time::timeout,
};
use tokio_util::sync::CancellationToken;
use tower_http::services::ServeFile;

/// 每个服务的只读内容边界，不向页面提供文件系统或原生命令。
struct Root {
    /// 启动前已重新校验的站点配置。
    site: Site,
    /// 统计缓冲，流量突增时不阻塞网页响应。
    visits: mpsc::Sender<(String, String)>,
    /// 仅升级当天可能有旧统计，跨日后自动使用稳定分组。
    legacy_day: Option<String>,
    /// 统计溢出时通知客户端。
    changes: Signals,
}

/// 仅服务本机明确选定的资源，拒绝隐藏目录、其他主机名和单文件旁的文件。
async fn serve(State(root): State<Arc<Root>>, req: Request) -> Response {
    let site = &root.site;
    // HTTP 默认端口可省略，按解析后的主机和端口匹配，不为每个请求拼接两份地址。
    let local = req
        .headers()
        .get(header::HOST)
        .and_then(|value| Authority::try_from(value.as_bytes()).ok())
        .is_some_and(|host| {
            (host.host() == "127.0.0.1" || host.host().eq_ignore_ascii_case("localhost"))
                && host.port_u16().unwrap_or(80) == site.port
        });
    if !local {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Ok(decoded) = percent_decode_str(&req.uri().path()[1..]).decode_utf8() else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    if decoded.contains('\\') || decoded.starts_with('/') {
        return StatusCode::NOT_FOUND.into_response();
    }
    let relative = if decoded.is_empty() {
        site.entry.clone()
    } else if decoded.ends_with('/') {
        format!("{decoded}index.html")
    } else {
        decoded.into_owned()
    };
    if (site.scope != "directory" && relative != site.entry)
        || relative.eq_ignore_ascii_case("wakepage.json")
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    let path = PathBuf::from(&site.folder);
    let Ok(Some(file)) =
        tokio::task::spawn_blocking(move || project::resource(&path, &relative)).await
    else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let visit = file
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm"))
        .then(|| {
            statistics::visitor(
                req.method(),
                req.headers(),
                &site.id,
                root.legacy_day.as_deref(),
            )
        })
        .flatten();
    let Ok(response) = ServeFile::new(file).try_call(req).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut response = response.map(Body::new);
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    if (response.status() == StatusCode::OK || response.status() == StatusCode::NOT_MODIFIED)
        && let Some(visit) = visit
        && root.visits.try_send(visit).is_err()
    {
        log::warn!("访问统计未能入队，部分访问未记录");
        root.changes.send(Change::StorageWarning);
    }
    response
}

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
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, site.port))
            .await
            .map_err(|e| {
                if e.kind() == io::ErrorKind::AddrInUse {
                    PORT_BUSY
                } else {
                    START_FAILED
                }
            })?;
        let (visits, mut pending) = mpsc::channel(512);
        let id = site.id.clone();
        let legacy_day = statistics::legacy_day(&db, &id).await.unwrap_or_default();
        let updates = changes.clone();
        let recorder = tokio::spawn(async move {
            while let Some((day, key)) = pending.recv().await {
                if statistics::track(&db, &id, day, key).await.is_err() {
                    updates.send(Change::StorageWarning);
                } else if pending.is_empty() {
                    updates.send(Change::Traffic);
                }
            }
        });
        let app = Router::new()
            .fallback(get(serve))
            .with_state(Arc::new(Root {
                site: site.clone(),
                visits,
                legacy_day,
                changes: changes.clone(),
            }));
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
        let probe = async {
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
        };
        let ready = tokio::select! {
            biased;
            _=server.cancel.cancelled()=>Err(CANCELLED),
            result=probe=>result,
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
