//! 唤页自身的独立轮转日志。数据库不可用时仍能查看、导出和排查初始化故障。

use crate::error::{Issue, Result};
use std::{fs, io, path::PathBuf};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_log::{RotationStrategy, Target, TargetKind, TimezoneStrategy};

/// 日志读写出错时向用户提示，不影响已运行的站点。
const UNAVAILABLE: Issue = Issue::new(
    "LOG_UNAVAILABLE",
    "日志暂不可用，请检查磁盘空间和目录权限。",
);

/// 独立应用日志目录，不和数据库、站点输出或下载文件混合。
fn directory(app: &AppHandle) -> Result<PathBuf> {
    app.path()
        .app_local_data_dir()
        .map(|root| root.join("logs/app"))
        .map_err(|_| UNAVAILABLE)
}

/// 启用原生日志前不依赖网站库。只采集自己的事件，避免第三方库附带请求详情和用户输入。
pub fn init(app: &AppHandle) -> Result<()> {
    let path = directory(app)?;
    let (_, level, writer) = tauri_plugin_log::Builder::new()
        .clear_targets()
        .target(Target::new(TargetKind::Folder {
            path,
            file_name: Some("wakepage".into()),
        }))
        .filter(|meta| meta.target().starts_with("wake_page_lib"))
        .level(log::LevelFilter::Info)
        .timezone_strategy(TimezoneStrategy::UseLocal)
        .rotation_strategy(RotationStrategy::KeepSome(5))
        .max_file_size(1024 * 1024)
        .split(app)
        .map_err(|_| UNAVAILABLE)?;
    tauri_plugin_log::attach_logger(level, writer).map_err(|_| UNAVAILABLE)?;
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(location) = info.location() {
            let file = location
                .file()
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or("unknown");
            log::error!("未处理的异常 {file}:{}", location.line());
            log::logger().flush();
        }
        default(info);
    }));
    log::info!("启动 WakePage {}", env!("CARGO_PKG_VERSION"));
    Ok(())
}

/// 读取和清理只处理本应用写入的常规日志，跳过其他文件与软链接。
fn own_files(folder: PathBuf) -> io::Result<Vec<(std::time::SystemTime, PathBuf)>> {
    let mut files = vec![];
    for item in fs::read_dir(folder)? {
        let item = item?;
        let name = item.file_name();
        let name = name.to_string_lossy();
        if item.file_type()?.is_file()
            && (name == "wakepage.log" || name.starts_with("wakepage_") && name.ends_with(".log"))
        {
            files.push((item.metadata()?.modified()?, item.path()));
        }
    }
    Ok(files)
}

/// 合并当前文件和轮转文件的最近五百行。
fn tail(folder: PathBuf) -> io::Result<Vec<String>> {
    let mut files = own_files(folder)?;
    files.sort_unstable();
    let mut lines = Vec::new();
    for (_, file) in files.into_iter().rev().take(6) {
        let data = fs::read_to_string(file)?;
        lines.extend(data.lines().rev().take(500 - lines.len()).map(String::from));
        if lines.len() == 500 {
            break;
        }
    }
    lines.reverse();
    Ok(lines)
}

/// 顶部诊断入口与网站历史分开，MCP 不开放此命令。
#[tauri::command]
pub async fn application_logs(app: AppHandle) -> Result<Vec<String>> {
    let path = directory(&app)?;
    tokio::task::spawn_blocking(move || tail(path))
        .await
        .map_err(|_| UNAVAILABLE)?
        .map_err(|_| UNAVAILABLE)
}

/// 确认后清空现有诊断文件，当前写入器可以继续追加新记录。
#[tauri::command]
pub async fn clear_application_logs(app: AppHandle) -> Result<()> {
    let path = directory(&app)?;
    tokio::task::spawn_blocking(move || {
        log::logger().flush();
        for (_, file) in own_files(path).map_err(|_| UNAVAILABLE)? {
            if file.file_name().is_some_and(|name| name == "wakepage.log") {
                fs::OpenOptions::new()
                    .write(true)
                    .truncate(true)
                    .open(file)
                    .map_err(|_| UNAVAILABLE)?;
            } else {
                fs::remove_file(file).map_err(|_| UNAVAILABLE)?;
            }
        }
        Ok(())
    })
    .await
    .map_err(|_| UNAVAILABLE)?
}

/// 通过系统文件选择器由用户决定导出位置，调用方不能指定写入路径。
#[tauri::command]
pub async fn export_log(window: tauri::WebviewWindow, lines: Vec<String>) -> Result<bool> {
    tokio::task::spawn_blocking(move || {
        let Some(path) = window
            .dialog()
            .file()
            .set_parent(&window)
            .add_filter("Log", &["log"])
            .set_file_name("WakePage.log")
            .blocking_save_file()
        else {
            return Ok(false);
        };
        let path = path.into_path().map_err(|_| UNAVAILABLE)?;
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("log"))
        {
            return Err(UNAVAILABLE);
        }
        fs::write(path, lines.join("\n")).map_err(|_| UNAVAILABLE)?;
        Ok(true)
    })
    .await
    .map_err(|_| UNAVAILABLE)?
}
