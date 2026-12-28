//! 登记、重新定位和排序均在本地事务内完成。异步入口检测在获取连接之前进行。

use super::{
    DEFAULT_HEADER_TIMEOUT_SECONDS, DEFAULT_MAX_CONNECTIONS, DEFAULT_MAX_CONNECTIONS_PER_PEER,
    Import, ImportResult, MAIN_SERVICE, ServiceOptions, Site, Update, categories, query::existing,
};
use crate::{
    db::entity::{service, site},
    error::{Issue, MISSING, PORT_BUSY, Result},
    project,
};
use chrono::Utc;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait,
    IntoActiveModel, QueryFilter, TransactionTrait, sea_query::Expr,
};
use std::net::Ipv4Addr;
use tokio::net::TcpListener;
use uuid::Uuid;

/// 端口唯一索引只查询一个候选端口。显式端口与外部进程的冲突留到实际启动时处理。
async fn assign_port(
    db: &impl ConnectionTrait,
    preferred: Option<u16>,
    owner: Option<&str>,
) -> Result<u16> {
    for _ in 0..16 {
        let port = match preferred {
            Some(0) => return Err(PORT_BUSY),
            Some(port) => port,
            None => TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
                .await
                .and_then(|listener| listener.local_addr())
                .map_err(|_| PORT_BUSY)?
                .port(),
        };
        let reserved = service::Entity::find()
            .filter(service::Column::Port.eq(port))
            .one(db)
            .await?;
        if reserved.is_none_or(|row| {
            Some(row.site_id.as_str()) == owner && row.service_key == MAIN_SERVICE
        }) {
            return Ok(port);
        }
        if preferred.is_some() {
            break;
        }
    }
    Err(PORT_BUSY)
}

/// 唯一约束和单连接事务使桌面及 MCP 的并发导入只产生一份登记。重复导入保留原范围与配置。
pub async fn import(db: &DatabaseConnection, input: Import) -> Result<ImportResult> {
    let detected = project::inspect(input.path, input.entry).await?;
    let txn = db.begin().await?;
    if let Some(site) = existing(&txn, &detected).await? {
        txn.commit().await?;
        return Ok(ImportResult {
            site,
            created: false,
        });
    }
    if input
        .open_mode
        .or(detected.open_mode)
        .is_some_and(|mode| mode != "browser")
    {
        return Err(Issue::new(
            "UNSUPPORTED_OPEN_MODE",
            "当前版本仅支持使用默认浏览器打开。",
        ));
    }
    let category =
        categories::resolve(&txn, input.category.or(detected.category).as_deref()).await?;
    let port = assign_port(&txn, input.port, None).await?;
    let id = format!("site_{}", Uuid::new_v4().simple());
    let now = Utc::now().timestamp_millis();
    let name = input
        .name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .unwrap_or(&detected.name);
    let options = ServiceOptions {
        allow_lan: input.allow_lan.unwrap_or(false),
        header_timeout_seconds: input
            .header_timeout_seconds
            .unwrap_or(DEFAULT_HEADER_TIMEOUT_SECONDS),
        max_connections: input.max_connections.unwrap_or(DEFAULT_MAX_CONNECTIONS),
        max_connections_per_peer: input
            .max_connections_per_peer
            .unwrap_or(DEFAULT_MAX_CONNECTIONS_PER_PEER),
    };
    options.validate()?;
    let row = site::Model {
        id: id.clone(),
        name: name.to_owned(),
        root_path: detected.root.to_string_lossy().into_owned(),
        entry: detected.entry,
        category_id: category,
        open_mode: "browser".into(),
        favorite_order: None,
        last_opened_at: None,
        created_at: now,
        updated_at: now,
    };
    let main = service::Model {
        site_id: id,
        service_key: MAIN_SERVICE.into(),
        driver: detected.driver.into(),
        working_dir: ".".into(),
        port,
        serve_scope: detected.scope.as_str().into(),
        allow_lan: options.allow_lan,
        header_timeout_seconds: options.header_timeout_seconds as i32,
        max_connections: options.max_connections as i32,
        max_connections_per_peer: options.max_connections_per_peer as i32,
    };
    site::Entity::insert(row.clone().into_active_model())
        .exec(&txn)
        .await?;
    service::Entity::insert(main.clone().into_active_model())
        .exec(&txn)
        .await?;
    let site = Site::from_models(row, main)?;
    txn.commit().await?;
    Ok(ImportResult {
        site,
        created: true,
    })
}

