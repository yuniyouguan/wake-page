//! 应用启动顺序和退出清理。初始化失败时仍允许本机检查、Skill 和故障诊断。

use crate::{
    app::{Backend, Library},
    changes::Change,
    diagnostics,
    error::DATABASE,
    mcp::McpState,
    platform,
};
use tauri::{App, AppHandle, Emitter, Manager};
use tokio::sync::{
    broadcast::{Receiver, error::RecvError},
    mpsc,
};

/// 只有 Windows 登录启动项携带此参数。手动打开应用仍显示主窗口。
pub(super) const AUTOSTART_ARG: &str = "--autostart";
/// NSIS 安装完成后传回，恢复上次运行的网站，同时显示主窗口。
pub(super) const UPDATED_ARG: &str = "--after-update";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Launch {
    Manual,
    Login,
    Update,
}

impl Launch {
    pub(super) fn current() -> Self {
        // NSIS 会保留启动参数。登录启动后安装更新时，按更新处理并显示窗口。
        if cfg!(windows) && std::env::args_os().any(|arg| arg == UPDATED_ARG) {
            Self::Update
        } else if cfg!(windows) && std::env::args_os().any(|arg| arg == AUTOSTART_ARG) {
            Self::Login
        } else {
            Self::Manual
        }
    }
}

/// 桌面桥接只传变更种类，实际读取由前端合并。
async fn forward_changes(mut events: Receiver<Change>, mut emit: impl FnMut(Change)) {
    loop {
        match events.recv().await {
            Ok(event) => emit(event),
            Err(RecvError::Closed) => break,
            Err(RecvError::Lagged(skipped)) => {
                log::warn!("桌面落后 {skipped} 条通知，重新同步网站、统计和运行日志");
                for kind in [Change::Sites, Change::Traffic, Change::History] {
                    emit(kind);
                }
            }
        }
    }
}

/// 数据库和静态服务初始化之前先启动唤页自身的诊断日志。
pub fn setup(app: &mut App, launch: Launch) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();
    if diagnostics::init(&handle).is_err() {
        eprintln!("无法初始化诊断日志");
    }
    #[cfg(windows)]
    if platform::tray::init(&handle).is_err() {
        log::warn!("无法创建原生托盘，保留主窗口退出入口");
        if launch == Launch::Login {
            platform::tray::show_main(&handle);
        }
    }
    let (tx, rx) = mpsc::channel(32);
    let library = match app.path().app_local_data_dir() {
        Ok(root) => {
            tauri::async_runtime::block_on(Library::load(&root, platform::browser, Some(tx)))
        }
        Err(_) => Err(DATABASE),
    };
    if let Ok(library) = &library {
        let events = library.changes.subscribe();
        // 先取走上一轮的名单，再允许桌面与 MCP 提交新操作。实际启动在后台执行。
        tauri::async_runtime::block_on(library.begin_session(launch != Launch::Manual));
        let desktop = handle.clone();
        let closing = library.closing.clone();
        tauri::async_runtime::spawn(async move {
            let forward = forward_changes(events, |event| {
                let _ = desktop.emit_to("main", "library-changed", event);
            });
            tokio::select! {
                _ = closing.cancelled() => {},
                _ = forward => {},
            }
        });
        let app = handle.clone();
        let worker = library.clone();
        tauri::async_runtime::spawn(async move {
            tokio::select! {
                _ = worker.closing.cancelled() => {},
                _ = worker.process_covers(rx, |url| platform::render_cover(&app, url)) => {},
            }
        });
    } else {
        log::error!("网站库初始化失败，已保留原数据");
    }
    let backend = Backend(library);
    app.manage(backend.clone());
    app.manage(McpState::new(backend));
    tauri::async_runtime::spawn(async move {
        if let Err(code) = handle.state::<McpState>().ensure_running().await {
            log::warn!("本机 MCP 启动失败 {code}");
        }
    });
    Ok(())
}

/// 真正退出时关停 MCP、后台任务及受管实例，收进托盘不会触发此路径。
pub fn shutdown(app: &AppHandle) {
    tauri::async_runtime::block_on(async {
        let mcp = app.state::<McpState>();
        if let Ok(library) = app.state::<Backend>().library() {
            tokio::join!(library.shutdown(), mcp.shutdown());
        } else {
            mcp.shutdown().await;
        }
    });
    log::info!("已释放本地服务");
    log::logger().flush();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::changes::Signals;

    /// 订阅端落后时，后续只收到网站变更也要补齐被挤掉的统计和历史。
    #[tokio::test]
    async fn lagged_desktop_recovers_every_snapshot() {
        let signals = Signals::default();
        let events = signals.subscribe();
        signals.send(Change::Traffic);
        signals.send(Change::History);
        for _ in 0..64 {
            signals.send(Change::Sites);
        }
        drop(signals);
        let mut forwarded = Vec::new();
        forward_changes(events, |kind| forwarded.push(kind)).await;
        assert!(forwarded.iter().any(|kind| matches!(kind, Change::Sites)));
        assert!(forwarded.iter().any(|kind| matches!(kind, Change::Traffic)));
        assert!(forwarded.iter().any(|kind| matches!(kind, Change::History)));
    }
}
