# Mineflared

Mineflared is an **experimental client-side networking mod** for Horizon. It currently provides a local
TCP-to-WebSocket bridge for joining a Minecraft server through a hostname you enter.

**It does not create or host Cloudflare Tunnels.** It does not expose your Minecraft world, generate a
`trycloudflare.com` address, or manage the tunnel owner's Cloudflare account.

## Screenshots

The button appears in Multiplayer, and the tunnel screen shows the copied local server address.
The hostname and port in the second screenshot are examples; yours will differ.

![Cloudflare Tunnels button in the Multiplayer screen](docs/screenshots/multiplayer-button.png)

![Tunnel screen showing a linked example hostname and local server address](docs/screenshots/tunnel-linked.png)

## What the mod does

When you link a hostname in the Multiplayer **Cloudflare Tunnels** screen, Mineflared:

1. Starts a local TCP listener on the bind IP and port you choose. The default IP is `127.0.0.1`;
   a blank port or `0` selects an available port.
2. For each local Minecraft connection, opens a WebSocket connection to `wss://<hostname>/` and
   forwards the TCP bytes through it.
3. Copies the local listener address to your clipboard. Use that address in the Minecraft server
   entry **on the same computer**. Linking a different hostname disconnects the previous one.
4. Closes the listener when you unlink the hostname or close the game.

Only the hostname you enter is contacted. The mod does not bundle, download, or launch `cloudflared`,
and it does not collect telemetry. If you choose a non-loopback bind IP, other devices on your local
network may be able to reach the listener.

## Important Cloudflare compatibility limits

Mineflared's direct WebSocket bridge is **not Cloudflare's documented client for TCP routes**. Cloudflare
documents TCP as a non-HTTP service and says the connecting client must use `cloudflared`. Mineflared
does not implement that client, and successful or failed connections do not establish that this use is
supported or permitted. Check Cloudflare's current documentation and terms, and get the tunnel owner's
permission before using a hostname. Do not use Mineflared to bypass Cloudflare Access or other access
controls.

- [Cloudflare protocols for published applications](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/routing-to-tunnel/protocols/)
- [Cloudflare Quick Tunnels](https://developers.cloudflare.com/tunnel/get-started/quick-tunnels/) are for testing and development and document a local **HTTP** service, not a Minecraft TCP server. They have no uptime guarantee and allow up to 200 in-flight requests.

Cloudflare Access-protected hostnames are unsupported. Mineflared does not log in, send Access
credentials, or provide an authentication prompt. The project is independent and is not affiliated
with or endorsed by Cloudflare, Mojang, or Microsoft.

## Current feature status

- **Join through the bridge:** implemented, but experimental and not a substitute for Cloudflare's
  documented TCP client.
- **Host/share a world through a tunnel:** not implemented.

## Requirements

- [Horizon](https://gitlab.com/horizon-rust/horizon), or a launcher built from it such as
  [Easy Horizon](https://github.com/GoodDay360/easy-horizon), with native mods allowed
  (`--trust-native-code`, revocable in **Settings > Storage**).
- A hostname and remote service that are compatible with this experimental WebSocket bridge, plus
  permission to connect to them. Cloudflare's documented TCP route requires its client software.
- Game build pinned in `horizon-mod.toml` (`[native] horizon`): Horizon `f1bb66f` (Minecraft 26.3).

## Building

The launcher compiles native mods with its own Rust toolchain against the pinned Horizon build:

```sh
horizon-launcher native-build . --instance <instance>
```

For development with Easy Horizon, these scripts build from this folder into a separate
**Mineflared Dev** instance (created with `easy-horizon instance create "Mineflared Dev"`):

```sh
./build.sh   # compile the mod into the Mineflared Dev instance
./play.sh    # start that instance (extra arguments go to play, e.g. --server ADDRESS)
```

## License

MIT.
