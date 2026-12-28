//! 将用户操作和服务状态分开。超时返回可复查的操作 ID，不重新触发浏览器或服务。

use super::Library;
use crate::{
    error::{Issue, Result, START_FAILED},
    runtime::{Live, Status},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
    time::Duration,
};
use uuid::Uuid;

/// 桌面和 AI 共用的服务动作。
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// 仅保证服务已就绪。
    Start,
    /// 服务就绪后调用系统浏览器。
    Open,
    /// 停止实例或取消未完成的启动。
    Stop,
    /// 在同一个站点锁内依次停止与启动。
    Restart,
}

/// 操作结果独立于网站运行状态，序列化值沿用既有 MCP 协议。
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    /// 等待时间已到，后台继续完成原操作。
    Pending,
    /// 本次请求已成功完成。
    Completed,
    /// 本次请求未完成，错误说明保存在操作结果中。
    Failed,
}

/// 操作可失败而服务仍保持就绪，例如系统未接收打开请求。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    /// 用户请求的稳定标识。
    pub operation_id: String,
    /// 操作对象。
    pub site_id: String,
    /// 完成、等待或失败。
    pub outcome: Outcome,
    /// 操作对应的运行状态。
    pub status: Status,
    /// 本次关联的实际运行。
    pub run_id: Option<String>,
    /// 仅服务就绪时可用的地址。
    pub url: Option<String>,
    /// 本次动作失败原因。
    pub error: Option<Issue>,
}

impl Operation {
    pub(super) fn new(id: &str) -> Self {
        Self {
            site_id: id.to_owned(),
            operation_id: format!("op_{}", Uuid::new_v4().simple()),
            outcome: Outcome::Pending,
            status: Status::Stopped,
            run_id: None,
            url: None,
            error: None,
        }
    }

    /// 在实例锁内固定本次操作关联的运行。停止后没有实时实例，仍要保留刚停止的 ID。
    pub(super) fn observe(&mut self, live: Live) {
        self.status = live.status;
        if let Some(id) = live.run_id {
            self.run_id = Some(id);
        }
        self.url = live.url;
    }

    fn finish(&mut self, result: Result<()>) {
        self.outcome = if result.is_ok() {
            Outcome::Completed
        } else {
            Outcome::Failed
        };
        self.error = result.err();
    }
}

/// 按操作编号直接查进度，只有已结束的操作参与淘汰。
#[derive(Default)]
pub(super) struct Operations {
    items: HashMap<String, Operation>,
    completed: VecDeque<String>,
}

impl Library {
    /// MCP 同步等待最多十秒。超时只结束等待，任务仍会更新这条操作。
    pub async fn perform(self: &Arc<Self>, id: &str, action: Action) -> Operation {
        let mut op = Operation::new(id);
        op.status = self.slots.snapshot(id).status;
        self.remember(&op);
        let this = self.clone();
        let mut job = op.clone();
        let task = tokio::spawn(async move {
            let result = this.execute(action, &mut job).await;
            job.finish(result);
            this.remember(&job);
            job
        });
        match tokio::time::timeout(Duration::from_secs(10), task).await {
            Ok(Ok(done)) => done,
            Ok(Err(_)) => {
                op.finish(Err(START_FAILED));
                self.remember(&op);
                op
            }
            Err(_) => self.operation(id, &op.operation_id).unwrap_or(op),
        }
    }

    /// 只更新已登记的 MCP 操作。桌面命令同样记录历史，但不占用可轮询的操作列表。
    pub(super) fn progress(&self, op: &Operation) {
        let mut ops = self.operations.lock().expect("更新操作进度");
        if let Some(entry) = ops.items.get_mut(&op.operation_id) {
            entry.clone_from(op);
        }
    }

    /// 仅保留在途及最近结束的操作，长期故障通过运行历史查询。
    fn remember(&self, op: &Operation) {
        let mut ops = self.operations.lock().expect("记录操作结果");
        ops.items.insert(op.operation_id.clone(), op.clone());
        if op.outcome != Outcome::Pending {
            ops.completed.push_back(op.operation_id.clone());
            if ops.completed.len() > 128
                && let Some(oldest) = ops.completed.pop_front()
            {
                ops.items.remove(&oldest);
            }
        }
    }

    /// 跨网站查询操作 ID 时不返回其他网站的信息。
    pub fn operation(&self, id: &str, operation: &str) -> Result<Operation> {
        self.operations
            .lock()
            .expect("读取操作结果")
            .items
            .get(operation)
            .filter(|item| item.site_id == id)
            .cloned()
            .ok_or(Issue::new(
                "OPERATION_NOT_FOUND",
                "操作已过期，请读取当前网站状态。",
            ))
    }
}
