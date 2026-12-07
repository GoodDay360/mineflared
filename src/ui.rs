use std::net::IpAddr;
use std::sync::Mutex;

use mod_api::{
    ClientHost, DrawContext, Flow, ScreenCharTypedPreEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent, Text,
    client::widgets::{Button, Outcome, TextField, WidgetId, Widgets},
};

const ROW_HEIGHT: f32 = 42.0;

enum RowAction {
    Link(String),
    Delete(String),
}

pub struct State {
    tunnels: Vec<crate::tunnels::Tunnel>,
    active_host: Option<String>,
    bridge: Option<crate::bridge::Bridge>,
    screen: Option<String>,
    open: bool,
    widgets: Widgets,
    address_field: Option<WidgetId>,
    bind_ip_field: Option<WidgetId>,
    port_field: Option<WidgetId>,
    add_button: Option<WidgetId>,
    page: usize,
    notice: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tunnels: Vec::new(),
            active_host: None,
            bridge: None,
            screen: None,
            open: false,
            widgets: Widgets::new(),
            address_field: None,
            bind_ip_field: None,
            port_field: None,
            add_button: None,
            page: 0,
            notice: None,
        }
    }
}

impl State {
    pub fn set_config(
        &mut self,
        tunnels: Vec<crate::tunnels::Tunnel>,
        active_host: Option<String>,
        bridge: Option<crate::bridge::Bridge>,
        notice: Option<String>,
    ) {
        self.tunnels = tunnels;
        self.active_host = active_host;
        self.bridge = bridge;
        self.notice = notice;
    }

    fn observe_screen(&mut self, screen: &str) {
        if self.screen.as_deref() != Some(screen) {
            self.screen = Some(screen.to_owned());
            self.open = false;
        }
    }

    fn ensure_widgets(&mut self) {
        if self.address_field.is_some() {
            return;
        }
        let address_field = self
            .widgets
            .add_text_field(TextField::new([0.0, 0.0, 216.0, 20.0], 253));
        if let Some(field) = self.widgets.text_field_mut(address_field) {
            field.suggestion = Some("mc.example.com".into());
            field.message = "Cloudflare tunnel hostname".into();
        }
        let bind_ip_field = self
            .widgets
            .add_text_field(TextField::new([0.0, 0.0, 112.0, 20.0], 45));
        if let Some(field) = self.widgets.text_field_mut(bind_ip_field) {
            let bind_ip = crate::tunnels::DEFAULT_BIND_IP.to_string();
            field.set_value(&bind_ip);
            field.message = "Local bind IP".into();
        }
        let port_field = self
            .widgets
            .add_text_field(TextField::new([0.0, 0.0, 72.0, 20.0], 5));
        if let Some(field) = self.widgets.text_field_mut(port_field) {
            field.suggestion = Some("auto".into());
            field.message = "Port (blank or 0 = free port)".into();
        }
        let add_button = self
            .widgets
            .add_button(Button::new([0.0, 0.0, 64.0, 20.0], Text::literal("Link")));
        self.address_field = Some(address_field);
        self.bind_ip_field = Some(bind_ip_field);
        self.port_field = Some(port_field);
        self.add_button = Some(add_button);
    }
}

