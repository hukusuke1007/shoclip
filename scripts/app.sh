#!/bin/sh
# 手元で確かめる .app を短時間で作り、動いているものと入れ替える。配布用は `pnpm build`。
# 録画中に動かすと、その録画は失われる。
set -e
cd "$(dirname "$0")/.."
pnpm --filter desktop tauri build --bundles app -- --profile quick
if pkill -x shoclip; then
  while pgrep -x shoclip >/dev/null; do sleep 0.1; done
fi
open target/quick/bundle/macos/ShoClip.app
