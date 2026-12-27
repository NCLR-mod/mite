#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
unzip -p mite/output/贝爷生存.hmod mod.wasm > "$tmp/mod.wasm"
node mite/tools/smoke-furnace.cjs buildenv/nclr/ios/wasm-std/horizon-wasm-std-1.99.1.wasm "$tmp/mod.wasm"
