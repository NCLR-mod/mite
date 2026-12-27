#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
rust="$PWD/buildenv/rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin/rustc"
deps="$PWD/buildenv/horizon/target/fast/deps"
core="$(find "$deps" -name 'libhorizon_core-*.rlib' | head -n1)"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
"$rust" --edition=2024 -O -L "dependency=$deps" --extern "horizon_core=$core" --extern "serde_json=$(find "$deps" -name 'libserde_json-*.rlib' | head -n1)" mite/tools/density-benchmark.rs -o "$out/benchmark"
"$out/benchmark"
