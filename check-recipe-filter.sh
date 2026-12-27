#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD/buildenv"; p="$PWD/mite"; t="$(mktemp -d)"
tc="$root/rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu"
export PATH="$tc/bin:$PATH" CARGO_HOME="$root/cargo" RUSTC="$tc/bin/rustc" CARGO_HTTP_TIMEOUT=12 CARGO_NET_RETRY=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
mkdir -p "$root/horizon/crates/horizon-items/examples"
probe="$root/horizon/crates/horizon-items/examples/mite_recipe_filter_probe.rs"
test ! -e "$probe"
trap 'rm -f "$probe"; rm -rf "$t"' EXIT
cp "$p/tools/recipe-filter-engine-probe.rs" "$probe"
unzip -qo "$p/output/贝爷生存.hmod" 'data/*' -d "$t"
printf '{}\n' >"$t/items.json"
printf '["mite"]\n' >"$t/horizon-mod-content.json"
cd "$root/horizon"
cargo run --locked -j 5 -p horizon-items --example mite_recipe_filter_probe -- "$t"
