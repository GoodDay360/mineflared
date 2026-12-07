use std::net::{IpAddr, SocketAddr};

pub struct Bridge {
    address: SocketAddr,
}

impl Bridge {
    pub fn local_addr(&self) -> SocketAddr {
        self.address
    }
}

pub fn serve(_host: String, _ip: IpAddr, _port: u16) -> Result<Bridge, String> {
    Err("tunnel bridge is only available in native builds".into())
}
