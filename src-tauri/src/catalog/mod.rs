//! 网站库只维护登记信息、用户配置和收藏。运行实例由运行模块单独管理。

pub mod categories;
mod model;
mod query;
mod repository;

pub use model::{
    Category, CategoryDraft, DEFAULT_HEADER_TIMEOUT_SECONDS, DEFAULT_MAX_CONNECTIONS,
    DEFAULT_MAX_CONNECTIONS_PER_PEER, Import, ImportResult, ServiceOptions, ServiceOptionsPatch,
    Site, Update,
};
pub use query::{get, ids, list};
pub use repository::{favorites, import, mark_opened, remove, update, update_service_options};

/// 当前网站唯一对外提供访问的主服务标识。
pub const MAIN_SERVICE: &str = "main";

#[cfg(test)]
mod tests;
