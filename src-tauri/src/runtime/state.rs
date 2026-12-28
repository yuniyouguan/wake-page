//! 状态机持有各阶段真正有效的字段，快照只复制展示数据，取消句柄不离开运行层。

use crate::error::Issue;
use serde::Serialize;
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
    /// 同一运行只能有一个封面任务。
    pub capture: CaptureState,
}

#[derive(Clone, Copy, Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CaptureState {
    #[default]
    Idle,
    Capturing,
    Failed,
}

/// 只有准备和监听阶段能被取消。就绪后只有运行态能取得访问地址和封面任务。
#[derive(Default)]
pub enum Phase {
    #[default]
    Stopped,
    Preparing {
        run_id: String,
        cancel: CancellationToken,
    },
    Starting {
        run_id: String,
        cancel: CancellationToken,
    },
    Running {
        run_id: String,
        started_at: i64,
        url: String,
        capture: CaptureState,
    },
    Stopping {
        run_id: String,
    },
    Failed {
        run_id: String,
        error: Issue,
    },
}

impl Phase {
    pub(super) fn snapshot(&self) -> Live {
        let (status, run_id) = match self {
            Self::Stopped => return Live::default(),
            Self::Preparing { run_id, .. } => (Status::Preparing, run_id),
            Self::Starting { run_id, .. } => (Status::Starting, run_id),
            Self::Stopping { run_id } => (Status::Stopping, run_id),
            Self::Failed { run_id, error } => {
                return Live {
                    status: Status::Failed,
                    run_id: Some(run_id.clone()),
                    error: Some(*error),
                    ..Default::default()
                };
            }
            Self::Running {
                run_id,
                started_at,
                url,
                capture,
            } => {
                return Live {
                    status: Status::Running,
                    run_id: Some(run_id.clone()),
                    started_at: Some(*started_at),
                    url: Some(url.clone()),
                    capture: *capture,
                    error: None,
                };
            }
        };
        Live {
            status,
            run_id: Some(run_id.clone()),
            ..Default::default()
        }
    }
}
