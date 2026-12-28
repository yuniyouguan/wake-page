//! 限定单站点允许访问的主机、资源和统计范围。

use crate::{
    catalog::Site,
    changes::{Change, Signals},
    project, statistics,
};
use axum::{
    Router,
    body::Body,
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header, uri::Authority},
    response::{IntoResponse, Response},
    routing::get,
};
use percent_encoding::percent_decode_str;
use std::net::Ipv4Addr;
use std::{path::PathBuf, sync::Arc};
use tokio::sync::mpsc;
use tower_http::services::ServeFile;

/// 每个服务的只读内容边界，不向页面提供文件系统或原生命令。
struct Root {
    /// 启动前已重新校验的站点配置。
    site: Site,
    /// 统计缓冲，流量突增时不阻塞网页响应。
    visits: mpsc::Sender<statistics::Visit>,
    /// 仅升级当天可能有旧统计，跨日后自动使用稳定分组。
    legacy_day: Option<String>,
    /// 统计溢出时通知客户端。
    changes: Signals,
}

pub(super) fn router(
    site: &Site,
    visits: mpsc::Sender<statistics::Visit>,
    legacy_day: Option<String>,
    changes: Signals,
) -> Router {
    Router::new()
        .fallback(get(serve))
        .with_state(Arc::new(Root {
            site: site.clone(),
            visits,
            legacy_day,
            changes,
        }))
}

/// 仅服务本机明确选定的资源，拒绝隐藏目录、其他主机名和单文件旁的文件。
async fn serve(State(root): State<Arc<Root>>, req: Request) -> Response {
    let site = &root.site;
    // HTTP 默认端口可省略，按解析后的主机和端口匹配，不为每个请求拼接两份地址。
    let local = req
        .headers()
        .get(header::HOST)
        .and_then(|value| Authority::try_from(value.as_bytes()).ok())
        .is_some_and(|host| {
            let port_matches = host.port_u16().unwrap_or(80) == site.service.port;
            let local_name =
                host.host() == "127.0.0.1" || host.host().eq_ignore_ascii_case("localhost");
            let lan_address = site.service.allow_lan && host.host().parse::<Ipv4Addr>().is_ok();
            port_matches && (local_name || lan_address)
        });
    if !local {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Ok(decoded) = percent_decode_str(&req.uri().path()[1..]).decode_utf8() else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    if decoded.contains('\\') || decoded.starts_with('/') {
        return StatusCode::NOT_FOUND.into_response();
    }
    let relative = if decoded.is_empty() {
        site.entry.clone()
    } else if decoded.ends_with('/') {
        format!("{decoded}index.html")
    } else {
        decoded.into_owned()
    };
    if (site.service.scope != project::Scope::Directory && relative != site.entry)
        || relative.eq_ignore_ascii_case("wakepage.json")
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    let path = PathBuf::from(&site.folder);
    let Ok(Some(file)) =
        tokio::task::spawn_blocking(move || project::resource(&path, &relative)).await
    else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let visit = file
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("html") || ext.eq_ignore_ascii_case("htm"))
        .then(|| {
            statistics::visit(
                req.method(),
                req.headers(),
                &site.id,
                root.legacy_day.as_deref(),
            )
        })
        .flatten();
    let Ok(response) = ServeFile::new(file).try_call(req).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mut response = response.map(Body::new);
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    if (response.status() == StatusCode::OK || response.status() == StatusCode::NOT_MODIFIED)
        && let Some(visit) = visit
        && root.visits.try_send(visit).is_err()
    {
        log::warn!("访问统计未能入队，部分访问未记录");
        root.changes.send(Change::StorageWarning);
    }
    response
}
