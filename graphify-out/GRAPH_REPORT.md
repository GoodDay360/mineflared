# Graph Report - mineflared  (2026-12-08)

## Corpus Check
- 17 files · ~7,995 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 1, .toml 1)

## Summary
- 241 nodes · 420 edges · 16 communities (9 shown, 7 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 14 edges (avg confidence: 0.76)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `7a860adc`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- detect.rs
- CLAUDE.md
- .claude/CLAUDE.md
- mod-mineflared
- Mineflared
- Mineflared implementation notes
- ws_ping.py
- bridge.rs
- build.yml
- build.sh
- play.sh
- steps
- tunnels.rs
- ui.rs
- tunnels.rs
- SocketAddr

## God Nodes (most connected - your core abstractions)
1. `draw()` - 21 edges
2. `mouse_pressed()` - 21 edges
3. `State` - 20 edges
4. `row_action_at()` - 12 edges
5. `key_pressed()` - 10 edges
6. `parse_config()` - 10 edges
7. `serve()` - 9 edges
8. `Mod` - 9 edges
9. `env` - 9 edges
10. `link_host()` - 9 edges

## Surprising Connections (you probably didn't know these)
- `Mod` --references--> `State`  [INFERRED]
  src/lib.rs → src/ui.rs
- `State` --references--> `Tunnel`  [INFERRED]
  src/ui.rs → src/tunnels.rs
- `restore_previous()` --references--> `Tunnel`  [INFERRED]
  src/ui.rs → src/tunnels.rs

## Import Cycles
- None detected.

## Communities (16 total, 7 thin omitted)

### Community 0 - "detect.rs"
Cohesion: 0.27
Nodes (6): is_cloudflare(), is_tunnel(), ranges(), V4, V6, VERDICTS

### Community 4 - "Mineflared"
Cohesion: 0.22
Nodes (8): Building, Current feature status, Important Cloudflare compatibility limits, License, Mineflared, Requirements, Screenshots, What the mod does

### Community 5 - "Mineflared implementation notes"
Cohesion: 0.50
Nodes (3): Joining through a public Cloudflare Tunnel, Mineflared implementation notes, Validation

### Community 6 - "ws_ping.py"
Cohesion: 0.20
Nodes (5): mcstr(), packet(), recv_frame(), send(), varint()

### Community 7 - "bridge.rs"
Cohesion: 0.06
Nodes (16): Bridge, CONNECT_TIMEOUT, describe_connection_error(), forward_stream(), forwards_tcp_bytes_over_websocket_in_both_directions(), live_public_tunnel_answers_a_minecraft_status_ping(), proxy_connection(), read_varint() (+8 more)

### Community 8 - "build.yml"
Cohesion: 0.10
Nodes (18): runs-on, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, HORIZON_SDK_BASE, REGISTRY_REV_URL (+10 more)

### Community 11 - "steps"
Cohesion: 0.10
Nodes (21): steps, GAME, GH_TOKEN, MIXINS, NAME, PIN, SHA256, TAG (+13 more)

### Community 13 - "ui.rs"
Cohesion: 0.10
Nodes (34): char_typed(), close_rect(), draw(), draw_button(), entry_rect(), hostname_list_paginates_to_fit_the_modal(), input_rects(), inside() (+26 more)

### Community 14 - "tunnels.rs"
Cohesion: 0.19
Nodes (22): add_host(), Config, config_keeps_saved_hosts_but_only_links_one(), custom_bind_ip_and_port_parse_and_persist(), DEFAULT_BIND_IP, deleting_an_inactive_hostname_keeps_the_current_link(), deleting_hostname_removes_its_row_and_active_selection(), FILE (+14 more)

## Knowledge Gaps
- **1 isolated node(s):** `mod-mineflared`
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 96 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `State` connect `ui.rs` to `tunnels.rs`, `tunnels.rs`, `bridge.rs`?**
  _High betweenness centrality (0.038) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `State` (e.g. with `Mod` and `Tunnel`) actually correct?**
  _`State` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-mineflared` to the rest of the system?**
  _1 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `bridge.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06462585034013606 - nodes in this community are weakly interconnected._
- **Why does `Mod` connect `tunnels.rs` to `ui.rs`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Should `build.yml` be split into smaller, more focused modules?**
  _Cohesion score 0.1 - nodes in this community are weakly interconnected._
- **Why does `Tunnel` connect `tunnels.rs` to `ui.rs`?**
  _High betweenness centrality (0.019) - this node is a cross-community bridge._