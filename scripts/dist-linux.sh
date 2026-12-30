#!/bin/sh
# Linux で配る .deb と、更新に付ける署名を作る。動かしている PC の CPU 向けになる。
#
# 更新の鍵は、環境変数で渡す（docs/RELEASE.md の「証明書と鍵」）。
set -eu
cd "$(dirname "$0")/.."
: "${TAURI_SIGNING_PRIVATE_KEY:?更新に付ける署名の鍵を渡してください}"
export CARGO_TARGET_DIR="$PWD/target/dist"
case "$(uname -m)" in
  x86_64) cpu=x64 ;;
  aarch64) cpu=arm64 ;;
  *)
    echo "$(uname -m) 向けには配っていません" >&2
    exit 1 ;;
esac

rm -rf "$CARGO_TARGET_DIR/release/bundle/deb"
pnpm --filter desktop tauri build --bundles deb --config '{"bundle":{"createUpdaterArtifacts":true}}'

# 名前に版を入れず、最新の版をいつも同じ URL で受け取れるようにする。
upload="$CARGO_TARGET_DIR/upload"
rm -rf "$upload"
mkdir "$upload"
cp "$CARGO_TARGET_DIR"/release/bundle/deb/*.deb "$upload/ShoClip-linux-$cpu.deb"
cp "$CARGO_TARGET_DIR"/release/bundle/deb/*.deb.sig "$upload/ShoClip-linux-$cpu.deb.sig"
ls "$upload"/*
