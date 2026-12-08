//! `config/mineflared.txt` in the game folder: `HOST [PORT]` or `HOST IP [PORT]`,
//! with an optional `# active: HOST` line. A port of 0 means choose an available port.
use std::net::{IpAddr, Ipv4Addr};
use std::path::Path;

const FILE: &str = "config/mineflared.txt";
const TEMPLATE: &str = "\
# Mineflared: saved Cloudflare Tunnel hostnames.
# Format: HOST [PORT] or HOST IP [PORT]; leave PORT out to choose a free port.
# Only the hostname marked active is linked at a time.
# Example:
# mc.example.com
# play.example.net 25580
# play.example.net 192.168.1.20 25580
";

pub const DEFAULT_BIND_IP: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tunnel {
    pub host: String,
    pub bind_ip: IpAddr,
    pub port: u16,
}

pub struct TunnelConfig {
    pub hosts: Vec<Tunnel>,
    pub active_host: Option<String>,
}

pub fn load() -> TunnelConfig {
    let path = Path::new(FILE);
    match std::fs::read_to_string(path) {
        Ok(text) => parse_config(&text),
        Err(_) => {
            let _ = std::fs::create_dir_all("config");
            let _ = std::fs::write(path, TEMPLATE);
            parse_config(TEMPLATE)
        }
    }
}

pub fn parse_config(text: &str) -> TunnelConfig {
    let hosts = parse(text);
    let has_active_marker = text
        .lines()
        .any(|line| line.trim_start().starts_with("# active:"));
    let configured_active = text.lines().find_map(|line| {
        let host = line.trim().strip_prefix("# active:")?.trim();
        host_from_server_address(host)
    });
    let active_host = if has_active_marker {
        configured_active.filter(|active| hosts.iter().any(|tunnel| &tunnel.host == active))
    } else {
        hosts.first().map(|tunnel| tunnel.host.clone())
    };
    TunnelConfig { hosts, active_host }
}

pub fn parse(text: &str) -> Vec<Tunnel> {
    text.lines()
        .map(|line| line.split('#').next().unwrap_or_default().trim())
        .filter(|line| !line.is_empty())
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let host = words.next()?.trim_end_matches('.').to_ascii_lowercase();
            let second = words.next();
            let third = words.next();
            let (bind_ip, port) = match (second, third) {
                (None, None) => (DEFAULT_BIND_IP, 0),
                (Some(port), None) => match port.parse::<u16>() {
                    Ok(port) => (DEFAULT_BIND_IP, port),
                    Err(_) => (port.parse().ok()?, 0),
                },
                (Some(ip), Some(port)) => (ip.parse().ok()?, port.parse().ok()?),
                (None, Some(_)) => return None,
            };
            Some(Tunnel {
                host,
                bind_ip,
                port,
            })
        })
        .collect()
}

pub fn host_from_server_address(address: &str) -> Option<String> {
    let address = address.trim();
    let address = ["https://", "http://"]
        .into_iter()
        .find_map(|scheme| {
            address
                .get(..scheme.len())
                .filter(|prefix| prefix.eq_ignore_ascii_case(scheme))
                .map(|_| &address[scheme.len()..])
        })
        .unwrap_or(address)
        .split('/')
        .next()?;
    let host = if let Some(address) = address.strip_prefix('[') {
        address.split(']').next()?
    } else {
        address.split(':').next()?
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    (!host.is_empty()
        && host.contains('.')
        && !host.parse::<std::net::IpAddr>().is_ok()
        && !host.chars().any(char::is_whitespace))
    .then_some(host)
}

pub fn add_host(host: &str) -> Result<Tunnel, String> {
    let host = host_from_server_address(host).ok_or("enter a tunnel hostname")?;
    let path = Path::new(FILE);
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => TEMPLATE.to_owned(),
        Err(error) => return Err(format!("can't read {}: {error}", path.display())),
    };
    let existing = parse(&text);
    if let Some(tunnel) = existing.iter().find(|tunnel| tunnel.host == host) {
        return Ok(tunnel.clone());
    }

    std::fs::create_dir_all(path.parent().unwrap_or_else(|| Path::new(".")))
        .map_err(|error| format!("can't create config directory: {error}"))?;
    let mut updated = text;
    if !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&format!("{host}\n"));
    std::fs::write(path, updated)
        .map_err(|error| format!("can't update {}: {error}", path.display()))?;
    Ok(Tunnel {
        host,
        bind_ip: DEFAULT_BIND_IP,
        port: 0,
    })
}

pub fn set_active(host: &str, bind_ip: IpAddr, port: u16) -> Result<(), String> {
    let host = host_from_server_address(host).ok_or("invalid tunnel hostname")?;
    let path = Path::new(FILE);
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => TEMPLATE.to_owned(),
        Err(error) => return Err(format!("can't read {}: {error}", path.display())),
    };
    let text = with_active(&text, &host, bind_ip, port)?;
    std::fs::write(path, text).map_err(|error| format!("can't update {}: {error}", path.display()))
}

fn with_active(text: &str, host: &str, bind_ip: IpAddr, port: u16) -> Result<String, String> {
    let mut updated = String::new();
    let mut found = false;
    for line in text.lines() {
        if line.trim_start().starts_with("# active:") {
            continue;
        }
        let configured_host = line
            .split('#')
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .next()
            .and_then(host_from_server_address);
        if configured_host.as_deref() == Some(host) {
            updated.push_str(&format_tunnel(host, bind_ip, port));
            found = true;
        } else {
            updated.push_str(line);
        }
        updated.push('\n');
    }
    if !found {
        return Err("save the hostname before linking it".into());
    }
    updated.push_str(&format!("# active: {host}\n"));
    Ok(updated)
}