/// 编辑与重新定位只改变配置，保留 ID、收藏、历史和原始项目。
pub async fn update(db: &DatabaseConnection, draft: Update) -> Result<()> {
    if draft.name.trim().is_empty() {
        return Err(Issue::new("INVALID_NAME", "请输入网站名称。"));
    }
    let project = match draft.path {
        Some(path) => Some(project::inspect(path, None).await?),
        None => None,
    };
    let txn = db.begin().await?;
    let mut row = site::ActiveModel {
        id: Set(draft.id.clone()),
        name: Set(draft.name.trim().into()),
        category_id: Set(categories::resolve(&txn, Some(&draft.category)).await?),
        updated_at: Set(Utc::now().timestamp_millis()),
        ..Default::default()
    };
    let service_changed = project.is_some()
        || draft.port.is_some()
        || draft.allow_lan.is_some()
        || draft.header_timeout_seconds.is_some()
        || draft.max_connections.is_some()
        || draft.max_connections_per_peer.is_some();
    if service_changed {
        let current = service::Entity::find_by_id((draft.id.clone(), MAIN_SERVICE.into()))
            .one(&txn)
            .await?
            .ok_or(MISSING)?;
        let options = ServiceOptions {
            allow_lan: draft.allow_lan.unwrap_or(current.allow_lan),
            header_timeout_seconds: draft
                .header_timeout_seconds
                .unwrap_or(current.header_timeout_seconds as u32),
            max_connections: draft
                .max_connections
                .unwrap_or(current.max_connections as u32),
            max_connections_per_peer: draft
                .max_connections_per_peer
                .unwrap_or(current.max_connections_per_peer as u32),
        };
        options.validate()?;
        let mut main = service::ActiveModel {
            site_id: Set(draft.id.clone()),
            service_key: Set(MAIN_SERVICE.into()),
            ..Default::default()
        };
        if let Some(port) = draft.port {
            main.port = Set(assign_port(&txn, Some(port), Some(&draft.id)).await?);
        }
        main.allow_lan = Set(options.allow_lan);
        main.header_timeout_seconds = Set(options.header_timeout_seconds as i32);
        main.max_connections = Set(options.max_connections as i32);
        main.max_connections_per_peer = Set(options.max_connections_per_peer as i32);
        if let Some(project) = project {
            if existing(&txn, &project)
                .await?
                .is_some_and(|other| other.id != draft.id)
            {
                return Err(Issue::new("SITE_EXISTS", "此入口已登记，请选择其他项目。"));
            }
            row.root_path = Set(project.root.to_string_lossy().into_owned());
            row.entry = Set(project.entry);
            main.driver = Set(project.driver.into());
            main.serve_scope = Set(project.scope.as_str().into());
        }
        service::Entity::update(main).exec(&txn).await?;
    }
    site::Entity::update(row).exec(&txn).await?;
    txn.commit().await?;
    Ok(())
}

/// 仅修改监听范围，避免 MCP 为了改一个开关覆盖名称或分类。
pub async fn update_service_options(
    db: &DatabaseConnection,
    id: &str,
    options: ServiceOptions,
) -> Result<()> {
    options.validate()?;
    service::Entity::update(service::ActiveModel {
        site_id: Set(id.to_owned()),
        service_key: Set(MAIN_SERVICE.into()),
        allow_lan: Set(options.allow_lan),
        header_timeout_seconds: Set(options.header_timeout_seconds as i32),
        max_connections: Set(options.max_connections as i32),
        max_connections_per_peer: Set(options.max_connections_per_peer as i32),
        ..Default::default()
    })
    .exec(db)
    .await?;
    Ok(())
}

/// 仅在系统接受打开请求后调用。
pub async fn mark_opened(db: &DatabaseConnection, id: &str) -> Result<()> {
    site::Entity::update(site::ActiveModel {
        id: Set(id.to_owned()),
        last_opened_at: Set(Some(Utc::now().timestamp_millis())),
        ..Default::default()
    })
    .exec(db)
    .await?;
    Ok(())
}

/// 整体替换用户明确排好的收藏顺序，普通网站查询不维护第二份收藏数据。
pub async fn favorites(db: &DatabaseConnection, ids: Vec<String>) -> Result<()> {
    let txn = db.begin().await?;
    site::Entity::update_many()
        .col_expr(
            site::Column::FavoriteOrder,
            Expr::value(Option::<i32>::None),
        )
        .filter(site::Column::FavoriteOrder.is_not_null())
        .exec(&txn)
        .await?;
    for (i, id) in ids.into_iter().enumerate() {
        site::Entity::update(site::ActiveModel {
            id: Set(id),
            favorite_order: Set(Some(i as i32)),
            ..Default::default()
        })
        .exec(&txn)
        .await?;
    }
    txn.commit().await?;
    Ok(())
}

/// SQLite 级联清理关联记录，不触碰网站源文件。
pub async fn remove(db: &DatabaseConnection, id: &str) -> Result<()> {
    if site::Entity::delete_by_id(id.to_owned())
        .exec(db)
        .await?
        .rows_affected
        == 0
    {
        return Err(MISSING);
    }
    Ok(())
}
