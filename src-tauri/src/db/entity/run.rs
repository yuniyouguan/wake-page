//! 一次从启动尝试到退出的记录。

use sea_orm::entity::prelude::*;

/// 一次从启动尝试到退出的记录。
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "site_runs")]
pub struct Model {
    /// 本次运行 ID。
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    /// 所属网站。
    pub site_id: String,
    /// 此次运行的服务标识，中断恢复无需查询当前配置。
    pub service_key: String,
    /// 开始准备的时间。
    pub started_at: i64,
    /// 服务实际就绪的时间。
    pub ready_at: Option<i64>,
    /// 退出时间。
    pub ended_at: Option<i64>,
    /// 下次启动发现中断的时间，只用于历史保留，实际退出时间仍未知。
    pub interrupted_at: Option<i64>,
    /// 结束原因或启动错误码。
    pub reason: Option<String>,
    /// 当时绑定的目标端口。
    pub port: i32,
}

/// 关联约束由首版数据库结构维护，详情按需查询。
#[derive(Clone, Copy, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
