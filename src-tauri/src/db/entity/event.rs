//! 面向用户的离散运行事件，文本在展示时翻译。

use sea_orm::entity::prelude::*;

/// 面向用户的离散运行事件，文本在展示时翻译。
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "site_events")]
pub struct Model {
    /// 事件序号。
    #[sea_orm(primary_key)]
    pub id: i64,
    /// 与运行组成复合外键，同时用于每站最新日志索引。
    pub site_id: String,
    /// 所属运行 ID。
    pub run_id: String,
    /// 可关联的用户操作。
    pub operation_id: Option<String>,
    /// 事件发生时间。
    pub occurred_at: i64,
    /// 日志级别。
    pub level: String,
    /// 无敏感内容的事件标识。
    pub code: String,
}

/// 通过外键直接查询所属运行记录。
#[derive(Clone, Copy, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    /// 所属运行记录。
    #[sea_orm(
        belongs_to = "super::run::Entity",
        from = "Column::RunId",
        to = "super::run::Column::Id"
    )]
    Run,
}

impl Related<super::run::Entity> for Entity {
    /// 使用数据库结构中定义的外键关联。
    fn to() -> RelationDef {
        Relation::Run.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