pub fn draw(state: &Mutex<State>, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    let screen = *event.screen;
    if screen.id != "multiplayer" {
        return;
    }

    let mut state = state.lock().unwrap();
    state.observe_screen(screen.id);
    if !state.open {
        draw_button(
            event.draw,
            "Cloudflare Tunnels",
            entry_rect(screen.rect),
            screen.mouse,
        );
        return;
    }

    state.ensure_widgets();
    let panel = panel_rect(screen.rect);
    event.draw.fill(screen.rect, 0xA000_0000);
    event.draw.fill(panel, 0xF020_2020);
    event.draw.text(
        "Cloudflare Tunnels",
        [panel[0] + 16.0, panel[1] + 12.0],
        0xFFFF_FFFF,
        true,
    );
    draw_button(event.draw, "Close", close_rect(panel), screen.mouse);
    event.draw.text(
        "Add a hostname, or link one you saved before. Only one tunnel is linked at a time.",
        [panel[0] + 16.0, panel[1] + 34.0],
        0xFFE0_E0E0,
        true,
    );
    event.draw.text(
        "Default bind: 127.0.0.1; leave Port blank to choose a free port.",
        [panel[0] + 16.0, panel[1] + 50.0],
        0xFFFF_D080,
        true,
    );

    let (field_rect, bind_ip_rect, port_rect, add_button_rect) = input_rects(panel);
    for (label, rect) in [
        ("Public hostname", field_rect),
        ("Local bind IP", bind_ip_rect),
        ("Local port", port_rect),
    ] {
        event
            .draw
            .text(label, [rect[0], rect[1] - 15.0], 0xFFE0_E0E0, true);
    }
    if let Some(id) = state.address_field
        && let Some(field) = state.widgets.text_field_mut(id)
    {
        field.rect = field_rect;
    }
    if let Some(id) = state.bind_ip_field
        && let Some(field) = state.widgets.text_field_mut(id)
    {
        field.rect = bind_ip_rect;
    }
    if let Some(id) = state.port_field
        && let Some(field) = state.widgets.text_field_mut(id)
    {
        field.rect = port_rect;
    }
    if let Some(id) = state.add_button
        && let Some(button) = state.widgets.button_mut(id)
    {
        button.rect = add_button_rect;
    }
    if let Some(id) = state.address_field
        && let Some(field) = state.widgets.text_field_mut(id)
    {
        update_suggestion(field, "mc.example.com");
    }
    if let Some(id) = state.port_field
        && let Some(field) = state.widgets.text_field_mut(id)
    {
        update_suggestion(field, "auto");
    }
    if let Err(error) = state.widgets.draw(event.draw, host, screen.mouse) {
        eprintln!("mineflared: couldn't draw tunnel controls: {error:?}");
    }

    let (page_count, rows_per_page) = page_layout(panel, state.tunnels.len());
    state.page = state.page.min(page_count.saturating_sub(1));
    if state.tunnels.is_empty() {
        event.draw.text(
            "No saved hostnames yet. Enter one above and press Link.",
            [panel[0] + 16.0, panel[1] + 122.0],
            0xFFE0_E0E0,
            true,
        );
    } else {
        let start = state.page * rows_per_page;
        for (row, tunnel) in state
            .tunnels
            .iter()
            .enumerate()
            .skip(start)
            .take(rows_per_page)
        {
            let rect = row_rect(panel, row - start);
            let linked = state.bridge.is_some()
                && state.active_host.as_deref() == Some(tunnel.host.as_str());
            event
                .draw
                .fill(rect, if linked { 0x6040_8040 } else { 0x6030_3030 });
            event.draw.text(
                &tunnel.host,
                [rect[0] + 10.0, rect[1] + 4.0],
                0xFFFF_FFFF,
                true,
            );
            event.draw.text(
                &format!(
                    "Server address: {}",
                    local_address(tunnel.bind_ip, tunnel.port)
                ),
                [rect[0] + 10.0, rect[1] + 21.0],
                0xFFE0_E0E0,
                true,
            );
            draw_button(
                event.draw,
                if linked { "Copy" } else { "Link" },
                row_link_button_rect(rect),
                screen.mouse,
            );
            draw_button(
                event.draw,
                "Delete",
                row_delete_button_rect(rect),
                screen.mouse,
            );
        }
    }

    let footer_y = panel[1] + panel[3] - 25.0;
    if page_count > 1 {
        event.draw.text(
            &format!("{} / {}", state.page + 1, page_count),
            [panel[0] + panel[2] / 2.0 - 12.0, footer_y + 6.0],
            0xFFE0_E0E0,
            true,
        );
        draw_button(event.draw, "Previous", previous_rect(panel), screen.mouse);
        draw_button(event.draw, "Next", next_rect(panel), screen.mouse);
    }
    if let Some(notice) = &state.notice {
        event.draw.text(
            notice,
            [panel[0] + 16.0, footer_y - 18.0],
            0xFFFF_FFFF,
            true,
        );
    }
}

