//! 网站库、托管、统计和封面共用的变更通知。传输协议在各自的入口处理。

use crate::error::Result;
use serde::Serialize;
use tokio::sync::broadcast;

/// 一次通知只传递状态种类，数据仍从同一个网站库读取。
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Change {
    /// 网站、分类或运行状态改变。
    Sites,
    /// 访问统计发生变化。
    Traffic,
    /// 日志及运行历史有新事件。
    History,
    /// 封面缓存可读取。
    Cover,
    /// 日志、统计或网站恢复名单未能完整保存。
    StorageWarning,
}

/// 通知层不依赖 Tauri。慢客户端通过完整快照重新同步。
#[derive(Clone)]
pub struct Signals(broadcast::Sender<Change>);

impl Default for Signals {
    fn default() -> Self {
        Self(broadcast::channel(64).0)
    }
}

impl Signals {
    /// 浏览器页面尚未挂载时允许无订阅者。
    pub fn send(&self, change: Change) {
        let _ = self.0.send(change);
    }
    /// 桌面应用独立转发变更，不在业务模块引入窗口句柄。
    pub fn subscribe(&self) -> broadcast::Receiver<Change> {
        self.0.subscribe()
    }
    /// 附属记录的失败不回滚已启动的服务。
    pub fn recorded(&self, change: Change, result: Result<()>) {
        if let Err(issue) = result {
            log::warn!("附属记录未保存 {change:?} {}", issue.code);
            self.send(Change::StorageWarning);
        } else {
            self.send(change);
        }
    }
}
