//! A server address is a Cloudflare Tunnel when it is a host name whose addresses all sit in
//! Cloudflare's published ranges (https://www.cloudflare.com/ips/): Cloudflare's proxy does not
//! pass Minecraft's port, so such a name can't be a direct server.
use std::collections::HashMap;
use std::net::{IpAddr, ToSocketAddrs};
use std::sync::Mutex;

const V4: &[(u32, u8)] = &[
    (0xADF5_3000, 20), // 173.245.48.0/20
    (0x6715_F400, 22), // 103.21.244.0/22
    (0x6716_C800, 22), // 103.22.200.0/22
    (0x671F_0400, 22), // 103.31.4.0/22
    (0x8D65_4000, 18), // 141.101.64.0/18
    (0x6CA2_C000, 18), // 108.162.192.0/18
    (0xBE5D_F000, 20), // 190.93.240.0/20
    (0xBC72_6000, 20), // 188.114.96.0/20
    (0xC5EA_F000, 22), // 197.234.240.0/22
    (0xC629_8000, 17), // 198.41.128.0/17
    (0xA29E_0000, 15), // 162.158.0.0/15
    (0x6810_0000, 13), // 104.16.0.0/13
    (0x6818_0000, 14), // 104.24.0.0/14
    (0xAC40_0000, 13), // 172.64.0.0/13
    (0x8300_4800, 22), // 131.0.72.0/22
];

const V6: &[(u128, u8)] = &[
    (0x2400_cb00 << 96, 32),
    (0x2606_4700 << 96, 32),
    (0x2803_f800 << 96, 32),
    (0x2405_b500 << 96, 32),
    (0x2405_8100 << 96, 32),
    (0x2a06_98c0 << 96, 29),
    (0x2c0f_f248 << 96, 32),
];

pub fn is_cloudflare(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let a = u32::from(v4);
            V4.iter()
                .any(|&(net, bits)| a >> (32 - bits) == net >> (32 - bits))
        }
        IpAddr::V6(v6) => {
            let a = u128::from(v6);
            V6.iter()
                .any(|&(net, bits)| a >> (128 - bits) == net >> (128 - bits))
        }
    }
}

static VERDICTS: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);

pub fn is_tunnel(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || host == "localhost" || host.parse::<IpAddr>().is_ok() {
        return false;
    }
    if let Some(&known) = VERDICTS
        .lock()
        .unwrap()
        .get_or_insert_with(HashMap::new)
        .get(&host)
    {
        return known;
    }
    let verdict = match (host.as_str(), 443).to_socket_addrs() {
        Ok(addrs) => {
            let ips: Vec<IpAddr> = addrs.map(|a| a.ip()).collect();
            !ips.is_empty() && ips.iter().all(|&ip| is_cloudflare(ip))
        }
        Err(_) => return false, // unknown host: not cached; the game reports it
    };
    VERDICTS
        .lock()
        .unwrap()
        .get_or_insert_with(HashMap::new)
        .insert(host, verdict);
    verdict
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranges() {
        assert!(is_cloudflare("104.21.85.180".parse().unwrap()));
        assert!(is_cloudflare("172.67.208.224".parse().unwrap()));
        assert!(is_cloudflare("2606:4700::6810:55b4".parse().unwrap()));
        assert!(!is_cloudflare("8.8.8.8".parse().unwrap()));
        assert!(!is_cloudflare("127.0.0.1".parse().unwrap()));
        assert!(!is_tunnel("localhost") && !is_tunnel("1.2.3.4"));
    }
}
