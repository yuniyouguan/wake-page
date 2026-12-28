//! 只记录网站本身的可持久配置。

use sea_orm::entity::prelude::*;

/// 只记录网站本身的可持久配置。
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "sites")]
pub struct Model {
    /// 网站标识。
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    /// 显示名称。
    pub name: String,
    /// 本机规范化根目录。
    pub root_path: String,
    /// 项目相对入口。
    pub entry: String,
    /// 分类移除后为空。
    pub category_id: Option<String>,
    /// 首选打开方式。
    pub open_mode: String,
    /// 收藏位置，未收藏为空。
    pub favorite_order: Option<i32>,
    /// 上次成功交给浏览器的时间。
    pub last_opened_at: Option<i64>,
    /// 首次登记时间。
    pub created_at: i64,
    /// 最后配置变更时间。
    pub updated_at: i64,
}

/// 关联约束由首版数据库结构维护，详情按需查询。
#[derive(Clone, Copy, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
