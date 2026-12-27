//! 运行时只持有本次唤页实际创建的服务。网站配置、运行历史和实时状态互相独立。

mod static_http;
pub use static_http::Server;

use crate::{
    error::{Issue, MISSING, Result},
    history::Run,
};
use serde::Serialize;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::Mutex as AsyncMutex;
use tokio_util::sync::CancellationToken;

/// 单站点生命周期阶段，调用方等待超时不会把服务标记为失败。
#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// 当前无实例。
    #[default]
    Stopped,
    /// 正在检查配置和入口。
    Preparing,
    /// 正在绑定、探测服务。
    Starting,
    /// 服务通过就绪检查。
    Running,
    /// 正在回收本次实例。
    Stopping,
    /// 最近一次启动未完成或运行意外中断。
    Failed,
}

/// 实时快照只含可展示的状态，不把句柄发给客户端。
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Live {
    /// 网站状态。
    pub status: Status,
    /// 本次运行 ID，可定位故障日志。
    pub run_id: Option<String>,
    /// 就绪后的启动时间。
    pub started_at: Option<i64>,
    /// 仅就绪时提供地址。
    pub url: Option<String>,
    /// 服务级错误，浏览器失败单独记录为操作结果。
    pub error: Option<Issue>,
    /// 封面任务的即时进度，不影响网站本身的运行状态。
    pub capturing: bool,
    /// 手动刷新失败时复用原有图片并提示重试。
    pub cover_failed: bool,
}

/// 持有服务及运行记录，两者一起开始和结束。
pub struct Instance {
    /// 可取消且能等待实际退出的服务。
    pub server: Server,
    /// 本次运行的历史标识。
    pub run: Run,
}

/// 同一网站的启动、配置修改和停止串行，不阻塞其他网站或读取快照。
#[derive(Default)]
pub struct Slot {
    /// 在就绪后持有实例，操作必须先拿到同一把锁。
    pub instance: AsyncMutex<Option<Instance>>,
    /// 只读状态允许在启动未完成时独立查询。
    state: Mutex<Live>,
    /// 允许停止请求取消正在等待就绪的启动。
    preparing: Mutex<Option<CancellationToken>>,
}

impl Slot {
    /// 读取当前阶段，不等待外部 I/O。
    pub fn snapshot(&self) -> Live {
        self.state.lock().expect("读取运行状态").clone()
    }

    /// 先写入状态再通知客户端刷新。
    pub fn publish(&self, state: Live, notify: &Signals) {
        *self.state.lock().expect("更新运行状态") = state;
        notify.send(Change::Sites);
    }

    /// 在一次状态读取中取得当前运行和地址，相同运行的重复请求复用正在执行的截图。
    pub fn begin_capture(&self) -> Result<Option<(String, String)>> {
        let mut live = self.state.lock().expect("更新封面任务");
        if live.capturing {
            return Ok(None);
        }
        let (Some(run_id), Some(url)) = (&live.run_id, &live.url) else {
            return Err(Issue::new("NOT_RUNNING", "请先启动网站再刷新封面。"));
        };
        let target = (run_id.clone(), url.clone());
        live.capturing = true;
        live.cover_failed = false;
        Ok(Some(target))
    }

    /// 截图消费者已在实例锁内确认运行 ID，写入结果后才能发出完成通知。
    pub fn finish_capture(&self, saved: bool) {
        let mut live = self.state.lock().expect("完成封面任务");
        live.capturing = false;
        live.cover_failed = !saved;
    }

    /// 注册或移除当前的启动取消信号。
    pub fn set_pending(&self, token: Option<CancellationToken>) {
        *self.preparing.lock().expect("更新启动任务") = token;
    }

    /// 在等待实例锁之前通知启动任务尽快结束。
    pub fn cancel_pending(&self) {
        if let Some(token) = self.preparing.lock().expect("获取启动任务").as_ref() {
            token.cancel();
        }
    }
}

/// 进程内注册表的同步锁仅保护 ID 映射，耗时操作在各自的 Slot 里完成。
#[derive(Default)]
pub struct Registry(Mutex<HashMap<String, Arc<Slot>>>);

impl Registry {
    /// 仅在装载网站库和导入成功后分配，重复导入保留已有实例。
    pub fn register(&self, id: String) {
        self.0.lock().expect("登记运行实例").entry(id).or_default();
    }

    /// 查询和迟到的任务不会为已移除的网站重建运行对象。
    pub fn slot(&self, id: &str) -> Result<Arc<Slot>> {
        self.0
            .lock()
            .expect("获取站点运行实例")
            .get(id)
            .cloned()
            .ok_or(MISSING)
    }

    /// 操作返回前网站可能已被移除，此时没有运行中的实例。
    pub fn snapshot(&self, id: &str) -> Live {
        self.slot(id)
            .map(|slot| slot.snapshot())
            .unwrap_or_default()
    }

    /// 网站移除后释放控制对象。
    pub fn forget(&self, id: &str) {
        self.0.lock().expect("移除运行实例").remove(id);
    }

    /// 应用退出时快照所有实例，遍历期间不持有映射锁。
    pub fn all(&self) -> Vec<Arc<Slot>> {
        self.0
            .lock()
            .expect("枚举运行实例")
            .values()
            .cloned()
            .collect()
    }
}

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
pub struct Signals(tokio::sync::broadcast::Sender<Change>);

impl Default for Signals {
    fn default() -> Self {
        Self(tokio::sync::broadcast::channel(64).0)
    }
}

impl Signals {
    /// 浏览器页面尚未挂载时允许无订阅者。
    pub fn send(&self, change: Change) {
        let _ = self.0.send(change);
    }
    /// 桌面应用独立转发变更，不在业务模块引入窗口句柄。
    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<Change> {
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
