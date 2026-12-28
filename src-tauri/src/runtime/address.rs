//! 运行时访问地址。监听范围与展示给浏览器的主机名在这里保持同一份约定。

use crate::catalog::Site;
use std::net::{Ipv4Addr, UdpSocket};

/// 允许网站使用的局域网 IPv4 范围，避免把公网或 VPN 地址当作局域网地址。
pub(crate) fn is_lan_ipv4(ip: Ipv4Addr) -> bool {
    ip.is_private() || ip.is_link_local()
}

/// 绑定局域网时选择系统默认路由对应的 IPv4。UDP connect 只解析本地路由，不发送数据。
fn host(allow_lan: bool) -> String {
    if !allow_lan {
        return "localhost".into();
    }
    let socket = match UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) {
        Ok(socket) => socket,
        Err(error) => {
            log::warn!("无法解析局域网访问地址，绑定 UDP 探测套接字失败: {error}");
            return Ipv4Addr::LOCALHOST.to_string();
        }
    };
    if let Err(error) = socket.connect((Ipv4Addr::new(8, 8, 8, 8), 80)) {
        log::warn!("无法解析局域网访问地址，默认路由不可用: {error}");
        return Ipv4Addr::LOCALHOST.to_string();
    }
    match socket.local_addr().ok().map(|address| address.ip()) {
        Some(std::net::IpAddr::V4(ip)) if is_lan_ipv4(ip) => ip.to_string(),
        _ => {
            log::warn!("无法解析局域网访问地址，默认路由不是 RFC1918 或链路本地 IPv4");
            Ipv4Addr::LOCALHOST.to_string()
        }
    }
}

/// 运行时、浏览器、封面和 MCP 返回同一条可访问地址。
pub(crate) fn site_url(site: &Site) -> String {
    let mut url = format!(
        "http://{}:{}/",
        host(site.service.allow_lan),
        site.service.port
    );
    if site.entry.contains('/') {
        let mut nested = url::Url::parse(&url).expect("运行地址");
        nested
            .path_segments_mut()
            .expect("运行路径")
            .extend(site.entry.split('/'));
        url = nested.to_string();
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_mode_keeps_localhost() {
        assert_eq!(host(false), "localhost");
    }

    #[test]
    fn lan_mode_returns_an_ipv4_or_loopback_fallback() {
        let value = host(true);
        assert!(value.parse::<Ipv4Addr>().is_ok());
    }

    #[test]
    fn only_private_and_link_local_ipv4_are_lan_addresses() {
        assert!(is_lan_ipv4(Ipv4Addr::new(10, 0, 0, 1)));
        assert!(is_lan_ipv4(Ipv4Addr::new(172, 16, 0, 1)));
        assert!(is_lan_ipv4(Ipv4Addr::new(192, 168, 1, 1)));
        assert!(is_lan_ipv4(Ipv4Addr::new(169, 254, 1, 1)));
        assert!(!is_lan_ipv4(Ipv4Addr::new(8, 8, 8, 8)));
    }
}
