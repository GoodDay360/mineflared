# Mineflared implementation notes

## Joining through a public Cloudflare Tunnel

The Multiplayer overlay keeps a list of hostnames and one active hostname in
`config/mineflared.txt`. Each saved hostname has a bind IP and port. A blank
port selects an available one, then Mineflared persists it. The game server
list must use the copied local address.

`src/bridge.rs` is included in native builds. It owns the local listener and
forwards accepted TCP connections over a WebSocket to the hostname the player
entered. The bridge runs in a worker thread and stops when the active link is
replaced, deleted, or the game closes; the operating system closes its sockets
if the game is killed.

The `.hmod` artifact is native. Horizon's package check also compiles a
`wasm32` compatibility target; `src/bridge_wasm.rs` is a compile-check stub
that returns an error and does not provide networking. Native TLS, Tokio
networking, and the real bridge are excluded from that target.

Mineflared's direct WebSocket bridge is not Cloudflare's documented client for
TCP routes. Cloudflare documents TCP as a non-HTTP service and says clients
must use `cloudflared`. Successful connections do not establish that this
direct client is supported or permitted. Check the current Cloudflare terms
and get the tunnel owner's permission. Do not use the mod to bypass Cloudflare
Access or other access controls.

- [Cloudflare protocols for published applications](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/routing-to-tunnel/protocols/)
- [Cloudflare Quick Tunnels](https://developers.cloudflare.com/tunnel/get-started/quick-tunnels/) are for development and document local HTTP services, not Minecraft TCP servers.

Cloudflare Access-protected hostnames are intentionally unsupported: the bridge
does not perform Access login, open a browser, or send credentials.

No Horizon networking mixins are used or should be added for this feature.

## Validation

The ignored live integration test starts the native bridge and sends a
Minecraft 26.3/protocol-777 status ping through its local listener:

```sh
MINEFLARED_TEST_HOST=mc.example.com cargo test \
  live_public_tunnel_answers_a_minecraft_status_ping -- --ignored --nocapture
```

The test requires `MINEFLARED_TEST_HOST` to be an endpoint that accepts this
direct WebSocket bridge and has an active Minecraft server. It does not
implement Cloudflare's documented `cloudflared` client, and a passing test
does not establish that direct use with Cloudflare is supported or permitted.
