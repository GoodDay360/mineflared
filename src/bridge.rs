//! A local TCP listener that forwards each connection over an unauthenticated WebSocket.
use std::{
    io,
    net::{IpAddr, SocketAddr, TcpListener},
    sync::mpsc,
    thread::{self, JoinHandle},
    time::Duration,
};

use futures_util::{SinkExt, StreamExt};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    net::TcpStream,
    sync::oneshot,
};
use tokio_tungstenite::{
    WebSocketStream, connect_async_with_config,
    tungstenite::{
        Message,
        client::IntoClientRequest,
        http::{HeaderValue, header::HOST},
    },
};

const STARTUP_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

pub struct Bridge {
    address: SocketAddr,
    stop: Option<oneshot::Sender<()>>,
    worker: Option<JoinHandle<()>>,
}

impl Bridge {
    pub fn local_addr(&self) -> SocketAddr {
        self.address
    }

    fn shutdown(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(worker) = self.worker.take() {
            if worker.join().is_err() {
                eprintln!("mineflared: bridge worker panicked while stopping");
            }
        }
    }
}

impl Drop for Bridge {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Starts a local listener on the selected address. Port 0 requests an available port.
pub fn serve(host: String, ip: IpAddr, port: u16) -> Result<Bridge, String> {
    let listener = TcpListener::bind(SocketAddr::new(ip, port))
        .map_err(|error| format!("can't listen on {ip}:{port}: {error}"))?;
    set_nonblocking(&listener)
        .map_err(|error| format!("can't configure the local listener: {error}"))?;
    let address = listener
        .local_addr()
        .map_err(|error| format!("can't get the selected local address: {error}"))?;

    let (stop, stop_rx) = oneshot::channel();
    let (startup_tx, startup_rx) = mpsc::sync_channel(1);
    let worker = thread::Builder::new()
        .name("mineflared-access-bridge".into())
        .spawn(move || {
            let result = run_listener(host, listener, stop_rx, startup_tx);
            if let Err(error) = result {
                eprintln!("mineflared: bridge stopped: {error}");
            }
        })
        .map_err(|error| format!("couldn't start bridge worker: {error}"))?;

    let bridge = Bridge {
        address,
        stop: Some(stop),
        worker: Some(worker),
    };

    match startup_rx.recv_timeout(STARTUP_TIMEOUT) {
        Ok(Ok(())) => Ok(bridge),
        Ok(Err(error)) => Err(error),
        Err(mpsc::RecvTimeoutError::Timeout) => {
            Err("bridge did not start within 10 seconds".into())
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            Err("bridge worker stopped before startup completed".into())
        }
    }
}

#[cfg(unix)]
fn set_nonblocking(listener: &TcpListener) -> io::Result<()> {
    rustix::fs::fcntl_setfl(listener, rustix::fs::OFlags::NONBLOCK).map_err(Into::into)
}

#[cfg(not(unix))]
fn set_nonblocking(listener: &TcpListener) -> io::Result<()> {
    listener.set_nonblocking(true)
}

fn run_listener(
    host: String,
    listener: TcpListener,
    stop: oneshot::Receiver<()>,
    startup: mpsc::SyncSender<Result<(), String>>,
) -> Result<(), String> {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            let message = format!("couldn't create bridge runtime: {error}");
            let _ = startup.send(Err(message.clone()));
            return Err(message);
        }
    };

    runtime.block_on(async move {
        let listener = match tokio::net::TcpListener::from_std(listener) {
            Ok(listener) => listener,
            Err(error) => {
                let message = format!("couldn't start the local TCP listener: {error}");
                let _ = startup.send(Err(message.clone()));
                return Err(message);
            }
        };
        let address = listener
            .local_addr()
            .map_err(|error| format!("couldn't get local listener address: {error}"))?;
        let _ = startup.send(Ok(()));
        eprintln!("mineflared: listening on {address}");

        tokio::pin!(stop);
        loop {
            tokio::select! {
                _ = &mut stop => return Ok(()),
                incoming = listener.accept() => match incoming {
                    Ok((stream, _peer)) => {
                        let host = host.clone();
                        tokio::spawn(async move {
                            if let Err(error) = proxy_connection(stream, host).await {
                                eprintln!("mineflared: tunnel connection failed: {error}");
                            }
                        });
                    }
                    Err(error) => return Err(format!("couldn't accept local connection: {error}")),
                }
            }
        }
    })
}

