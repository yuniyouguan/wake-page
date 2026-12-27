//! 网站库只维护登记信息、用户配置和收藏。运行实例由运行模块单独管理。

pub mod categories;
mod model;
mod repository;

pub use model::{Category, CategoryDraft, Import, ImportResult, Site, Update};
pub use repository::{favorites, get, import, list, mark_opened, remove, update};

#[cfg(test)]
mod tests;
