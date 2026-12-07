#!/usr/bin/env bash
# Build this mod from source into the "Mineflared Dev" instance of Easy Horizon (dev mode).
# `easy-horizon` is Easy Horizon's launcher; `horizon-launcher` on PATH is upstream Horizon's.
set -euo pipefail
cd "$(dirname "$0")"
easy-horizon native-build . --instance mineflared-dev --trust-native-code "$@"
