#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p upstream
cd upstream
test -s b0313.zip || curl -fLsS --retry 2 'https://codeload.github.com/XiaoYuOvO/MITE-ITE/zip/971a991bc88955318a3d692c16b6a03433e43f5a' -o b0313.zip
echo '4aa9f8b907d87a9471cd1ef1c5efc6a4fc81f278857dc49c639126c6d76dc6fc  b0313.zip' | sha256sum -c
unzip -oq b0313.zip
