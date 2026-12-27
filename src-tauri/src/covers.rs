//! 以网站 ID 缓存可重新生成的封面。任务独立于启动结果，失败保留旧图。

use crate::{
    app::{Capture, Library},
    history::Event,
    runtime::{Change, Status},
};
use std::{
    collections::HashMap,
    io::Write,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
use tokio::sync::mpsc;

/// 在一次阻塞任务中枚举已有缓存。Windows 目录项已包含时间，无需按网站逐个调度文件查询。
pub async fn versions(folder: PathBuf) -> HashMap<String, u64> {
    tokio::task::spawn_blocking(move || {
        let Ok(files) = std::fs::read_dir(folder) else {
            return HashMap::new();
        };
        files
            .filter_map(|item| {
                let entry = item.ok()?;
                let name = entry.file_name();
                let id = name.to_str()?.strip_suffix(".webp")?;
                let time = entry
                    .metadata()
                    .ok()?
                    .modified()
                    .ok()?
                    .duration_since(UNIX_EPOCH)
                    .ok()?;
                Some((id.to_owned(), time.as_millis() as u64))
            })
            .collect()
    })
    .await
    .unwrap_or_default()
}

/// 将固定视口采集的 PNG 等比缩小为 WebP。
#[cfg(windows)]
fn encode(png: Vec<u8>) -> Option<Vec<u8>> {
    let image = image::load_from_memory_with_format(&png, image::ImageFormat::Png).ok()?;
    let image = image.resize_to_fill(960, 600, image::imageops::FilterType::Triangle);
    let mut output = std::io::Cursor::new(Vec::new());
    image.write_to(&mut output, image::ImageFormat::WebP).ok()?;
    Some(output.into_inner())
}

/// 临时文件与缓存位于同一目录，写完后原子替换旧封面。
fn persist(folder: &Path, id: &str, data: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    file.write_all(data)?;
    file.persist(folder.join(format!("{id}.webp")))?;
    Ok(())
}

/// 单消费者限制同一时刻只渲染一个网页，已停止或替换的实例不会写回过期封面。
pub async fn process(
    handle: tauri::AppHandle,
    library: &Library,
    mut jobs: mpsc::Receiver<Capture>,
) {
    while let Some(job) = jobs.recv().await {
        let Ok(slot) = library.slots.slot(&job.site_id) else {
            continue;
        };
        let state = slot.snapshot();
        if state.status != Status::Running || state.run_id.as_ref() != Some(&job.run_id) {
            continue;
        }
        #[cfg(windows)]
        let data = match crate::platform::capture::screenshot(&handle, &job.url).await {
            Some(png) => tokio::task::spawn_blocking(move || encode(png))
                .await
                .ok()
                .flatten(),
            None => None,
        };
        #[cfg(not(windows))]
        let data: Option<Vec<u8>> = {
            let _ = (&handle, &job.url);
            None
        };
        let instance = slot.instance.lock().await;
        let Some(active) = instance
            .as_ref()
            .filter(|active| active.run.id == job.run_id)
        else {
            continue;
        };
        let saved = if let Some(data) = data {
            let folder = library.covers.clone();
            tokio::task::spawn_blocking(move || persist(&folder, &job.site_id, &data))
                .await
                .is_ok_and(|v| v.is_ok())
        } else {
            false
        };
        let run = &active.run;
        slot.finish_capture(saved);
        let event = if saved {
            Event::CoverReady
        } else {
            log::warn!("生成网站封面失败");
            Event::CoverFailed
        };
        library.log_event(run, None, event).await;
        library.changes.send(Change::Cover);
    }
}
