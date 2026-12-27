//! 分类管理。外键负责在删除分类时保留已登记的网站。

use super::{Category, CategoryDraft};
use crate::{
    db::entity::category,
    error::{Issue, Result},
};
use chrono::Utc;
use sea_orm::{
    ActiveValue::Set, ConnectionTrait, DatabaseConnection, EntityTrait, QueryOrder,
    TransactionTrait,
};
use uuid::Uuid;

/// 分类已被移除或名称无效时提示用户重新选择。
const INVALID: Issue = Issue::new("INVALID_CATEGORY", "请输入分类名称或选择现有分类。");

/// 按用户顺序返回分类，未分类由空外键表达。
pub async fn list(db: &impl ConnectionTrait) -> Result<Vec<Category>> {
    Ok(category::Entity::find()
        .order_by_asc(category::Column::SortOrder)
        .order_by_asc(category::Column::Id)
        .all(db)
        .await?
        .into_iter()
        .map(Into::into)
        .collect())
}

/// 内置标识和自定义分类共用外键规则。
pub async fn resolve(db: &impl ConnectionTrait, key: Option<&str>) -> Result<Option<String>> {
    match key {
        None | Some("other") => Ok(None),
        Some(id) => category::Entity::find_by_id(id.to_owned())
            .one(db)
            .await?
            .map(|row| Some(row.id))
            .ok_or(INVALID),
    }
}

/// 更新时保留内置分类身份、创建时间与显示位置。
pub async fn save(db: &DatabaseConnection, draft: CategoryDraft) -> Result<()> {
    let name = draft.name.trim();
    if name.is_empty() {
        return Err(INVALID);
    }
    let txn = db.begin().await?;
    let now = Utc::now().timestamp_millis();
    let mut model = category::ActiveModel {
        name: Set(Some(name.into())),
        icon: Set(draft.icon),
        color: Set(draft.color),
        updated_at: Set(now),
        ..Default::default()
    };
    if let Some(id) = draft.id {
        model.id = Set(id);
        category::Entity::update(model).exec(&txn).await?;
    } else {
        let last = category::Entity::find()
            .order_by_desc(category::Column::SortOrder)
            .one(&txn)
            .await?;
        model.id = Set(format!("cat_{}", Uuid::new_v4().simple()));
        model.created_at = Set(now);
        model.sort_order = Set(last.map_or(0, |item| item.sort_order + 1));
        category::Entity::insert(model).exec(&txn).await?;
    }
    txn.commit().await?;
    Ok(())
}

/// 一次提交整个顺序，防止拖动中断后出现部分写入。
pub async fn reorder(db: &DatabaseConnection, ids: Vec<String>) -> Result<()> {
    let txn = db.begin().await?;
    for (index, id) in ids.into_iter().enumerate() {
        category::Entity::update(category::ActiveModel {
            id: Set(id),
            sort_order: Set(index as i32),
            ..Default::default()
        })
        .exec(&txn)
        .await?;
    }
    txn.commit().await?;
    Ok(())
}

/// 删除后关联网站自动归入未分类。
pub async fn remove(db: &DatabaseConnection, id: String) -> Result<()> {
    category::Entity::delete_by_id(id).exec(db).await?;
    Ok(())
}
