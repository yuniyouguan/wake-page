//! 唤页桌面端的原生命令和本地集成入口。

use tauri::Manager;

mod commands;
mod mcp;
mod project;
mod skill;
#[cfg(windows)]
mod tray;

/// 使用项目配置启动 WakePage 的 Tauri 运行时。
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    // 单实例插件需要最先注册，后台驻留时再次启动只唤回原窗口。
    #[cfg(windows)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            tray::show_main(app);
        }))
        .on_window_event(tray::close_to_tray);

    builder
        .plugin(tauri_plugin_dialog::init())
        .manage(mcp::McpState::default())
        .setup(|app| {
            // 本机端口被占用时仍可使用桌面功能，点击安装 Skill 时会重新尝试。
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                if let Err(code) = handle.state::<mcp::McpState>().ensure_running().await {
                    eprintln!("唤页 MCP 启动失败：{code}");
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::project::inspect_project,
            commands::project::choose_index,
            commands::skill::skill_status,
            commands::skill::install_skill,
            #[cfg(windows)]
            tray::sync_tray,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run WakePage");
}
