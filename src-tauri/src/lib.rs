//! 原生应用组装与命令注册。业务状态的初始化和释放由应用生命周期统一管理。

mod app;
mod catalog;
mod commands;
mod covers;
mod db;
mod desktop;
mod diagnostics;
mod error;
mod history;
mod mcp;
mod platform;
mod project;
mod runtime;
mod skill;
mod statistics;

/// 先注册单实例插件，再组装桌面入口，后台驻留时只唤回已有窗口。
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(windows)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            platform::tray::show_main(app)
        }))
        .on_window_event(platform::tray::close_to_tray);
    builder
        .plugin(tauri_plugin_dialog::init())
        .setup(desktop::setup)
        .invoke_handler(tauri::generate_handler![
            commands::project::inspect_project,
            commands::project::choose_project,
            commands::skill::skill_status,
            commands::skill::install_skill,
            commands::sites::library_snapshot,
            commands::sites::import_site,
            commands::sites::update_site,
            commands::sites::remove_site,
            commands::sites::save_favorites,
            commands::sites::control_site,
            commands::sites::site_logs,
            commands::sites::clear_site_history,
            commands::sites::daily_traffic,
            commands::sites::read_cover,
            commands::sites::refresh_cover,
            commands::sites::open_site_folder,
            commands::categories::save_category,
            commands::categories::remove_category,
            commands::categories::reorder_categories,
            diagnostics::application_logs,
            diagnostics::clear_application_logs,
            diagnostics::export_log,
            #[cfg(windows)]
            platform::tray::sync_tray,
        ])
        .build(tauri::generate_context!())
        .expect("failed to build WakePage")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                desktop::shutdown(app)
            }
        });
}
