//! 应用启动顺序和退出清理。初始化失败时仍允许本机检查、Skill 和故障诊断。

use crate::{
    app::{Backend, Library},
    covers, diagnostics,
    error::DATABASE,
    mcp::McpState,
    platform,
    runtime::Change,
};
use tauri::{App, AppHandle, Emitter, Manager};
use tokio::sync::{broadcast::error::RecvError, mpsc};

/// 数据库和静态服务初始化之前先启动唤页自身的诊断日志。
pub fn setup(
    app: &mut App,
    autostart: bool,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();
    if diagnostics::init(&handle).is_err() {
        eprintln!("无法初始化诊断日志");
    }
    let (tx, rx) = mpsc::channel(32);
    let library = match app.path().app_local_data_dir() {
        Ok(root) => {
            tauri::async_runtime::block_on(Library::load(&root, platform::browser, Some(tx)))
        }
        Err(_) => Err(DATABASE),
    };
    if let Ok(library) = &library {
        let mut events = library.changes.subscribe();
        // 先取走上一轮的名单，再允许桌面与 MCP 提交新操作。实际启动在后台执行。
        tauri::async_runtime::block_on(library.begin_session(autostart));
        let desktop = handle.clone();
        let closing = library.closing.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                let result = tokio::select! {
                    _=closing.cancelled()=>break,
                    result=events.recv()=>result,
                };
                let event = match result {
                    Ok(event) => event,
                    Err(RecvError::Closed) => break,
                    Err(RecvError::Lagged(_)) => Change::Sites,
                };
                let _ = desktop.emit_to("main", "library-changed", event);
            }
        });
        let app = handle.clone();
        let worker = library.clone();
        tauri::async_runtime::spawn(async move {
            tokio::select! {
                _=worker.closing.cancelled()=>{},
                _=covers::process(app,&worker,rx)=>{},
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
        app.state::<McpState>().shutdown().await;
        if let Ok(library) = app.state::<Backend>().library() {
            library.shutdown().await;
        }
    });
    log::info!("已释放本地服务");
    log::logger().flush();
}
