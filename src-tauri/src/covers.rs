//! 封面的本机文件缓存。文件名只使用经过注册表确认的站点 ID。

use std::{
    collections::HashMap,
    io::{self, Write},
    path::PathBuf,
    time::UNIX_EPOCH,
};

pub struct Cache(pub PathBuf);

/// 已写入同目录临时文件、等待按运行编号提交的封面。
pub struct StagedCover(tempfile::TempPath);

impl Cache {
    fn path(&self, id: &str) -> PathBuf {
        self.0.join(format!("{id}.webp"))
    }

    pub async fn exists(&self, id: &str) -> bool {
        tokio::fs::try_exists(self.path(id)).await.unwrap_or(false)
    }

    pub async fn read(&self, id: &str) -> io::Result<Vec<u8>> {
        tokio::fs::read(self.path(id)).await
    }

    pub async fn remove(&self, id: &str) {
        if let Err(e) = tokio::fs::remove_file(self.path(id)).await
            && e.kind() != io::ErrorKind::NotFound
        {
            log::warn!("封面清理失败 {:?}", e.kind());
        }
    }

    /// 先在实例锁外写入同目录临时文件，等待确认运行编号后再提交。
    pub async fn stage(&self, data: Vec<u8>) -> io::Result<StagedCover> {
        let folder = self.0.clone();
        tokio::task::spawn_blocking(move || {
            std::fs::create_dir_all(&folder)?;
            let mut file = tempfile::NamedTempFile::new_in(folder)?;
            file.write_all(&data)?;
            Ok(StagedCover(file.into_temp_path()))
        })
        .await?
    }

    /// 只在实例锁内做最终替换，避免旧运行的封面覆盖新运行。
    pub async fn commit(&self, id: &str, staged: StagedCover) -> io::Result<()> {
        let target = self.path(id);
        tokio::task::spawn_blocking(move || staged.0.persist(target).map_err(|error| error.error))
            .await?
    }

    /// 在一次阻塞任务中枚举已有缓存。Windows 目录项已包含时间，无需按网站逐个调度文件查询。
    pub async fn versions(&self) -> HashMap<String, u64> {
        let folder = self.0.clone();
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
}
