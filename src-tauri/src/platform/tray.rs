//! Windows 系统托盘负责主窗口的显示与退出，网站操作复用前端的弹窗。

use tauri::{
    AppHandle, Emitter, Manager, Window, WindowEvent,
    menu::{Menu, MenuBuilder, MenuEvent, MenuItemBuilder},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
};

/// 主窗口和托盘各自使用固定标识，切换语言时只更新已有图标的菜单。
const MAIN: &str = "main";

/// 从托盘或桌面图标唤回原窗口，保留最大化状态和正在编辑的内容。
pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// 自绘关闭按钮和 Alt+F4 共用窗口关闭请求。无法创建托盘时仍能正常退出。
pub fn close_to_tray(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event
        && window.label() == MAIN
        && window.app_handle().tray_by_id(MAIN).is_some()
        && window.hide().is_ok()
    {
        api.prevent_close();
    }
}

/// 仅在左键松开时切换一次。已最小化的窗口仍然可见，需要主动还原。
fn on_tray_event(tray: &TrayIcon, event: TrayIconEvent) {
    let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    else {
        return;
    };
    let app = tray.app_handle();
    if let Some(window) = app.get_webview_window(MAIN)
        && window.is_visible().unwrap_or(false)
        && !window.is_minimized().unwrap_or(false)
    {
        let _ = window.hide();
    } else {
        show_main(app);
    }
}

/// 退出请求交给应用生命周期关停服务，其他操作复用主窗口的弹窗。
fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        "quit" => app.exit(0),
        action @ ("search" | "add") => {
            show_main(app);
            let _ = app.emit_to(MAIN, "tray-action", action);
        }
        _ => {}
    }
}

/// 静默启动不能依赖 WebView 加载成功。前端同步语言前也可以唤回窗口或退出应用。
pub fn init(app: &AppHandle) -> tauri::Result<()> {
    let menu = MenuBuilder::new(app).text("quit", "退出").build()?;
    set_menu(app, menu)
}

/// 前端提供当前语言的文案与弹窗可用状态，原生端固定菜单项和退出行为。
#[tauri::command]
pub fn sync_tray(
    app: AppHandle,
    search: &str,
    add: &str,
    quit: &str,
    can_open: bool,
) -> tauri::Result<()> {
    let mut menu = MenuBuilder::new(&app);
    for (id, label) in [("search", search), ("add", add)] {
        let item = MenuItemBuilder::with_id(id, label)
            .enabled(can_open)
            .build(&app)?;
        menu = menu.item(&item);
    }
    let menu = menu.separator().text("quit", quit).build()?;
    set_menu(&app, menu)
}

/// 初始化和后续菜单更新共用同一图标，只有首次创建时才注册回调。
fn set_menu(app: &AppHandle, menu: Menu<tauri::Wry>) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(MAIN) {
        return tray
            .set_menu(Some(menu))
            .inspect_err(|_| log::warn!("更新托盘菜单失败"));
    }

    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| tauri::Error::InvalidIcon(std::io::Error::other("缺少唤页应用图标")))?;
    TrayIconBuilder::with_id(MAIN)
        .icon(icon)
        .tooltip("WakePage")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(on_tray_event)
        .on_menu_event(on_menu_event)
        .build(app)?;
    Ok(())
}
