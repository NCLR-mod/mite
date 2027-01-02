#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"; p="$root/mite"
sdk="$root/buildenv/tool-target-220/fast"; out="$root/buildenv/guest-target-220"
tc="$root/buildenv/rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu"
export CARGO_HOME="$root/buildenv/cargo" PATH="$tc/bin:$PATH" RUSTC="$tc/bin/rustc"
tool="$sdk/cargo-horizon-mod"
python3 "$p/tools/content.py"
python3 "$p/tools/check_progress.py"
"$tc/bin/rustc" --edition=2024 --test "$p/src/heat.rs" -o /tmp/mite-heat-tests
/tmp/mite-heat-tests
"$tc/bin/rustc" --edition=2024 --test "$p/src/moon_calendar.rs" -o /tmp/mite-calendar-tests
/tmp/mite-calendar-tests
"$tc/bin/rustc" --edition=2024 --test "$p/src/armor_rules.rs" -o /tmp/mite-armor-tests
/tmp/mite-armor-tests
"$tc/bin/rustc" --edition=2024 --test "$p/src/mining_rules.rs" -o /tmp/mite-mining-tests
/tmp/mite-mining-tests
"$tc/bin/rustc" --edition=2024 --test "$p/src/tool_progress_rules.rs" -o /tmp/mite-tool-progress-tests
/tmp/mite-tool-progress-tests
"$tc/bin/rustc" --edition=2024 --test "$p/src/dragon_rules.rs" -o /tmp/mite-dragon-tests
/tmp/mite-dragon-tests
"$tc/bin/rustc" --edition=2024 --test "$p/src/restoration_rules.rs" -o /tmp/mite-restoration-tests
/tmp/mite-restoration-tests
"$tc/bin/rustc" --edition=2024 --test "$p/src/enchant_screen_layout.rs" -o /tmp/mite-enchant-layout-tests
/tmp/mite-enchant-layout-tests
"$tc/bin/rustc" --edition=2024 --test "$p/src/recipe_match.rs" -o /tmp/mite-recipe-match-tests
/tmp/mite-recipe-match-tests
cd "$p"
export HORIZON_BUILD_ROOT="$out" HORIZON_MOD_LINK=member RUSTC_WRAPPER="$tool" CARGO_TARGET_DIR="$out" RUSTC_BOOTSTRAP=1 HORIZON_STD_ARTIFACTS="$out/std-artifacts" CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
export HORIZON_MOD_LLD="$tc/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld" CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER="$tool"
export RUSTFLAGS='-Crelocation-model=pic -Zshare-generics=n -Zdefault-visibility=hidden --cfg=horizon_shared_artifacts_v3'
export HORIZON_GROUP_WRAPPER="$(python3 -c 'import json,os; print(json.dumps({"mite":{"id":"mite","version":"0.4.87","stage":os.getcwd(),"registrations":"","points":"[]","provided":""}}))')"
cargo build --offline -j 1 --lib --target wasm32-unknown-unknown --profile horizon-wasm -Zbuild-std=std,panic_abort --config 'profile.horizon-wasm.inherits="release"' --config 'profile.horizon-wasm.opt-level=2' --config 'profile.horizon-wasm.panic="abort"' --config 'profile.horizon-wasm.codegen-units=16' --config 'profile.horizon-wasm.build-override.codegen-units=1'
std="$root/buildenv/nclr/ios/wasm-std/horizon-wasm-std-1.99.1.wasm"
(cd tools && python3 retarget-std.py "$std" "$out/wasm32-unknown-unknown/horizon-wasm/mite.wasm" ../relinked.wasm)
python3 tools/package.py "$out"
python3 tools/check.py
unset HORIZON_GROUP_WRAPPER HORIZON_MOD_LINK RUSTC_WRAPPER CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER
"$tool" horizon-mod check output/贝爷生存.hmod --json
if [ -x "$sdk/nclr-wasm-verify" ]; then "$sdk/nclr-wasm-verify" "$(dirname "$std")" --load-only output/贝爷生存.hmod; else echo "nclr-wasm-verify not built; skipped"; fi