async fn proxy_connection(local: tokio::net::TcpStream, host: String) -> Result<(), String> {
    let url = format!("wss://{host}/");
    let mut request = url
        .into_client_request()
        .map_err(|error| format!("invalid tunnel hostname {host}: {error}"))?;
    request.headers_mut().insert(
        HOST,
        HeaderValue::from_str(&host)
            .map_err(|error| format!("invalid tunnel hostname {host}: {error}"))?,
    );

    // Minecraft sends many small packets; Nagle's algorithm would hold them back waiting for ACKs.
    let _ = local.set_nodelay(true);
    let (websocket, _) = tokio::time::timeout(
        CONNECT_TIMEOUT,
        connect_async_with_config(request, None, true),
    )
        .await
        .map_err(|_| format!("timed out connecting to {host}"))?
        .map_err(|error| describe_connection_error(&host, error))?;
    forward_stream(local, websocket).await
}

fn describe_connection_error(host: &str, error: tokio_tungstenite::tungstenite::Error) -> String {
    use tokio_tungstenite::tungstenite::Error;

    match error {
        Error::Http(response) if response.status().is_redirection() => format!(
            "{host} requires Cloudflare Access authentication; this bridge does not log in or send credentials"
        ),
        error => {
            format!("couldn't connect to {host} without Cloudflare Access credentials: {error}")
        }
    }
}

