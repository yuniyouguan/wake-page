//! 原生应用组装与命令注册。业务状态的初始化和释放由应用生命周期统一管理。

mod app;
mod catalog;
mod changes;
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
#[cfg(windows)]
mod updates;

use desktop::Launch;
#[cfg(windows)]
use desktop::{AUTOSTART_ARG, UPDATED_ARG};

/// 先注册单实例插件，再组装桌面入口，后台驻留时只唤回已有窗口。
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut context = tauri::generate_context!();
    // Tauri 在 setup 之前创建窗口，提前设置可见性才能避免登录时闪出主界面。
    let launch = Launch::current();
    if launch == Launch::Login {
        context.config_mut().app.windows[0].visible = false;
    }
    let builder = tauri::Builder::default();
    #[cfg(windows)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if !args.iter().any(|arg| arg == AUTOSTART_ARG) {
                platform::tray::show_main(app);
            }
        }))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg(AUTOSTART_ARG)
                .build(),
        )
        .plugin(
            tauri_plugin_updater::Builder::new()
                .installer_args((launch != Launch::Update).then_some(UPDATED_ARG))
                .build(),
        )
        .manage(commands::updates::Pending::default())
        .on_window_event(platform::tray::close_to_tray);
    builder
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| desktop::setup(app, launch))
        .invoke_handler(tauri::generate_handler![
            commands::project::inspect_project,
            commands::project::choose_project,
            commands::skill::skill_status,
            commands::skill::install_skill,
            commands::sites::library_snapshot,
            commands::sites::import_site,
            commands::sites::update_site,
            commands::sites::set_site_access,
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
            #[cfg(windows)]
            commands::updates::check_update,
            #[cfg(windows)]
            commands::updates::install_update,
        ])
        .build(context)
        .expect("failed to build WakePage")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                desktop::shutdown(app)
            }
        });
}
