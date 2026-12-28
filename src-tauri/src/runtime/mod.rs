//! 运行时只持有本次唤页实际创建的服务。网站配置、运行历史和实时状态互相独立。

mod address;
mod state;
mod static_http;
pub(crate) use address::site_url;
pub use state::{CaptureState, Live, Phase, Status};
pub use static_http::Server;

use crate::{
    changes::{Change, Signals},
    error::{CANCELLED, Issue, MISSING, Result},
    history::Run,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::Mutex as AsyncMutex;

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
    state: Mutex<Phase>,
}

impl Slot {
    pub fn snapshot(&self) -> Live {
        self.state.lock().expect("读取运行状态").snapshot()
    }

    pub fn publish(&self, state: Phase, notify: &Signals) {
        *self.state.lock().expect("更新运行状态") = state;
        notify.send(Change::Sites);
    }

    /// 就绪和取消使用同一把短锁。取消已生效时，不能再发布可访问地址。
    pub fn ready(&self, url: String, notify: &Signals) -> Result<()> {
        let mut state = self.state.lock().expect("发布服务地址");
        let Phase::Starting { run_id, cancel } = &*state else {
            return Err(CANCELLED);
        };
        if cancel.is_cancelled() {
            return Err(CANCELLED);
        }
        *state = Phase::Running {
            run_id: run_id.clone(),
            started_at: chrono::Utc::now().timestamp_millis(),
            url,
            capture: CaptureState::Idle,
        };
        notify.send(Change::Sites);
        Ok(())
    }

    /// 同一运行的重复截图请求复用正在执行的任务。
    pub fn begin_capture(&self) -> Result<Option<(String, String)>> {
        let mut state = self.state.lock().expect("更新封面任务");
        let Phase::Running {
            run_id,
            url,
            capture,
            ..
        } = &mut *state
        else {
            return Err(Issue::new("NOT_RUNNING", "请先启动网站再刷新封面。"));
        };
        if *capture == CaptureState::Capturing {
            return Ok(None);
        }
        *capture = CaptureState::Capturing;
        Ok(Some((run_id.clone(), url.clone())))
    }

    /// 调用方已在实例锁内核对本次运行。
    pub fn finish_capture(&self, saved: bool) {
        if let Phase::Running { capture, .. } = &mut *self.state.lock().expect("完成封面任务")
        {
            *capture = if saved {
                CaptureState::Idle
            } else {
                CaptureState::Failed
            };
        }
    }

    pub fn cancel_pending(&self) {
        let state = self.state.lock().expect("获取启动任务");
        if let Phase::Preparing { cancel, .. } | Phase::Starting { cancel, .. } = &*state {
            cancel.cancel();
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
