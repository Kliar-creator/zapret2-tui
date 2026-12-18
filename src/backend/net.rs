//! DNS diagnostics and NetworkManager integration.

use std::net::UdpSocket;
use std::process::Command;
use std::time::Duration;

use crate::settings::DnsMode;

/// Send a raw DNS A query over UDP and return the number of answers.
/// Works without `dig`/`nslookup`, which may not be installed.
pub fn query_a(server: &str, name: &str, timeout: Duration) -> Result<usize, String> {
    let mut packet = Vec::with_capacity(64);
    let id: u16 = 0x5a17;
    packet.extend_from_slice(&id.to_be_bytes());
    packet.extend_from_slice(&0x0100u16.to_be_bytes()); // recursion desired
    packet.extend_from_slice(&1u16.to_be_bytes()); // qdcount
    packet.extend_from_slice(&0u16.to_be_bytes()); // ancount
    packet.extend_from_slice(&0u16.to_be_bytes()); // nscount
    packet.extend_from_slice(&0u16.to_be_bytes()); // arcount
    for label in name.trim_end_matches('.').split('.') {
        let bytes = label.as_bytes();
        if bytes.is_empty() || bytes.len() > 63 {
            return Err("invalid domain".into());
        }
        packet.push(bytes.len() as u8);
        packet.extend_from_slice(bytes);
    }
    packet.push(0);
    packet.extend_from_slice(&1u16.to_be_bytes()); // A
    packet.extend_from_slice(&1u16.to_be_bytes()); // IN

    let bind = if server.contains(':') {
        "[::]:0"
    } else {
        "0.0.0.0:0"
    };
    let socket = UdpSocket::bind(bind).map_err(|e| e.to_string())?;
    socket
        .set_read_timeout(Some(timeout))
        .map_err(|e| e.to_string())?;
    let target = if server.contains(':') {
        format!("[{server}]:53")
    } else {
        format!("{server}:53")
    };
    socket.send_to(&packet, target).map_err(|e| e.to_string())?;

    let mut buf = [0u8; 2048];
    let (n, _) = socket.recv_from(&mut buf).map_err(|e| e.to_string())?;
    if n < 12 {
        return Err("short response".into());
    }
    let flags = u16::from_be_bytes([buf[2], buf[3]]);
    let answers = u16::from_be_bytes([buf[6], buf[7]]) as usize;
    let rcode = flags & 0x000f;
    if rcode != 0 {
        return Err(format!("rcode {rcode}"));
    }
    Ok(answers)
}

/// Check all built-in DNS providers; used by the settings screen.
pub fn probe_providers(name: &str) -> Vec<(String, Result<usize, String>)> {
    let mut out = Vec::new();
    for (label, mode) in [
        ("System", DnsMode::System),
        ("Quad9", DnsMode::Quad9),
        ("Cloudflare", DnsMode::Cloudflare),
        ("Google", DnsMode::Google),
    ] {
        let Some(server) = dns_server(mode) else {
            continue;
        };
        let result = query_a(&server, name, Duration::from_millis(1800));
        out.push((format!("{label} ({server})"), result));
    }
    out
}

fn dns_server(mode: DnsMode) -> Option<String> {
    if let Some(servers) = mode.servers() {
        return servers.first().map(|s| s.to_string());
    }
    let text = std::fs::read_to_string("/etc/resolv.conf").ok()?;
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("nameserver ") {
            let server = rest.split_whitespace().next()?;
            if !server.is_empty() {
                return Some(server.to_string());
            }
        }
    }
    None
}

/// Active NetworkManager connection suitable for DNS changes.
pub fn active_connection() -> Option<String> {
    let out = Command::new("nmcli")
        .args(["-t", "-f", "NAME,TYPE", "connection", "show", "--active"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let mut parts = line.rsplitn(2, ':');
        let ty = parts.next().unwrap_or("");
        let name = parts.next().unwrap_or("").replace("\\:", ":");
        if ty == "802-3-ethernet" || ty == "802-11-wireless" {
            return Some(name);
        }
    }
    None
}

/// Shell command that applies the DNS choice via NetworkManager.
pub fn apply_dns_command(mode: DnsMode) -> Result<String, String> {
    let Some(conn) = active_connection() else {
        return Err(if crate::i18n::is_en() {
            "NetworkManager connection not found; set DNS manually (nmcli or your network applet)"
                .into()
        } else {
            "активное соединение NetworkManager не найдено; задайте DNS вручную (nmcli или апплет сети)".into()
        });
    };
    let conn = shell_quote(&conn);
    let cmd = match mode.servers() {
        Some(servers) => format!(
            "nmcli connection modify {conn} ipv4.dns \"{}\" ipv4.ignore-auto-dns yes && nmcli connection up {conn}",
            servers.join(" ")
        ),
        None => format!(
            "nmcli connection modify {conn} ipv4.dns \"\" ipv4.ignore-auto-dns no && nmcli connection up {conn}"
        ),
    };
    Ok(cmd)
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}
