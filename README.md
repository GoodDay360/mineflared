# Mineflared

A Native Rust mod for [Horizon](https://gitlab.com/horizon-rust/horizon): join Minecraft servers shared through
a **public Cloudflare Tunnel**, without installing `cloudflared` or logging in to Cloudflare.

> [!NOTE]
> **Status: in development.** This README describes what the mod is built to do and the limits it keeps to.
> Features are marked ✅ when they work in the current version and 🚧 while they are being built.

## Screenshots

The button appears in Multiplayer, and the tunnel screen shows the copied local server address.
The hostname and port in the second screenshot are examples; yours will differ.

![Cloudflare Tunnels button in the Multiplayer screen](docs/screenshots/multiplayer-button.png)

![Tunnel screen showing a linked example hostname and local server address](docs/screenshots/tunnel-linked.png)

## What the mod does

## What it does

Mineflared opens a local TCP listener and forwards game traffic over a WebSocket directly to the public
tunnel hostname. Cloudflare Access authentication is intentionally not used.

| Feature | What it does | Status |
|---|---|---|
| **Join a public tunnel** | Open **Cloudflare Tunnels** in Multiplayer, link a public hostname, then use the copied local address for its server entry. Only one hostname is linked at a time. | 🚧 |
| **Host a quick tunnel** | Share the world you opened to LAN through a free `trycloudflare.com` address, with no Cloudflare account, and give that address to friends. | 🚧 |

**Joining works with both kinds of public tunnel:**

| Kind of tunnel | How the host made it | Address |
|---|---|---|
| Quick tunnel | Mineflared's **Host** button, or `cloudflared tunnel --url tcp://localhost:25565` | random, such as `wild-cat-blue.trycloudflare.com`; it changes each time the host restarts it |
| Named tunnel | Set up by hand in the host's Cloudflare dashboard, with a public hostname whose service is `tcp://…` | fixed, such as `mc.example.com` |

**Access-protected hostnames are not supported.** If the hostname redirects to Cloudflare Access, Mineflared
reports that authentication is required and does not open a login page or send credentials. The tunnel owner
must make the Minecraft hostname public for players to join without a Cloudflare account.

**Hosting is quick tunnels only.** A host who wants a fixed address sets up a named tunnel in their own Cloudflare
dashboard, outside the mod; players with Mineflared can join it if it is public.

## How it works

Mineflared implements the local TCP-to-WebSocket bridge in Rust. It does not bundle, download, or launch the
`cloudflared` executable and does not perform Cloudflare Access login.

**Joining:**

1. In Multiplayer, open **Cloudflare Tunnels**, enter the public hostname, and press **Link**.
2. Mineflared saves the hostname, starts its local listener, and copies its local address. By default it
   binds `127.0.0.1` and chooses an available port; you can set a different bind IP and port in the link form.
   Linking a different hostname disconnects the previous one; saved hostnames remain in the list.
   **Delete** removes a saved hostname from the config and disconnects it if it is the active link.
3. Add or edit a Minecraft server entry and set its Server Address to the copied local address
   (not the public hostname). Refresh the Multiplayer list, then join that entry. Non-loopback bind
   addresses can make the local listener reachable by other devices on your network.
4. Mineflared forwards each local TCP connection directly over a WebSocket and closes the listener when you
   unlink the hostname or close the game.
5. The selected hostname stays linked after restarting the game. Choose another hostname in the
   **Cloudflare Tunnels** screen to switch links.
6. When you link a different hostname, the previous local listener and its active connections close.

**Hosting:**

1. You open your world to LAN and press Host.
2. Mineflared asks Cloudflare's free quick-tunnel service for an address and shows it to you.
3. Mineflared connects to Cloudflare's tunnel servers and passes players arriving at that address to your LAN
   world's port on `127.0.0.1`. Only that port is shared: nothing else on your computer is reachable through the tunnel.
4. When you press Stop, close the world or quit the game, the tunnel closes and the address stops working.

## Network use

The mod connects only where this table says, and only when you ask it to. It does nothing on the network while you
are not joining or hosting through a tunnel.

| Connection | To | When |
|---|---|---|
| Join | the public tunnel hostname **you entered**, over a WebSocket connection | while the hostname is linked |
| Local join port | configured bind IP (default `127.0.0.1`) | while a hostname is linked |
| Get a quick-tunnel address | `api.trycloudflare.com` (HTTPS) | once each time you press Host |
| Host | Cloudflare's tunnel servers (`region1.v2.argotunnel.com` and `region2.v2.argotunnel.com`, port 7844) | while you are hosting |
| Host, to your world | your LAN world's port on `127.0.0.1` | while you are hosting |

## What it never does

- **Never downloads, bundles, or starts `cloudflared`.**
- **Never logs in to Cloudflare or stores Access credentials.** Access-protected hostnames are rejected rather than prompting for login.
- **Never collects data.** No telemetry, analytics or tracking. Nothing is sent anywhere except the game traffic
  you chose to send through a tunnel.
- **Default stays local.** The local join port binds to `127.0.0.1` unless you choose another IP. A custom
  non-loopback address can expose that port to your local network; choose it deliberately.
- **Never changes the game for other players.** It is a **client-side mod**: servers don't need it, and it changes
  no gameplay, no worlds and no other player's game.
- **Never runs on its own.** The in-process listener closes when you unlink or quit the game.

## Safety notes for hosts

- **Anyone with your address can try to join.** Treat it like an invite link. Use the game's whitelist if you only
  want certain players.
- **Quick tunnels are a free Cloudflare service meant for testing.** Cloudflare gives no uptime promise for them
  and may limit them. For a permanent server, set up a named tunnel in your own Cloudflare dashboard.
- **Follow Cloudflare's terms** for whatever you share through their service.

## Requirements

- [Horizon](https://gitlab.com/horizon-rust/horizon) or a launcher built from it, such as
  [Easy Horizon](https://github.com/GoodDay360/easy-horizon), with native mods allowed
  (`--trust-native-code`, revocable in **Settings > Storage**).
- A public Cloudflare Tunnel hostname configured to forward TCP traffic. Hostnames protected by Cloudflare Access are not supported.
- Game build pinned in `horizon-mod.toml` (`[native] horizon`): Horizon `f1bb66f` (Minecraft 26.3).

## Building

The launcher compiles native mods with its own Rust toolchain against the pinned Horizon build:

```sh
horizon-launcher native-build . --instance <instance>
```

For development with Easy Horizon, two scripts build from this folder into a separate
**Mineflared Dev** instance (created with `easy-horizon instance create "Mineflared Dev"`):

```sh
./build.sh   # compile the mod into the Mineflared Dev instance
./play.sh    # start that instance (extra arguments go to `play`, e.g. --server ADDRESS)
```

## License

MIT.
