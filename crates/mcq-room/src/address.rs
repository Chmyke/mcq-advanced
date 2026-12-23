//! The addresses of this computer that other devices of the network can reach.

use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs, UdpSocket};

/// The likeliest address first: the one this computer uses to go out; then those its name gives.
/// Empty when it is on no network.
pub fn addresses() -> Vec<Ipv4Addr> {
    let mut found: Vec<Ipv4Addr> = outgoing().into_iter().collect();
    let name = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_default();
    if !name.is_empty() {
        for address in (name.as_str(), 0).to_socket_addrs().into_iter().flatten() {
            if let IpAddr::V4(ip) = address.ip()
                && !found.contains(&ip)
            {
                found.push(ip);
            }
        }
    }
    found.retain(|ip| !ip.is_loopback() && !ip.is_link_local() && !ip.is_unspecified());
    found
}

/// Connecting a UDP socket sends nothing: it only asks the system which address it would use.
/// 192.0.2.1 belongs to no one (RFC 5737).
fn outgoing() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    socket.connect(("192.0.2.1", 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) => Some(ip),
        IpAddr::V6(_) => None,
    }
}