async fn forward_stream<S>(local: TcpStream, websocket: WebSocketStream<S>) -> Result<(), String>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let (mut ws_write, mut ws_read) = websocket.split();
    let (mut tcp_read, mut tcp_write) = local.into_split();

    let upload = async {
        let mut buffer = [0u8; 16 * 1024];
        loop {
            let size = tcp_read
                .read(&mut buffer)
                .await
                .map_err(|error| format!("couldn't read local connection: {error}"))?;
            if size == 0 {
                let _ = ws_write.send(Message::Close(None)).await;
                return Ok::<(), String>(());
            }
            ws_write
                .send(Message::Binary(buffer[..size].to_vec()))
                .await
                .map_err(|error| format!("couldn't send tunnel data: {error}"))?;
        }
    };

    let download = async {
        while let Some(message) = ws_read.next().await {
            match message.map_err(|error| format!("couldn't receive tunnel data: {error}"))? {
                Message::Binary(data) => tcp_write
                    .write_all(&data)
                    .await
                    .map_err(|error| format!("couldn't write to local connection: {error}"))?,
                Message::Text(data) => tcp_write
                    .write_all(data.as_bytes())
                    .await
                    .map_err(|error| format!("couldn't write to local connection: {error}"))?,
                Message::Close(_) => return Ok::<(), String>(()),
                Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => {}
            }
        }
        Ok(())
    };

    tokio::select! {
        result = upload => result,
        result = download => result,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio_tungstenite::connect_async;
    use std::{
        env, io,
        io::{Read, Write},
        net::{Ipv4Addr, TcpStream},
    };

    #[test]
    fn refuses_to_replace_an_existing_listener() {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let error = match serve(
            "mc.example.com".into(),
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            port,
        ) {
            Ok(_) => panic!("serve unexpectedly replaced an existing listener"),
            Err(error) => error,
        };
        assert!(error.contains("can't listen on 127.0.0.1"));
    }

    #[test]
    fn starts_and_stops_without_a_cloudflared_installation() {
        let bridge = serve("mc.example.com".into(), IpAddr::V4(Ipv4Addr::LOCALHOST), 0).unwrap();
        let address = bridge.local_addr();
        assert_eq!(address.ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));
        assert_ne!(address.port(), 0);
        assert!(TcpListener::bind(address).is_err());
        drop(bridge);
        assert!(TcpListener::bind(address).is_ok());
    }

    #[tokio::test]
    async fn forwards_tcp_bytes_over_websocket_in_both_directions() {
        let remote_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let remote_addr = remote_listener.local_addr().unwrap();
        let remote = tokio::spawn(async move {
            let (stream, _) = remote_listener.accept().await.unwrap();
            let mut websocket = tokio_tungstenite::accept_async(stream).await.unwrap();
            let message = websocket.next().await.unwrap().unwrap();
            assert_eq!(message, Message::Binary(b"ping".to_vec()));
            websocket
                .send(Message::Binary(b"pong".to_vec()))
                .await
                .unwrap();
            websocket.close(None).await.unwrap();
        });

        let local_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let local_addr = local_listener.local_addr().unwrap();
        let bridge = tokio::spawn(async move {
            let (local, _) = local_listener.accept().await.unwrap();
            let request = format!("ws://{remote_addr}/")
                .into_client_request()
                .unwrap();
            let (websocket, _) = connect_async(request).await.unwrap();
            forward_stream(local, websocket).await.unwrap();
        });

        let mut client = tokio::net::TcpStream::connect(local_addr).await.unwrap();
        client.write_all(b"ping").await.unwrap();
        let mut response = [0; 4];
        client.read_exact(&mut response).await.unwrap();
        assert_eq!(&response, b"pong");
        bridge.await.unwrap();
        remote.await.unwrap();
    }

    #[test]
    #[ignore = "requires MINEFLARED_TEST_HOST to be a public, unauthenticated TCP tunnel"]
    fn live_public_tunnel_answers_a_minecraft_status_ping() {
        let host = env::var("MINEFLARED_TEST_HOST").expect("set MINEFLARED_TEST_HOST");
        let ip = env::var("MINEFLARED_TEST_BIND_IP")
            .unwrap_or_else(|_| "127.0.0.1".into())
            .parse()
            .expect("MINEFLARED_TEST_BIND_IP must be an IP address");
        let port = env::var("MINEFLARED_TEST_BIND_PORT")
            .ok()
            .map(|value| {
                value
                    .parse()
                    .expect("MINEFLARED_TEST_BIND_PORT must be a port")
            })
            .unwrap_or(0);

        let bridge = serve(host, ip, port).unwrap();
        let local = bridge.local_addr();
        let mut client = TcpStream::connect(local).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(15)))
            .unwrap();

        let address = local.ip().to_string();
        let mut handshake = Vec::new();
        write_varint(0, &mut handshake);
        write_varint(777, &mut handshake);
        write_varint(address.len() as u32, &mut handshake);
        handshake.extend_from_slice(address.as_bytes());
        handshake.extend_from_slice(&local.port().to_be_bytes());
        write_varint(1, &mut handshake);

        let mut request = Vec::new();
        write_varint(handshake.len() as u32, &mut request);
        request.extend_from_slice(&handshake);
        request.extend_from_slice(&[1, 0]);
        client.write_all(&request).unwrap();

        let response_len = read_varint(&mut client).unwrap() as usize;
        let mut response = vec![0; response_len];
        client.read_exact(&mut response).unwrap();
        assert!(response.windows(9).any(|window| window == b"\"version\""));

        drop(client);
        let address = bridge.local_addr();
        drop(bridge);
        assert!(TcpListener::bind(address).is_ok());
    }

    fn read_varint(reader: &mut impl Read) -> io::Result<u32> {
        let mut value = 0u32;
        for shift in (0..35).step_by(7) {
            let mut byte = [0];
            reader.read_exact(&mut byte)?;
            value |= u32::from(byte[0] & 0x7f) << shift;
            if byte[0] & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid Minecraft VarInt",
        ))
    }

    fn write_varint(mut value: u32, out: &mut Vec<u8>) {
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            if value != 0 {
                byte |= 0x80;
            }
            out.push(byte);
            if value == 0 {
                break;
            }
        }
    }
}