fn format_tunnel(host: &str, bind_ip: IpAddr, port: u16) -> String {
    if bind_ip == DEFAULT_BIND_IP {
        if port == 0 {
            host.to_owned()
        } else {
            format!("{host} {port}")
        }
    } else if port == 0 {
        format!("{host} {bind_ip}")
    } else {
        format!("{host} {bind_ip} {port}")
    }
}

pub fn remove_host(host: &str) -> Result<(), String> {
    let host = host_from_server_address(host).ok_or("invalid tunnel hostname")?;
    let path = Path::new(FILE);
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("can't read {}: {error}", path.display())),
    };
    let updated = without_host(&text, &host);
    std::fs::write(path, updated)
        .map_err(|error| format!("can't update {}: {error}", path.display()))
}

fn without_host(text: &str, host: &str) -> String {
    let has_active_marker = text
        .lines()
        .any(|line| line.trim_start().starts_with("# active:"));
    let active_to_remove = if has_active_marker {
        text.lines().find_map(|line| {
            line.trim()
                .strip_prefix("# active:")
                .and_then(host_from_server_address)
        })
    } else {
        parse(text).first().map(|tunnel| tunnel.host.clone())
    };
    let mut updated = String::new();
    for line in text.lines() {
        let content = line.split('#').next().unwrap_or_default().trim();
        let configured_host = content
            .split_whitespace()
            .next()
            .and_then(host_from_server_address);
        let active_host = line
            .trim()
            .strip_prefix("# active:")
            .and_then(host_from_server_address);
        if active_host.as_deref() == Some(host) {
            updated.push_str("# active: none\n");
        } else if configured_host.as_deref() != Some(host) {
            updated.push_str(line);
            updated.push('\n');
        }
    }
    if !has_active_marker && active_to_remove.as_deref() == Some(host) {
        updated.push_str("# active: none\n");
    }
    updated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        let t = parse("# c\nMC.Rimora.Space.\n\nplay.example.net 25580 # mine\nbad 99999\n");
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].host, "mc.rimora.space");
        assert_eq!(t[0].bind_ip, DEFAULT_BIND_IP);
        assert_eq!(t[0].port, 0);
        assert_eq!((t[1].host.as_str(), t[1].port), ("play.example.net", 25580));
    }

    #[test]
    fn custom_bind_ip_and_port_parse_and_persist() {
        let parsed = parse("mc.example.com 192.168.1.20 25580\n");
        assert_eq!(parsed[0].bind_ip, "192.168.1.20".parse::<IpAddr>().unwrap());
        assert_eq!(parsed[0].port, 25580);

        let updated = with_active(
            "mc.example.com\nplay.example.net 25572\n",
            "mc.example.com",
            parsed[0].bind_ip,
            parsed[0].port,
        )
        .unwrap();
        let config = parse_config(&updated);
        assert_eq!(config.hosts[0], parsed[0]);
        assert_eq!(config.active_host.as_deref(), Some("mc.example.com"));
    }

    #[test]
    fn server_address_normalizes_tunnel_hostnames() {
        assert_eq!(
            host_from_server_address("HTTPS://Mc.Rimora.Space.:25565"),
            Some("mc.rimora.space".into())
        );
        assert_eq!(host_from_server_address("127.0.0.1:25671"), None);
    }

    #[test]
    fn config_keeps_saved_hosts_but_only_links_one() {
        let config = parse_config(
            "mc.example.com 25571\nplay.example.net 25572\n# active: PLAY.EXAMPLE.NET\n",
        );
        assert_eq!(config.hosts.len(), 2);
        assert_eq!(config.active_host.as_deref(), Some("play.example.net"));
    }

    #[test]
    fn selecting_a_hostname_replaces_the_previous_active_link() {
        let updated = with_active(
            "mc.example.com 25571\nplay.example.net 25572\n# active: mc.example.com\n",
            "play.example.net",
            DEFAULT_BIND_IP,
            25572,
        )
        .unwrap();
        let config = parse_config(&updated);
        assert_eq!(config.hosts.len(), 2);
        assert_eq!(config.active_host.as_deref(), Some("play.example.net"));
        assert_eq!(updated.matches("# active:").count(), 1);
    }

    #[test]
    fn deleting_hostname_removes_its_row_and_active_selection() {
        let updated = without_host(
            "mc.example.com 25571\nplay.example.net 25572\n# active: mc.example.com\n",
            "mc.example.com",
        );
        let config = parse_config(&updated);
        assert_eq!(config.hosts.len(), 1);
        assert_eq!(config.hosts[0].host, "play.example.net");
        assert_eq!(config.active_host, None);
    }

    #[test]
    fn deleting_an_inactive_hostname_keeps_the_current_link() {
        let updated = without_host(
            "mc.example.com 25571\nplay.example.net 25572\n# active: mc.example.com\n",
            "play.example.net",
        );
        let config = parse_config(&updated);
        assert_eq!(config.hosts.len(), 1);
        assert_eq!(config.active_host.as_deref(), Some("mc.example.com"));
    }
}