pub fn mouse_pressed(
    state: &Mutex<State>,
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonPressedPreEvent<'_>,
) -> Flow {
    let screen = *event.screen;
    if screen.id != "multiplayer" {
        return Flow::Continue;
    }
    let mut state = state.lock().unwrap();
    state.observe_screen(screen.id);
    if !state.open {
        if event.button == 0 && inside(entry_rect(screen.rect), screen.mouse) {
            state.open = true;
            state.page = 0;
            state.ensure_widgets();
            event.cancelled = true;
            return Flow::Cancel;
        }
        return Flow::Continue;
    }

    let panel = panel_rect(screen.rect);
    if event.button == 0 && inside(close_rect(panel), screen.mouse) {
        state.open = false;
    } else if event.button == 0
        && page_layout(panel, state.tunnels.len()).0 > 1
        && inside(previous_rect(panel), screen.mouse)
    {
        state.page = state.page.saturating_sub(1);
    } else if event.button == 0
        && page_layout(panel, state.tunnels.len()).0 > 1
        && inside(next_rect(panel), screen.mouse)
    {
        let (page_count, _) = page_layout(panel, state.tunnels.len());
        state.page = (state.page + 1).min(page_count.saturating_sub(1));
    } else {
        let outcome =
            state
                .widgets
                .mouse_pressed(host, screen.mouse, event.button, event.modifiers);
        if is_link_submit(&state, outcome) {
            link_address(&mut state, host);
        } else if event.button == 0 {
            match row_action_at(&state, panel, screen.mouse) {
                Some(RowAction::Link(hostname)) => {
                    link_host(&mut state, host, &hostname, None);
                }
                Some(RowAction::Delete(hostname)) => {
                    delete_host(&mut state, &hostname);
                }
                None => {}
            }
        }
    }
    event.cancelled = true;
    Flow::Cancel
}

pub fn key_pressed(
    state: &Mutex<State>,
    host: &dyn ClientHost,
    event: &mut ScreenKeyPressedPreEvent<'_>,
) -> Flow {
    if event.screen.id != "multiplayer" {
        return Flow::Continue;
    }
    let mut state = state.lock().unwrap();
    state.observe_screen(event.screen.id);
    if !state.open {
        return Flow::Continue;
    }
    if event.key == "key.keyboard.escape" {
        state.open = false;
    } else {
        let outcome = state.widgets.key_pressed(host, event.key, event.modifiers);
        if is_link_submit(&state, outcome) {
            link_address(&mut state, host);
        }
    }
    event.cancelled = true;
    Flow::Cancel
}

