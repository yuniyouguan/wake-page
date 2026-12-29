//! 截图队列只接受已就绪的地址。渲染和缓存分别由平台与文件模块负责。

use super::Library;
use crate::{
    changes::Change,
    error::{Issue, Result},
    history::Event,
    runtime::Status,
};
use tokio::sync::mpsc;

/// 截图任务只接受运行模块产生的地址和 ID，外部无法传入任意 URL。
pub struct Capture {
    /// 不再运行或已删除时，丢弃旧任务的截图。
    site_id: String,
    /// 将任务关联到正确的运行。
    run_id: String,
    /// 主服务就绪地址。
    url: String,
}

impl Library {
    pub(super) async fn queue_missing_cover(&self, id: &str) {
        if self.captures.is_some() && !self.covers.exists(id).await {
            let _ = self.queue_cover(id);
        }
    }

    /// 封面独立于服务就绪结果，刷新请求也只能针对当前运行实例。
    pub fn queue_cover(&self, id: &str) -> Result<()> {
        self.accepting()?;
        let slot = self.slots.slot(id)?;
        let permit = self
            .captures
            .as_ref()
            .and_then(|tx| tx.try_reserve().ok())
            .ok_or(Issue::new("COVER_FAILED", "封面暂时无法生成，请稍后重试。"))?;
        if let Some((run_id, url)) = slot.begin_capture()? {
            permit.send(Capture {
                site_id: id.to_owned(),
                run_id,
                url,
            });
            self.changes.send(Change::Cover);
        }
        Ok(())
    }

    /// 只有已登记的内部 ID 能用作缓存文件名，不接受用户传入的任意文件路径。
    pub async fn read_cover(&self, id: &str) -> Result<Vec<u8>> {
        self.slots.slot(id)?;
        self.covers
            .read(id)
            .await
            .map_err(|_| Issue::new("COVER_FAILED", "封面暂时不可用。"))
    }

    /// 应用内只有一个消费者，渲染完成后再次核对运行编号，避免重启后写回过期图片。
    pub async fn process_covers<F: Future<Output = Option<Vec<u8>>> + Send>(
        &self,
        mut jobs: mpsc::Receiver<Capture>,
        render: impl Fn(String) -> F,
    ) {
        while let Some(job) = jobs.recv().await {
            let Ok(slot) = self.slots.slot(&job.site_id) else {
                continue;
            };
            let state = slot.snapshot();
            if state.status != Status::Running || state.run_id.as_ref() != Some(&job.run_id) {
                continue;
            }
            let data = render(job.url).await;
            let staged = match data {
                Some(bytes) => self
                    .covers
                    .stage(bytes)
                    .await
                    .inspect_err(|e| log::warn!("封面临时文件写入失败 {:?}", e.kind()))
                    .ok(),
                None => None,
            };
            let instance = slot.instance.lock().await;
            let Some(active) = instance
                .as_ref()
                .filter(|active| active.run.id == job.run_id)
            else {
                continue;
            };
            let saved = match staged {
                Some(staged) => self
                    .covers
                    .commit(&job.site_id, staged)
                    .await
                    .inspect_err(|e| log::warn!("封面提交失败 {:?}", e.kind()))
                    .is_ok(),
                None => false,
            };
            slot.finish_capture(saved);
            let event = if saved {
                Event::CoverReady
            } else {
                Event::CoverFailed
            };
            self.log_event(&active.run, None, event).await;
            self.changes.send(Change::Cover);
        }
    }
}
