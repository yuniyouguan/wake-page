//! 下次登录待恢复的网站，与实时状态和可清理的运行历史分开保存。

use sea_orm::entity::prelude::*;

/// 只有通过就绪检查且尚未被停止的网站才在名单中。
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "site_resume")]
pub struct Model {
    /// 恢复时按 ID 重新读取已登记的入口和端口。
    #[sea_orm(primary_key, auto_increment = false)]
    pub site_id: String,
}

/// 删除网站时由 SQLite 级联移除登记。
#[derive(Clone, Copy, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