pub fn char_typed(
    state: &Mutex<State>,
    host: &dyn ClientHost,
    event: &mut ScreenCharTypedPreEvent<'_>,
) -> Flow {
    if event.screen.id != "multiplayer" {
        return Flow::Continue;
    }
    let mut state = state.lock().unwrap();
    state.observe_screen(event.screen.id);
    if !state.open {
        return Flow::Continue;
    }
    let outcome = state.widgets.char_typed(host, event.c);
    event.cancelled = outcome.handled();
    if event.cancelled {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}

fn is_link_submit(state: &State, outcome: Outcome) -> bool {
    match outcome {
        Outcome::Pressed(id) => Some(id) == state.add_button,
        Outcome::Submitted(id) => {
            [state.address_field, state.bind_ip_field, state.port_field].contains(&Some(id))
        }
        _ => false,
    }
}

fn update_suggestion(field: &mut TextField, placeholder: &str) {
    let suggestion = field.value().is_empty().then(|| placeholder.to_owned());
    if field.suggestion != suggestion {
        field.suggestion = suggestion;
    }
}

fn link_address(state: &mut State, host: &dyn ClientHost) {
    let field_value = |id: Option<WidgetId>| {
        id.and_then(|id| state.widgets.text_field(id))
            .map(|field| field.value().trim().to_owned())
    };
    let Some(address) = field_value(state.address_field) else {
        return;
    };
    if address.is_empty() {
        state.notice = Some("Enter a tunnel hostname first.".into());
        return;
    }
    let Some(hostname) = crate::tunnels::host_from_server_address(&address) else {
        state.notice = Some("Enter a valid public hostname, such as mc.example.com.".into());
        return;
    };
    let bind_ip =
        match field_value(state.bind_ip_field).and_then(|value| value.parse::<IpAddr>().ok()) {
            Some(ip) => ip,
            None => {
                state.notice = Some("Enter a valid local bind IP address.".into());
                return;
            }
        };
    let port = match field_value(state.port_field).as_deref() {
        None | Some("") => 0,
        Some(value) => match value.parse::<u16>() {
            Ok(port) => port,
            Err(_) => {
                state.notice =
                    Some("Enter a port from 1 to 65535, or leave it blank/0 for auto.".into());
                return;
            }
        },
    };
    let tunnel = match crate::tunnels::add_host(&hostname) {
        Ok(tunnel) => tunnel,
        Err(error) => {
            state.notice = Some(error);
            return;
        }
    };
    if !state.tunnels.iter().any(|saved| saved.host == hostname) {
        state.tunnels.push(tunnel);
    }
    if link_host(state, host, &hostname, Some((bind_ip, port)))
        && let Some(field) = state
            .address_field
            .and_then(|id| state.widgets.text_field_mut(id))
    {
        field.set_value("");
    }
}

fn link_host(
    state: &mut State,
    host: &dyn ClientHost,
    hostname: &str,
    requested_endpoint: Option<(IpAddr, u16)>,
) -> bool {
    let Some(tunnel) = state
        .tunnels
        .iter()
        .find(|tunnel| tunnel.host == hostname)
        .cloned()
    else {
        state.notice = Some("That hostname is not saved.".into());
        return false;
    };
    let (bind_ip, requested_port) = requested_endpoint.unwrap_or((tunnel.bind_ip, tunnel.port));
    if state.bridge.is_some()
        && state.active_host.as_deref() == Some(hostname)
        && tunnel.bind_ip == bind_ip
        && (requested_port == 0 || tunnel.port == requested_port)
    {
        let address = local_address(bind_ip, tunnel.port);
        let _ = host.set_clipboard_text(&address);
        state.notice = Some(format!(
            "{hostname} is already linked. Use {address} as the server address."
        ));
        return true;
    }

    let previous = state.active_host.clone();
    let previous_tunnel = previous.as_ref().and_then(|active| {
        state
            .tunnels
            .iter()
            .find(|tunnel| &tunnel.host == active)
            .cloned()
    });
    drop(state.bridge.take());

    let bridge = match crate::bridge::serve(hostname.to_owned(), bind_ip, requested_port) {
        Ok(bridge) => bridge,
        Err(error) => {
            let message = format!("Couldn't link {hostname}: {error}");
            state.notice = Some(restore_previous(state, previous_tunnel, message));
            return false;
        }
    };

    let address = bridge.local_addr();
    if let Err(error) = crate::tunnels::set_active(hostname, address.ip(), address.port()) {
        drop(bridge);
        state.notice = Some(restore_previous(
            state,
            previous_tunnel,
            format!("Couldn't save the link for {hostname}: {error}"),
        ));
        return false;
    }

    if let Some(saved) = state
        .tunnels
        .iter_mut()
        .find(|saved| saved.host == hostname)
    {
        saved.bind_ip = address.ip();
        saved.port = address.port();
    }
    state.bridge = Some(bridge);
    state.active_host = Some(hostname.to_owned());
    let address_text = address.to_string();
    let copied = host.set_clipboard_text(&address_text);
    state.notice = Some(if copied {
        format!(
            "Linked {hostname}; copied {address_text}. Use it as the server address, then refresh."
        )
    } else {
        format!("Linked {hostname}. Use {address_text} as the server address, then refresh.")
    });
    true
}

fn restore_previous(
    state: &mut State,
    previous: Option<crate::tunnels::Tunnel>,
    message: String,
) -> String {
    if let Some(previous) = previous {
        match crate::bridge::serve(previous.host.clone(), previous.bind_ip, previous.port) {
            Ok(bridge) => state.bridge = Some(bridge),
            Err(error) => {
                eprintln!(
                    "mineflared: couldn't restore {} after link failure: {error}",
                    previous.host
                );
                state.active_host = None;
                return format!("{message}; couldn't restore the previous tunnel: {error}");
            }
        }
    }
    message
}

fn local_address(ip: IpAddr, port: u16) -> String {
    if port == 0 {
        let host = if ip.is_ipv6() {
            format!("[{ip}]")
        } else {
            ip.to_string()
        };
        format!("{host}:auto")
    } else {
        std::net::SocketAddr::new(ip, port).to_string()
    }
}

fn delete_host(state: &mut State, hostname: &str) {
    match crate::tunnels::remove_host(hostname) {
        Ok(()) => {
            let was_active = state.active_host.as_deref() == Some(hostname);
            if was_active {
                drop(state.bridge.take());
                state.active_host = None;
            }
            state.tunnels.retain(|tunnel| tunnel.host != hostname);
            state.notice = Some(if was_active {
                format!("Removed {hostname} and disconnected its tunnel.")
            } else {
                format!("Removed {hostname} from the saved list.")
            });
        }
        Err(error) => state.notice = Some(format!("Couldn't remove {hostname}: {error}")),
    }
}

fn row_action_at(state: &State, panel: [f32; 4], mouse: [f32; 2]) -> Option<RowAction> {
    let (_, rows_per_page) = page_layout(panel, state.tunnels.len());
    let start = state.page * rows_per_page;
    state
        .tunnels
        .iter()
        .enumerate()
        .skip(start)
        .take(rows_per_page)
        .find_map(|(index, tunnel)| {
            let row = row_rect(panel, index - start);
            if inside(row_link_button_rect(row), mouse) {
                Some(RowAction::Link(tunnel.host.clone()))
            } else if inside(row_delete_button_rect(row), mouse) {
                Some(RowAction::Delete(tunnel.host.clone()))
            } else {
                None
            }
        })
}

fn entry_rect(screen: [f32; 4]) -> [f32; 4] {
    [
        screen[0] + screen[2] - 158.0,
        screen[1] + 8.0,
        150.0,
        20.0,
    ]
}

fn panel_rect(screen: [f32; 4]) -> [f32; 4] {
    let width = 520.0_f32.min((screen[2] - 24.0).max(0.0));
    let height = 390.0_f32.min((screen[3] - 24.0).max(0.0));
    [
        screen[0] + (screen[2] - width) / 2.0,
        screen[1] + (screen[3] - height) / 2.0,
        width,
        height,
    ]
}

fn close_rect(panel: [f32; 4]) -> [f32; 4] {
    [panel[0] + panel[2] - 76.0, panel[1] + 8.0, 60.0, 20.0]
}

fn input_rects(panel: [f32; 4]) -> ([f32; 4], [f32; 4], [f32; 4], [f32; 4]) {
    let left = panel[0] + 16.0;
    let y = panel[1] + 90.0;
    let inner_width = panel[2] - 32.0;
    let gap = 6.0;
    let link_width = 64.0;
    let ip_width = (inner_width * 0.24).clamp(72.0, 112.0);
    let port_width = (inner_width * 0.14).clamp(52.0, 72.0);
    let host_width = inner_width - link_width - ip_width - port_width - gap * 3.0;
    let host = [left, y, host_width, 20.0];
    let ip = [host[0] + host[2] + gap, y, ip_width, 20.0];
    let port = [ip[0] + ip[2] + gap, y, port_width, 20.0];
    let link = [port[0] + port[2] + gap, y, link_width, 20.0];
    (host, ip, port, link)
}

fn page_layout(panel: [f32; 4], item_count: usize) -> (usize, usize) {
    let rows = ((panel[3] - 160.0) / ROW_HEIGHT).floor().max(1.0) as usize;
    let pages = item_count.div_ceil(rows).max(1);
    (pages, rows)
}

fn row_rect(panel: [f32; 4], row: usize) -> [f32; 4] {
    [
        panel[0] + 16.0,
        panel[1] + 120.0 + ROW_HEIGHT * row as f32,
        panel[2] - 32.0,
        38.0,
    ]
}

fn row_link_button_rect(row: [f32; 4]) -> [f32; 4] {
    [row[0] + row[2] - 144.0, row[1] + 9.0, 64.0, 20.0]
}

fn row_delete_button_rect(row: [f32; 4]) -> [f32; 4] {
    [row[0] + row[2] - 72.0, row[1] + 9.0, 64.0, 20.0]
}

fn previous_rect(panel: [f32; 4]) -> [f32; 4] {
    [panel[0] + 16.0, panel[1] + panel[3] - 28.0, 84.0, 20.0]
}

fn next_rect(panel: [f32; 4]) -> [f32; 4] {
    [
        panel[0] + panel[2] - 100.0,
        panel[1] + panel[3] - 28.0,
        84.0,
        20.0,
    ]
}

fn inside(rect: [f32; 4], point: [f32; 2]) -> bool {
    point[0] >= rect[0]
        && point[0] < rect[0] + rect[2]
        && point[1] >= rect[1]
        && point[1] < rect[1] + rect[3]
}

fn draw_button(draw: &mut dyn DrawContext, label: &str, rect: [f32; 4], mouse: [f32; 2]) {
    if let Err(error) = draw.widget_button(rect, &Text::literal(label), true, inside(rect, mouse)) {
        eprintln!("mineflared: couldn't draw a tunnel button: {error:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tunnel_entry_button_is_aligned_to_the_top_right() {
        let screen = [20.0, 30.0, 500.0, 300.0];
        let button = entry_rect(screen);

        assert_eq!(button[0], screen[0] + screen[2] - button[2] - 8.0);
        assert_eq!(button[1], screen[1] + 8.0);
    }

    #[test]
    fn link_and_delete_buttons_fit_on_the_right_of_each_hostname_row() {
        let panel = [50.0, 40.0, 520.0, 390.0];
        let row = row_rect(panel, 0);
        let link = row_link_button_rect(row);
        let delete = row_delete_button_rect(row);
        assert!(link[0] > row[0]);
        assert!(link[0] + link[2] < delete[0]);
        assert_eq!(delete[0] + delete[2], row[0] + row[2] - 8.0);
    }

    #[test]
    fn row_buttons_target_link_and_delete_actions() {
        let panel = [50.0, 40.0, 520.0, 390.0];
        let state = State {
            tunnels: vec![crate::tunnels::Tunnel {
                host: "mc.example.com".into(),
                bind_ip: crate::tunnels::DEFAULT_BIND_IP,
                port: 25571,
            }],
            ..State::default()
        };
        let row = row_rect(panel, 0);
        let link = row_link_button_rect(row);
        let delete = row_delete_button_rect(row);

        assert!(matches!(
            row_action_at(&state, panel, [link[0] + 1.0, link[1] + 1.0]),
            Some(RowAction::Link(host)) if host == "mc.example.com"
        ));
        assert!(matches!(
            row_action_at(&state, panel, [delete[0] + 1.0, delete[1] + 1.0]),
            Some(RowAction::Delete(host)) if host == "mc.example.com"
        ));
    }

    #[test]
    fn hostname_list_paginates_to_fit_the_modal() {
        let (pages, visible_rows) = page_layout([50.0, 40.0, 520.0, 390.0], 10);
        assert_eq!(visible_rows, 5);
        assert_eq!(pages, 2);
    }

    #[test]
    fn link_fields_fit_on_one_row() {
        let panel = [50.0, 40.0, 520.0, 390.0];
        let (host, ip, port, link) = input_rects(panel);
        assert_eq!(host[0], panel[0] + 16.0);
        assert!(host[0] + host[2] < ip[0]);
        assert!(ip[0] + ip[2] < port[0]);
        assert!(port[0] + port[2] < link[0]);
        assert_eq!(link[0] + link[2], panel[0] + panel[2] - 16.0);
        assert!(host[1] - 15.0 > panel[1] + 50.0);
        assert!(host[1] + host[3] < row_rect(panel, 0)[1]);
    }

    #[test]
    fn suggestions_hide_while_a_field_has_text() {
        let mut field = TextField::new([0.0; 4], 253);
        update_suggestion(&mut field, "mc.example.com");
        assert_eq!(field.suggestion.as_deref(), Some("mc.example.com"));

        field.set_value("mc.rimora.space");
        update_suggestion(&mut field, "mc.example.com");
        assert_eq!(field.suggestion, None);

        field.set_value("");
        update_suggestion(&mut field, "mc.example.com");
        assert_eq!(field.suggestion.as_deref(), Some("mc.example.com"));
    }
}
