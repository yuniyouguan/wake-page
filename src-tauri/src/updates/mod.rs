//! Tauri 更新器负责解析、版本比较和验签，唤页负责并发选源和同包重试。

use crate::desktop;
use serde::Serialize;
use std::time::Duration;
use tauri::AppHandle;
use tauri_plugin_updater::{Error, Update, Updater, UpdaterExt};
use url::Url;

#[cfg(test)]
mod tests;

pub struct Release {
    pub update: Update,
    backup: Updater,
}

#[derive(Serialize)]
#[serde(tag = "phase", rename_all = "camelCase")]
pub enum Progress {
    Downloading {
        downloaded: usize,
        total: Option<u64>,
    },
    Verifying,
    Installing,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Failure {
    Check,
    Download,
    Verification,
    Install,
    Changed,
    Busy,
}

fn updater(app: &AppHandle, url: Url) -> tauri_plugin_updater::Result<Updater> {
    let handle = app.clone();
    app.updater_builder()
        .endpoints(vec![url])?
        .timeout(Duration::from_secs(8))
        .configure_client(|client| {
            client
                .https_only(true)
                .read_timeout(Duration::from_secs(30))
        })
        .on_before_exit(move || {
            // Windows 安装器直接退出进程，不会经过 RunEvent::Exit。
            desktop::shutdown(&handle);
            handle.cleanup_before_exit();
        })
        .build()
}

/// 无更新也是成功。失败的分支退出竞争，先成功的分支取消另一条请求。
async fn first_release(github: Updater, gitee: Updater) -> Result<Option<Release>, Failure> {
    let (update, backup) = tokio::select! {
        Ok(update) = github.check() => (update, gitee),
        Ok(update) = gitee.check() => (update, github),
        else => return Err(Failure::Check),
    };
    Ok(update.map(|update| Release { update, backup }))
}

pub async fn check(app: &AppHandle) -> Result<Option<Release>, Failure> {
    let endpoints: [Url; 2] =
        serde_json::from_value(app.config().plugins.0["updater"]["endpoints"].clone())
            .map_err(|_| Failure::Check)?;
    let [github, gitee] = endpoints.map(|url| updater(app, url).map_err(|_| Failure::Check));
    first_release(github?, gitee?)
        .await
        .inspect_err(|_| log::warn!("两个更新源均未取得有效清单"))
}

async fn download(update: &Update, notify: &impl Fn(Progress)) -> Result<Vec<u8>, Failure> {
    let mut downloaded = 0;
    notify(Progress::Downloading {
        downloaded,
        total: None,
    });
    update
        .download(
            |chunk, total| {
                downloaded += chunk;
                notify(Progress::Downloading { downloaded, total });
            },
            || notify(Progress::Verifying),
        )
        .await
        .map_err(|error| {
            let failure = match error {
                Error::Network(_) | Error::Reqwest(_) => Failure::Download,
                _ => Failure::Verification,
            };
            log::warn!("获取更新包失败 {failure:?}");
            failure
        })
}

impl Release {
    /// 只在传输失败时重新查询备用源，不能悄悄安装用户没确认的另一个版本。
    async fn package(&self, notify: impl Fn(Progress)) -> Result<Vec<u8>, Failure> {
        match download(&self.update, &notify).await {
            Err(Failure::Download) => {}
            result => return result,
        }
        let mirror = self
            .backup
            .check()
            .await
            .map_err(|_| Failure::Download)?
            .filter(|other| {
                other.version == self.update.version && other.signature == self.update.signature
            })
            .ok_or(Failure::Changed)?;
        download(&mirror, &notify).await
    }

    pub async fn install(&self, notify: impl Fn(Progress)) -> Result<(), Failure> {
        let bytes = self.package(&notify).await?;
        let update = self.update.clone();
        notify(Progress::Installing);
        // 安装和退出钩子都包含阻塞操作，留出异步运行时供托管任务完成收尾。
        tokio::task::spawn_blocking(move || update.install(bytes))
            .await
            .map_err(|_| Failure::Install)?
            .map_err(|_| {
                log::error!("无法启动更新安装程序");
                Failure::Install
            })
    }
}
