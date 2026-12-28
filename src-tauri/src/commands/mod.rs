//! Tauri 命令只处理桌面交互、参数和返回结果，业务规则由各功能模块提供。

pub mod project;
pub mod skill;

pub mod categories;
pub mod sites;
#[cfg(windows)]
pub mod updates;
