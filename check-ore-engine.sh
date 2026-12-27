#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD/buildenv"
p="$PWD/mite"
scratch="$(mktemp -d)"
data="$scratch/data/mite"
trap 'rm -rf "$scratch"' EXIT
unzip -q "$p/output/贝爷生存.hmod" 'data/mite/worldgen/*' -d "$scratch"
tc="$root/rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu"
export PATH="$tc/bin:$PATH" CARGO_HOME="$root/cargo" RUSTC="$tc/bin/rustc"
export CARGO_HTTP_TIMEOUT=12 CARGO_NET_RETRY=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
test -d "$root/horizon/crates/horizon-world/examples"
probe="$root/horizon/crates/horizon-world/examples/mite_ore_engine_probe.rs"
test ! -e "$probe"
trap 'rm -f "$probe"; rm -rf "$scratch"' EXIT
cp "$p/tools/ore-engine-probe.rs" "$probe"
cd "$root/horizon"
cargo run --locked -j 6 -p horizon-world --example mite_ore_engine_probe -- "$data"
