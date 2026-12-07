# Mineflared implementation notes

## Joining through a public Cloudflare Tunnel

The Multiplayer overlay keeps a list of hostnames and one active hostname in
`config/mineflared.txt`. Each saved hostname has a bind IP and port. A blank
port selects an available one, then Mineflared persists it. The game server
list must use the copied local address.

`src/bridge.rs` owns the local listener and forwards accepted TCP connections
over an unauthenticated WebSocket directly to the public hostname. The bridge
runs in a worker thread and stops when the active link is replaced, deleted, or
the game closes; the operating system closes its sockets if the game is killed.
No Cloudflare CLI is launched or required.

Cloudflare Access-protected hostnames are intentionally unsupported: the bridge
does not perform Access login, open a browser, or send credentials. Cloudflare
must allow unauthenticated access to the tunnel hostname.

No Horizon networking mixins are used or should be added for this feature.

## Validation

The ignored live integration test starts the native bridge and sends a
Minecraft 26.3/protocol-777 status ping through its local listener:

```sh
MINEFLARED_TEST_HOST=mc.example.com cargo test \
  live_public_tunnel_answers_a_minecraft_status_ping -- --ignored --nocapture
```

The test requires `MINEFLARED_TEST_HOST` to be a public, unauthenticated TCP
tunnel with an active Minecraft server. It does not require `cloudflared` or
Cloudflare credentials.
