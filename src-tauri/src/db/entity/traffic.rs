//! 每日访问汇总，存储短期分组，不保存用户代理或原始地址。

use sea_orm::entity::prelude::*;

/// 每日访问汇总，存储短期分组，不保存用户代理或原始地址。
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "site_daily_stats")]
pub struct Model {
    /// 所属网站。
    #[sea_orm(primary_key, auto_increment = false)]
    pub site_id: String,
    /// 本地自然日。
    #[sea_orm(primary_key, auto_increment = false)]
    pub day: String,
    /// 仅用于当日估算的匿名分组。
    #[sea_orm(primary_key, auto_increment = false)]
    pub visitor: String,
    /// 当日文档浏览次数。
    pub views: i64,
}

/// 关联约束由首版数据库结构维护，详情按需查询。
#[derive(Clone, Copy, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
