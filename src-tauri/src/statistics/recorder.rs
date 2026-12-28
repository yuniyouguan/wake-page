//! 有积压时合并同一站点的访问。空闲时收到首条立即写入，关停时读完已接收的请求。

use super::Visit;
use crate::{
    changes::{Change, Signals},
    db::entity::traffic::{ActiveModel, Column, Entity},
    error::Result,
};
use sea_orm::{
    ActiveValue::Set,
    DatabaseConnection, EntityTrait,
    sea_query::{Expr, ExprTrait, OnConflict},
};
use std::collections::HashMap;
use tokio::sync::mpsc;

pub async fn record(
    db: DatabaseConnection,
    site_id: String,
    mut pending: mpsc::Receiver<Visit>,
    changes: Signals,
) {
    const BATCH: usize = 128;
    let mut buffer = Vec::with_capacity(BATCH);
    let mut counts = HashMap::new();
    while pending.recv_many(&mut buffer, BATCH).await != 0 {
        for visit in buffer.drain(..) {
            *counts.entry(visit).or_insert(0) += 1;
        }
        changes.recorded(Change::Traffic, save(&db, &site_id, &mut counts).await);
    }
}

/// 一个批次只执行一条 SQL。已有的访客只增加访问量，不重复计入访客数。
async fn save(
    db: &DatabaseConnection,
    site_id: &str,
    counts: &mut HashMap<Visit, i64>,
) -> Result<()> {
    let rows = counts.drain().map(|(visit, views)| ActiveModel {
        site_id: Set(site_id.to_owned()),
        day: Set(visit.day),
        visitor: Set(visit.key),
        views: Set(views),
    });
    let views = Expr::col((Entity, Column::Views)).add(Expr::col(("excluded", Column::Views)));
    Entity::insert_many(rows)
        .on_conflict(
            OnConflict::columns([Column::SiteId, Column::Day, Column::Visitor])
                .value(Column::Views, views)
                .to_owned(),
        )
        .exec_without_returning(db)
        .await?;
    Ok(())
}
