//! 静态网站使用 main 服务，端口归具体服务所有。

use sea_orm::entity::prelude::*;

/// 静态网站使用 main 服务，端口归具体服务所有。
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "site_services")]
pub struct Model {
    /// 所属网站。
    #[sea_orm(primary_key, auto_increment = false)]
    pub site_id: String,
    /// 网站内的稳定服务键。
    #[sea_orm(primary_key, auto_increment = false)]
    pub service_key: String,
    /// 运行驱动。
    pub driver: String,
    /// 项目内工作目录。
    pub working_dir: String,
    /// 保留的本机端口。
    pub port: u16,
    /// 显式授权的资源范围。
    pub serve_scope: String,
    /// 是否允许局域网访问，SQLite 中使用 0/1 保存。
    pub allow_lan: bool,
    /// 读取 HTTP 请求头的最长等待秒数。
    pub header_timeout_seconds: i32,
    /// 单个静态服务允许的总连接数。
    pub max_connections: i32,
    /// 单个 IP 允许的并发连接数。
    pub max_connections_per_peer: i32,
}

/// 通过外键直接查询所属网站。
#[derive(Clone, Copy, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    /// 所属网站。
    #[sea_orm(
        belongs_to = "super::site::Entity",
        from = "Column::SiteId",
        to = "super::site::Column::Id"
    )]
    Site,
}

impl Related<super::site::Entity> for Entity {
    /// 使用数据库结构中定义的外键关联。
    fn to() -> RelationDef {
        Relation::Site.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
