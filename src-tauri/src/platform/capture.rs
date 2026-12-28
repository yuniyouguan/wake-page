//! Windows 封面采集。COM 对象只在 WebView UI 线程内使用，跨线程仅传递 PNG 字节。

use crate::statistics::COVER_AGENT;
use std::time::Duration;
use tauri::{
    AppHandle, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    webview::{NewWindowResponse, PageLoadEvent},
};
use tokio::{
    sync::{Notify, oneshot},
    time::{sleep, timeout},
};
use webview2_com::{
    CapturePreviewCompletedHandler,
    Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
};
use windows::Win32::{
    System::Com::{IStream, STREAM_SEEK_END, STREAM_SEEK_SET},
    UI::Shell::SHCreateMemStream,
};

/// 截图完成后从头取回 COM 内存流。截图尺寸固定，异常大的数据不分配。
fn bytes(stream: &IStream) -> Option<Vec<u8>> {
    let mut length = 0;
    // SAFETY: 回调与创建内存流的 WebView 同线程，所有输出指针均指向本次调用的有效存储。
    unsafe {
        stream.Seek(0, STREAM_SEEK_END, Some(&mut length)).ok()?;
        stream.Seek(0, STREAM_SEEK_SET, None).ok()?;
        if length == 0 || length > 64 * 1024 * 1024 {
            return None;
        }
        let mut buffer = vec![0; length as usize];
        let mut read = 0;
        stream
            .Read(buffer.as_mut_ptr().cast(), length as u32, Some(&mut read))
            .ok()
            .ok()?;
        (read == length as u32).then_some(buffer)
    }
}

/// 使用 WebView2 自带的 CapturePreview，等待期间不占用 UI 线程。
async fn capture(window: &WebviewWindow) -> Option<Vec<u8>> {
    let (sender, receiver) = oneshot::channel();
    window
        .with_webview(move |webview| {
            // SAFETY: with_webview 保证此闭包在窗口线程运行，回调持有流的 COM 引用直到采集结束。
            unsafe {
                let Ok(core) = webview.controller().CoreWebView2() else {
                    return;
                };
                let Some(stream) = SHCreateMemStream(None) else {
                    return;
                };
                let output = stream.clone();
                let callback = CapturePreviewCompletedHandler::create(Box::new(move |result| {
                    let png = result.ok().and_then(|_| bytes(&output));
                    let _ = sender.send(png);
                    Ok(())
                }));
                let _ = core.CapturePreview(
                    COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
                    &stream,
                    &callback,
                );
            }
        })
        .ok()?;
    receiver.await.ok().flatten()
}

/// 渲染器只可导航到本次就绪入口，使用独立隐私会话，不接收主窗口的权限。
async fn screenshot(app: &AppHandle, url: &str) -> Option<Vec<u8>> {
    let target = url::Url::parse(url).ok()?;
    let loaded = std::sync::Arc::new(Notify::new());
    let ready = loaded.clone();
    let origin = target.origin();
    let window = WebviewWindowBuilder::new(
        app,
        format!("cover-{}", uuid::Uuid::new_v4().simple()),
        WebviewUrl::External(target),
    )
    .visible(false)
    .focused(false)
    .skip_taskbar(true)
    .decorations(false)
    .inner_size(1440., 900.)
    .incognito(true)
    .user_agent(COVER_AGENT)
    .disable_drag_drop_handler()
    .on_navigation(move |url| url.origin() == origin)
    .on_new_window(|_, _| NewWindowResponse::Deny)
    .on_download(|_, _| false)
    .on_page_load(move |_, payload| {
        if matches!(payload.event(), PageLoadEvent::Finished) {
            ready.notify_one();
        }
    })
    .build()
    .map_err(|_| log::warn!("无法创建封面窗口"))
    .ok()?;
    let result = timeout(Duration::from_secs(12), async {
        loaded.notified().await;
        // 等待字体和首帧动画稳定，避免对正在导航的旧文档截图。
        sleep(Duration::from_millis(550)).await;
        capture(&window).await
    })
    .await
    .ok()
    .flatten();
    let _ = window.destroy();
    result
}

/// 将固定视口采集的 PNG 等比缩小为 WebP。
fn encode(png: Vec<u8>) -> Option<Vec<u8>> {
    let image = image::load_from_memory_with_format(&png, image::ImageFormat::Png).ok()?;
    let image = image.resize_to_fill(960, 600, image::imageops::FilterType::Triangle);
    let mut output = std::io::Cursor::new(Vec::new());
    image.write_to(&mut output, image::ImageFormat::WebP).ok()?;
    Some(output.into_inner())
}

/// 渲染和编码不占用站点控制锁。业务层只接收最终图片。
pub async fn render_cover(app: &AppHandle, url: String) -> Option<Vec<u8>> {
    let png = screenshot(app, &url).await?;
    tokio::task::spawn_blocking(move || encode(png))
        .await
        .ok()
        .flatten()
}
