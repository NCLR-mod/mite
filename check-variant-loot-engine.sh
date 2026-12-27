#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD/buildenv"
p="$PWD/mite"
scratch="$(mktemp -d)"
tc="$root/rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu"
export PATH="$tc/bin:$PATH" CARGO_HOME="$root/cargo" RUSTC="$tc/bin/rustc"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_HTTP_TIMEOUT=12 CARGO_NET_RETRY=1
probe="$root/horizon/crates/horizon-world/examples/mite_variant_loot_engine_probe.rs"
test ! -e "$probe"
trap 'rm -f "$probe"; rm -rf "$scratch"' EXIT
unzip -q "$p/output/贝爷生存.hmod" 'data/*' -d "$scratch"
printf '{}\n' >"$scratch/items.json"
# Minimal vanilla damage tag needed by the test's asset-free engine context.
mkdir -p "$scratch/data/minecraft/tags/damage_type"
printf '{"replace":false,"values":["minecraft:fall","minecraft:stalagmite"]}\n' >"$scratch/data/minecraft/tags/damage_type/is_fall.json"
cp "$p/tools/variant-loot-engine-probe.rs" "$probe"
cd "$root/horizon"
cargo run --locked -j 6 -p horizon-world --example mite_variant_loot_engine_probe -- "$scratch"
