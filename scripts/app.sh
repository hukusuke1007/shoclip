#!/bin/sh
# 手元で確かめる .app を短時間で作り、動いているものと入れ替える。配布用は `pnpm build`。
# 録画中に動かすと、その録画は失われる。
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
if pkill -f "$running"; then
  while pgrep -f "$running" >/dev/null; do sleep 0.1; done
fi
open "$app"
