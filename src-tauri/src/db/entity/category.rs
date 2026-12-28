//! 内置名称由语言包决定，手动命名始终显示原文。

use sea_orm::entity::prelude::*;

/// 内置名称由语言包决定，手动命名始终显示原文。
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "categories")]
pub struct Model {
    /// 稳定分类标识。
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    /// 初始分类翻译键。
    pub builtin_key: Option<String>,
    /// 用户指定名称。
    pub name: Option<String>,
    /// Lucide 图标标识。
    pub icon: String,
    /// 主题颜色名称。
    pub color: String,
    /// 显示顺序。
    pub sort_order: i32,
    /// 创建时间。
    pub created_at: i64,
    /// 上次修改时间。
    pub updated_at: i64,
}

/// 关联约束由首版数据库结构维护，详情按需查询。
#[derive(Clone, Copy, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
