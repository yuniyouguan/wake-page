//! 本机 Streamable HTTP 服务随唤页启动和退出，不依赖前端页面。

#[cfg(test)]
mod check;
mod requests;
mod tools;

use crate::app::Backend;

use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use std::io;
use tokio::{net::TcpListener, sync::Mutex, task::JoinHandle};
use tokio_util::sync::{CancellationToken, DropGuard};

/// Agent 在不同启动间复用同一地址，冲突时不能静默改端口。
const ADDRESS: &str = "127.0.0.1:17846";
/// 唯一开放的 HTTP 路径。
const ROUTE: &str = "/mcp";

/// 校验随包 Skill 的配置与监听地址一致。
#[cfg(test)]
pub fn endpoint() -> String {
    format!("http://{ADDRESS}{ROUTE}")
}

/// 应用启动与安装 Skill 时复用同一监听器，避免并发绑定同一端口。
pub struct McpState {
    /// 控制重试与关停的唯一监听器。
    server: Mutex<Listener>,
    /// 桌面端复用的网站库。
    backend: Backend,
}

#[derive(Default)]
enum Listener {
    #[default]
    Idle,
    Running(Server),
    Closed,
}

/// 运行期只持有本应用创建的服务。
struct Server {
    /// 服务随桌面状态释放时，同时通知 HTTP 监听器和 SDK 结束连接。
    _shutdown: DropGuard,
    /// 用任务的实际状态判断是否需要重新监听。
    task: JoinHandle<io::Result<()>>,
}

impl Server {
    /// 限定回环地址与 Host，拒绝携带浏览器 Origin 的请求。
    fn start(listener: TcpListener, backend: Backend) -> io::Result<Self> {
        let shutdown = CancellationToken::new();
        let config = StreamableHttpServerConfig::default()
            .with_allowed_hosts([listener.local_addr()?.to_string()])
            .enforce_origin_validation()
            .with_legacy_session_mode(false)
            .with_json_response(true)
            .with_cancellation_token(shutdown.clone());
        let service: StreamableHttpService<_, LocalSessionManager> = StreamableHttpService::new(
            move || Ok(tools::WakePage(backend.clone())),
            Default::default(),
            config,
        );
        let router = axum::Router::new().route_service(ROUTE, service);
        let stop = shutdown.clone().cancelled_owned();
        let task = tokio::spawn(async move {
            axum::serve(listener, router)
                .with_graceful_shutdown(stop)
                .await
                .inspect_err(|error| log::warn!("本机 MCP 监听异常结束 {:?}", error.kind()))
        });
        Ok(Self {
            _shutdown: shutdown.drop_guard(),
            task,
        })
    }
}

impl McpState {
    /// 监听器重启不会重新加载网站库。
    pub fn new(backend: Backend) -> Self {
        Self {
            server: Mutex::default(),
            backend,
        }
    }

    /// 退出前释放 HTTP 监听器，避免活动客户端无限拖延关停。
    pub async fn shutdown(&self) {
        let current = std::mem::replace(&mut *self.server.lock().await, Listener::Closed);
        if let Listener::Running(mut server) = current {
            drop(server._shutdown);
            if tokio::time::timeout(std::time::Duration::from_secs(2), &mut server.task)
                .await
                .is_err()
            {
                log::warn!("本机 MCP 关停超时，终止监听任务");
                server.task.abort();
                let _ = server.task.await;
            }
        }
    }

    /// 已运行时直接复用。只尝试固定回环地址，不接管占用端口的其他进程。
    pub async fn ensure_running(&self) -> Result<(), &'static str> {
        let mut slot = self.server.lock().await;
        match &*slot {
            Listener::Closed => return Err("CANCELLED"),
            Listener::Running(server) if !server.task.is_finished() => return Ok(()),
            _ => {}
        }
        let listener = TcpListener::bind(ADDRESS)
            .await
            .map_err(|error| match error.kind() {
                io::ErrorKind::AddrInUse => "PORT_IN_USE",
                _ => "LISTEN_FAILED",
            })?;
        *slot = Listener::Running(
            Server::start(listener, self.backend.clone()).map_err(|_| "LISTEN_FAILED")?,
        );
        Ok(())
    }
}
