//! 网站和服务统一关联查询。导入、编辑及列表使用相同的入口身份规则。

use super::{MAIN_SERVICE, Site};
use crate::{
    db::entity::{service, site},
    error::{MISSING, Result},
    project::Project,
};
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QueryOrder, QuerySelect};

/// 网站和主服务用同一个内连接读取，单站和列表查询使用相同的关联规则。
fn sites() -> sea_orm::SelectTwoRequired<service::Entity, site::Entity> {
    service::Entity::find()
        .filter(service::Column::ServiceKey.eq(MAIN_SERVICE))
        .find_both_related(site::Entity)
}

/// 初始化运行注册表只需要已登记的网站 ID。
pub async fn ids(db: &impl ConnectionTrait) -> Result<Vec<String>> {
    Ok(site::Entity::find()
        .select_only()
        .column(site::Column::Id)
        .into_tuple()
        .all(db)
        .await?)
}

/// 最近使用排在前面，未打开过的网站按添加时间排序。
pub async fn list(db: &impl ConnectionTrait) -> Result<Vec<Site>> {
    let rows = sites()
        .order_by_desc(site::Column::LastOpenedAt)
        .order_by_desc(site::Column::CreatedAt)
        .order_by_asc(site::Column::Id)
        .all(db)
        .await?;
    rows.into_iter()
        .map(|(main, row)| Site::from_models(row, main))
        .collect()
}

/// 查询配置用于打开、运行和编辑。
pub async fn get(db: &impl ConnectionTrait, id: &str) -> Result<Site> {
    let (main, row) = sites()
        .filter(site::Column::Id.eq(id))
        .one(db)
        .await?
        .ok_or(MISSING)?;
    Site::from_models(row, main)
}

/// 路径按磁盘实际名称规范化，文件和目录指向同一入口时共享唯一键。
pub(super) async fn existing(db: &impl ConnectionTrait, project: &Project) -> Result<Option<Site>> {
    sites()
        .filter(site::Column::RootPath.eq(project.root.to_string_lossy().into_owned()))
        .filter(site::Column::Entry.eq(&project.entry))
        .one(db)
        .await?
        .map(|(main, row)| Site::from_models(row, main))
        .transpose()
}
