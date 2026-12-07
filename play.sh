#!/usr/bin/env bash
# Start the "Mineflared Dev" instance in Easy Horizon. Extra arguments go to `play`,
# such as `--server 127.0.0.1:25570` or `--world Test`.
set -euo pipefail
easy-horizon play --instance mineflared-dev "$@"
