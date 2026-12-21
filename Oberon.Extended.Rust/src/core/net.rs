//! Local network helpers.

use std::net::{IpAddr, Ipv4Addr};

/// All IPv4 addresses that can be shown to the user as "enter this on your Xbox".
pub fn local_ipv4_addresses() -> Vec<Ipv4Addr> {
    let mut list: Vec<Ipv4Addr> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|i| match i.ip() {
            IpAddr::V4(v4) if !i.is_loopback() && !v4.is_link_local() && !v4.is_unspecified() => {
                Some(v4)
            }
            _ => None,
        })
        .collect();
    list.sort_by_key(|a| (a.is_private().eq(&false), *a));
    list.dedup();
    list
}

/// Best guess of the LAN address to type on the Xbox.
pub fn primary_ipv4() -> Ipv4Addr {
    local_ipv4_addresses()
        .into_iter()
        .next()
        .unwrap_or(Ipv4Addr::LOCALHOST)
}

pub fn machine_name() -> String {
    gethostname::gethostname()
        .to_string_lossy()
        .trim()
        .to_string()
}
