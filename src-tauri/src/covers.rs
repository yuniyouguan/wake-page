//! 封面的本机文件缓存。文件名只使用经过注册表确认的站点 ID。

use std::{
    collections::HashMap,
    io::{self, Write},
    path::PathBuf,
    time::UNIX_EPOCH,
};

pub struct Cache(pub PathBuf);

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

    /// 临时文件与缓存位于同一目录，写完后原子替换旧封面。
    pub async fn save(&self, id: &str, data: Vec<u8>) -> io::Result<()> {
        let folder = self.0.clone();
        let target = self.path(id);
        tokio::task::spawn_blocking(move || {
            std::fs::create_dir_all(&folder)?;
            let mut file = tempfile::NamedTempFile::new_in(folder)?;
            file.write_all(&data)?;
            file.persist(target)?;
            Ok(())
        })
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
