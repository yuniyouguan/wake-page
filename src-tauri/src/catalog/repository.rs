//! 登记、重新定位和排序均在本地事务内完成。异步入口检测在获取连接之前进行。

use super::{Import, ImportResult, MAIN_SERVICE, Site, Update, categories};
use crate::{
    db::entity::{service, site},
    error::{Issue, MISSING, PORT_BUSY, Result},
    project::{self, Project},
};
use chrono::Utc;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, ConnectionTrait, DatabaseConnection, EntityTrait,
    IntoActiveModel, QueryFilter, QueryOrder, QuerySelect, TransactionTrait, sea_query::Expr,
};
use std::net::{Ipv4Addr, TcpListener};
use uuid::Uuid;

/// 网站和主服务用同一个内连接读取，单站和列表查询使用相同的关联规则。
fn sites() -> sea_orm::SelectTwoRequired<service::Entity, site::Entity> {
    service::Entity::find()
        .filter(service::Column::ServiceKey.eq(MAIN_SERVICE))
        .find_both_related(site::Entity)
}

/// 初始化运行注册表只需要已登记的网站 ID。
pub async fn ids(db: &DatabaseConnection) -> Result<Vec<String>> {
    Ok(site::Entity::find()
        .select_only()
        .column(site::Column::Id)
        .into_tuple()
        .all(db)
        .await?)
}

/// 最近使用排在前面，未打开过的网站按添加时间排序。
pub async fn list(db: &DatabaseConnection) -> Result<Vec<Site>> {
    let rows = sites()
        .order_by_desc(site::Column::LastOpenedAt)
        .order_by_desc(site::Column::CreatedAt)
        .order_by_asc(site::Column::Id)
        .all(db)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(main, row)| Site::from_models(row, main))
        .collect())
}

/// 按网站 ID 解析主服务，运行时无需知道数据库字段布局。
async fn main_service(db: &impl ConnectionTrait, id: &str) -> Result<service::Model> {
    service::Entity::find_by_id((id.to_owned(), MAIN_SERVICE.to_owned()))
        .one(db)
        .await?
        .ok_or(MISSING)
}

/// 自动分配时排除其他网站的保留端口。用户指定的端口在启动时才检查系统占用。
fn assign_port(preferred: Option<u16>, reserved: &[service::Model]) -> Result<u16> {
    let available = |port| port != 0 && !reserved.iter().any(|item| item.port == i32::from(port));
    if let Some(port) = preferred {
        return available(port).then_some(port).ok_or(PORT_BUSY);
    }
    for _ in 0..16 {
        let socket = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|_| PORT_BUSY)?;
        let port = socket.local_addr().map_err(|_| PORT_BUSY)?.port();
        if available(port) {
            return Ok(port);
        }
    }
    Err(PORT_BUSY)
}

/// 查询配置用于打开、运行和编辑。
pub async fn get(db: &impl ConnectionTrait, id: &str) -> Result<Site> {
    let (main, row) = sites()
        .filter(site::Column::Id.eq(id))
        .one(db)
        .await?
        .ok_or(MISSING)?;
    Ok(Site::from_models(row, main))
}

/// 路径按磁盘实际名称规范化，文件和目录指向同一入口时共享唯一键。
async fn existing(db: &impl ConnectionTrait, project: &Project) -> Result<Option<site::Model>> {
    Ok(site::Entity::find()
        .filter(site::Column::RootPath.eq(project.root.to_string_lossy().into_owned()))
        .filter(site::Column::Entry.eq(&project.entry))
        .one(db)
        .await?)
}

/// 唯一约束和单连接事务使桌面及 MCP 的并发导入只产生一份登记。重复导入保留原范围与配置。
pub async fn import(db: &DatabaseConnection, input: Import) -> Result<ImportResult> {
    let detected = project::inspect(input.path, input.entry).await?;
    let txn = db.begin().await?;
    if let Some(row) = existing(&txn, &detected).await? {
        let main = main_service(&txn, &row.id).await?;
        txn.commit().await?;
        return Ok(ImportResult {
            site: Site::from_models(row, main),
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
    let port = assign_port(input.port, &service::Entity::find().all(&txn).await?)?;
    let id = format!("site_{}", Uuid::new_v4().simple());
    let now = Utc::now().timestamp_millis();
    let name = input
        .name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .unwrap_or(&detected.name);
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
        port: port.into(),
        serve_scope: detected.scope.as_str().into(),
    };
    site::Entity::insert(row.clone().into_active_model())
        .exec(&txn)
        .await?;
    service::Entity::insert(main.clone().into_active_model())
        .exec(&txn)
        .await?;
    txn.commit().await?;
    Ok(ImportResult {
        site: Site::from_models(row, main),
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
    if project.is_some() || draft.port.is_some() {
        let mut main = main_service(&txn, &draft.id).await?.into_active_model();
        if let Some(port) = draft.port {
            let reserved = service::Entity::find()
                .filter(service::Column::SiteId.ne(&draft.id))
                .all(&txn)
                .await?;
            main.port = Set(assign_port(Some(port), &reserved)?.into());
        }
        if let Some(project) = project {
            if existing(&txn, &project)
                .await?
                .is_some_and(|other| other.id != draft.id)
            {
                return Err(Issue::new("SITE_EXISTS", "此入口已登记，请选择其他项目。"));
            }
            row.root_path = Set(project.root.to_string_lossy().into_owned());
            row.entry = Set(project.entry);
            main.serve_scope = Set(project.scope.as_str().into());
        }
        service::Entity::update(main).exec(&txn).await?;
    }
    site::Entity::update(row).exec(&txn).await?;
    txn.commit().await?;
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
