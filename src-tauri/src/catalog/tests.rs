//! 本地文件和实际 SQLite 的集成回归，覆盖重启、并发、分类及保留端口。

use super::*;
use crate::{db, error::PORT_BUSY, project::ENTRY};
use std::fs;

/// 文件与目录并发导入只登记一次，重复操作不能改变配置或扩大访问范围。
#[tokio::test]
async fn concurrent_import_survives_reopen_and_reuses_the_same_record() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("带 空格 #测试");
    let data = temp.path().join("数据 #目录");
    fs::create_dir(&root).unwrap();
    fs::write(root.join(ENTRY), "<title>工作笔记</title>").unwrap();
    let db = db::connect(&data).await.unwrap();
    let folder = Import {
        path: root.clone(),
        ..Default::default()
    };
    let file = Import {
        path: root.join(ENTRY),
        name: Some("笔记".into()),
        ..Default::default()
    };
    let (one, two) = tokio::join!(import(&db, folder), import(&db, file.clone()));
    let (one, two) = (one.unwrap(), two.unwrap());
    assert_ne!(one.created, two.created);
    assert_eq!(one.site.id, two.site.id);
    assert_eq!(one.site.service.scope, two.site.service.scope);
    assert_eq!(one.site.name, two.site.name);
    let id = one.site.id;
    favorites(&db, vec![id.clone()]).await.unwrap();
    db.close().await.unwrap();
    let db = db::connect(&data).await.unwrap();
    let library = list(&db).await.unwrap();
    assert_eq!(library.len(), 1);
    assert_eq!(library[0].favorite_order, Some(0));
    assert!(library[0].last_used.is_none());
    assert_eq!(library[0].service.port, two.site.service.port);
    let html = root.join("another.html");
    fs::write(&html, "new").unwrap();
    assert_eq!(
        import(
            &db,
            Import {
                path: html,
                port: Some(two.site.service.port),
                ..Default::default()
            }
        )
        .await
        .unwrap_err(),
        PORT_BUSY
    );
    assert_eq!(list(&db).await.unwrap().len(), 1);
    remove(&db, &id).await.unwrap();
    assert!(root.join(ENTRY).is_file());
    db.close().await.unwrap();
}

/// 增删自定义分类不应导致网站或运行配置消失。
#[tokio::test]
async fn deleting_category_keeps_its_sites() {
    let temp = tempfile::tempdir().unwrap();
    let db = db::connect(&temp.path().join("db")).await.unwrap();
    categories::save(
        &db,
        CategoryDraft {
            id: None,
            name: "设计实验".into(),
            icon: "palette".into(),
            color: "purple".into(),
        },
    )
    .await
    .unwrap();
    let category = categories::list(&db).await.unwrap().pop().unwrap();
    fs::write(temp.path().join(ENTRY), "test").unwrap();
    let site = import(
        &db,
        Import {
            path: temp.path().to_owned(),
            category: Some(category.id.clone()),
            ..Default::default()
        },
    )
    .await
    .unwrap()
    .site;
    assert_eq!(site.category, category.id);
    categories::remove(&db, category.id).await.unwrap();
    assert_eq!(get(&db, &site.id).await.unwrap().category, "other");
    db.close().await.unwrap();
}
