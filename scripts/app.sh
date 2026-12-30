#!/bin/sh
# 手元で確かめる .app を短時間で作り、動いているものと入れ替える。配布用は `pnpm build`。
set -e
cd "$(dirname "$0")/.."
pnpm --filter desktop tauri build --bundles app -- --profile quick
app=target/quick/bundle/macos/ShoClip.app
# 仮の署名のままだと、作り直すたびに画面収録の許可が外れる。証明書があれば、許可が続くように署名する。
certificate=$(security find-identity -v -p codesigning | awk '/"Developer ID Application: /{print $2; exit}')
if [ -n "$certificate" ]; then
  codesign --force --options runtime --timestamp=none --sign "$certificate" "$app"
else
  echo "Developer ID の証明書がないので、画面収録の許可をやり直す必要があります。"
fi
# エージェントが起動した窓口（`shoclip mcp`）は、入れ替えた後もそのまま使えるので終わらせない。
running='/ShoClip\.app/Contents/MacOS/shoclip$'
# 録画の途中で終わらせると、その録画は失われる。書き終わるまで待つ。
is_recording() {
  pids=$(pgrep -d, -f "$running") && lsof -p "$pids" 2>/dev/null | grep -q '/recordings/'
}
if is_recording; then
  echo "録画中なので、終わるまで待ちます。"
  while is_recording; do sleep 1; done
fi
if pkill -f "$running"; then
  while pgrep -f "$running" >/dev/null; do sleep 0.1; done
fi
open "$app"
