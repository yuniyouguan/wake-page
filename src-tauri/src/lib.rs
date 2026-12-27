//! 唤页桌面端的原生命令和本地集成入口。

use tauri::Manager;

mod mcp;
mod project;
mod skill;

/// 使用项目配置启动 WakePage 的 Tauri 运行时。
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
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
            project::inspect_project,
            project::choose_index,
            skill::skill_status,
            skill::install_skill,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run WakePage");
}
