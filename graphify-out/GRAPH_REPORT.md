# Graph Report - mineflared  (2026-12-08)

## Corpus Check
- 17 files · ~8,097 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 1, .toml 1)

## Summary
- 242 nodes · 421 edges · 16 communities (9 shown, 7 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 14 edges (avg confidence: 0.76)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `dfcc7775`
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
5. `parse_config()` - 10 edges
6. `key_pressed()` - 10 edges
7. `env` - 9 edges
8. `serve()` - 9 edges
9. `Mod` - 9 edges
10. `link_host()` - 9 edges

## Surprising Connections (you probably didn't know these)
- `restore_previous()` --references--> `Tunnel`  [INFERRED]
  src/ui.rs → src/tunnels.rs
- `State` --references--> `Tunnel`  [INFERRED]
  src/ui.rs → src/tunnels.rs
- `Mod` --references--> `State`  [INFERRED]
  src/lib.rs → src/ui.rs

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
Cohesion: 0.07
Nodes (15): Bridge, CONNECT_TIMEOUT, describe_connection_error(), forward_stream(), forwards_tcp_bytes_over_websocket_in_both_directions(), live_public_tunnel_answers_a_minecraft_status_ping(), proxy_connection(), read_varint() (+7 more)

### Community 8 - "build.yml"
Cohesion: 0.10
Nodes (19): runs-on, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR, HORIZON_API, HORIZON_SDK_BASE (+11 more)

### Community 11 - "steps"
Cohesion: 0.10
Nodes (21): steps, GAME, GH_TOKEN, MIXINS, NAME, PIN, SHA256, TAG (+13 more)

### Community 13 - "ui.rs"
Cohesion: 0.10
Nodes (35): char_typed(), close_rect(), delete_host(), draw(), draw_button(), entry_rect(), hostname_list_paginates_to_fit_the_modal(), input_rects() (+27 more)

### Community 14 - "tunnels.rs"
Cohesion: 0.17
Nodes (22): add_host(), config_keeps_saved_hosts_but_only_links_one(), custom_bind_ip_and_port_parse_and_persist(), DEFAULT_BIND_IP, deleting_an_inactive_hostname_keeps_the_current_link(), deleting_hostname_removes_its_row_and_active_selection(), FILE, format_tunnel() (+14 more)

## Knowledge Gaps
- **1 isolated node(s):** `mod-mineflared`
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 97 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `State` connect `ui.rs` to `tunnels.rs`, `tunnels.rs`?**
  _High betweenness centrality (0.038) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `State` (e.g. with `Mod` and `Tunnel`) actually correct?**
  _`State` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `mod-mineflared` to the rest of the system?**
  _1 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `bridge.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.06648936170212766 - nodes in this community are weakly interconnected._
- **Why does `Mod` connect `tunnels.rs` to `ui.rs`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Should `build.yml` be split into smaller, more focused modules?**
  _Cohesion score 0.09523809523809523 - nodes in this community are weakly interconnected._
- **Why does `steps` connect `steps` to `build.yml`?**
  _High betweenness centrality (0.019) - this node is a cross-community bridge._