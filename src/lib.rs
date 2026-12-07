//! Mineflared: join Minecraft servers shared through public Cloudflare Tunnels.
//!
//! No game patches: the Multiplayer screen can link one saved hostname at a time to a local
//! 127.0.0.1 port.
//!
//! - `tunnels`: the config file
//! - `detect`: whether an address is behind Cloudflare (a warning when it isn't)
//! - `bridge`: the local port, forwarded over an unauthenticated WebSocket
use mod_api::{self, ClientHost, Hooks};

#[cfg(not(target_arch = "wasm32"))]
mod bridge;
#[cfg(target_arch = "wasm32")]
#[path = "bridge_wasm.rs"]
mod bridge;
mod detect;
mod tunnels;
mod ui;

#[derive(Default)]
struct Mod {
    ui: std::sync::Mutex<ui::State>,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn client_setup(&self, _host: &mut dyn ClientHost, _event: &mut mod_api::ClientSetupEvent) {
        let mut configured = tunnels::load();
        let mut active_host = None;
        let mut bridge = None;
        let mut notice = None;

        if let Some(host) = configured.active_host.as_deref() {
            if !detect::is_tunnel(host) {
                eprintln!(
                    "mineflared: {} doesn't resolve to Cloudflare; is it a tunnel?",
                    host
                );
            }
            if let Some(tunnel) = configured
                .hosts
                .iter_mut()
                .find(|tunnel| tunnel.host == host)
            {
                match bridge::serve(tunnel.host.clone(), tunnel.bind_ip, tunnel.port) {
                    Ok(running) => {
                        let address = running.local_addr();
                        match tunnels::set_active(&tunnel.host, address.ip(), address.port()) {
                            Ok(()) => {
                                eprintln!("mineflared: linked {} at {}", tunnel.host, address);
                                tunnel.bind_ip = address.ip();
                                tunnel.port = address.port();
                                active_host = Some(tunnel.host.clone());
                                bridge = Some(running);
                            }
                            Err(error) => {
                                notice = Some(format!(
                                    "Couldn't save the local address for {}: {error}",
                                    tunnel.host
                                ));
                            }
                        }
                    }
                    Err(error) => {
                        eprintln!(
                            "mineflared: can't open {}:{} for {}: {error}",
                            tunnel.bind_ip, tunnel.port, tunnel.host
                        );
                        notice = Some(format!("Couldn't start {}: {error}", tunnel.host));
                    }
                }
            }
        }

        self.ui
            .lock()
            .unwrap()
            .set_config(configured.hosts, active_host, bridge, notice);
    }

    fn screen_render_post(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenRenderPostEvent<'_>,
    ) {
        ui::draw(&self.ui, host, event);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>,
    ) -> mod_api::Flow {
        ui::mouse_pressed(&self.ui, host, event)
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenKeyPressedPreEvent<'_>,
    ) -> mod_api::Flow {
        ui::key_pressed(&self.ui, host, event)
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenCharTypedPreEvent<'_>,
    ) -> mod_api::Flow {
        ui::char_typed(&self.ui, host, event)
    }
}
