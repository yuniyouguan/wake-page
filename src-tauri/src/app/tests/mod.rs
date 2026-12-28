//! 临时本机 HTTP + 真实数据库，不调用用户默认浏览器。

mod activity;
mod covers;
mod edits;
mod hosting;
mod lifecycle;

use super::*;
use crate::{
    catalog::{Import, Update},
    error::{CANCELLED, OPEN_FAILED, PORT_BUSY, RUNNING},
    project::ENTRY,
    runtime::Status,
};
use sea_orm::{ConnectionTrait, TransactionTrait};
use std::{fs, net::TcpListener, path::PathBuf, time::Duration};

/// 本机托管测试直连回环地址，不受系统代理设置影响。
fn local_http() -> reqwest::Client {
    reqwest::Client::builder().no_proxy().build().unwrap()
}

/// 为每个测试建立独立站点，刻意在单文件旁放置无关文档。
async fn fixture(
    file: bool,
    browser: fn(&str) -> Result<()>,
) -> (tempfile::TempDir, Arc<Library>, Site) {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("中文 网站");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join(ENTRY), "<title>我的面板</title>").unwrap();
    fs::write(folder.join("style.css"), "body{}").unwrap();
    fs::write(folder.join(".env"), "private").unwrap();
    let path = if file { folder.join(ENTRY) } else { folder };
    let app = Library::load(tmp.path(), browser, None).await.unwrap();
    let site = app
        .import(Import {
            path,
            ..Default::default()
        })
        .await
        .unwrap()
        .site;
    (tmp, app, site)
}
