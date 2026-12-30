#!/bin/sh
# 配る .dmg と、install.sh とアプリの更新に使うファイルを作り、署名と公証をする。準備は docs/RELEASE.md の
# 「証明書と鍵」。
set -eu
cd "$(dirname "$0")/.."
# 使用中のアプリ（target/quick）を書き換えない。
export CARGO_TARGET_DIR="$PWD/target/dist"
keys="$HOME/.appstoreconnect"

certificate() {
  security find-identity -v -p codesigning | sed -n 's/.*"\(Developer ID Application: .*\)"/\1/p' | head -1
}
export APPLE_SIGNING_IDENTITY="${APPLE_SIGNING_IDENTITY:-$(certificate)}"
export APPLE_API_KEY_PATH="${APPLE_API_KEY_PATH:-$(ls "$keys"/private_keys/AuthKey_*.p8 | head -1)}"
key=$(basename "$APPLE_API_KEY_PATH" .p8)
export APPLE_API_KEY="${APPLE_API_KEY:-${key#AuthKey_}}"
export APPLE_API_ISSUER="${APPLE_API_ISSUER:-$(cat "$keys/issuer_id")}"
# 更新に付ける署名の鍵。Apple の証明書とは別のもの。
export TAURI_SIGNING_PRIVATE_KEY="${TAURI_SIGNING_PRIVATE_KEY:-$HOME/.tauri/shoclip-updater.key}"
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD="${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-$(security find-generic-password -s shoclip-updater-key -w)}"

# CI=true で、.dmg を作る間に Finder のウィンドウを開かない。アプリの署名と公証は Tauri が行う。
CI=true pnpm --filter desktop tauri build --bundles app,dmg \
  --config '{"bundle":{"createUpdaterArtifacts":true}}'
app="$CARGO_TARGET_DIR/release/bundle/macos/ShoClip.app"
dmg=$(ls -t "$CARGO_TARGET_DIR"/release/bundle/dmg/*.dmg | head -1)
xcrun notarytool submit "$dmg" --wait \
  --key "$APPLE_API_KEY_PATH" --key-id "$APPLE_API_KEY" --issuer "$APPLE_API_ISSUER"
xcrun stapler staple "$dmg"

spctl -a -vv -t exec "$app"
spctl -a -vv -t open --context context:primary-signature "$dmg"

# install.sh と更新で受け取るアプリにも、公証の結果が付いているか。
opened=$(mktemp -d)
tar -xzf "$app.tar.gz" -C "$opened"
xcrun stapler validate "$opened/ShoClip.app"
# install.sh が受け付ける署名か。証明書のチームが変わると、誰も入れられなくなる。
codesign --verify --deep --strict --check-notarization \
  -R="$(sed -n "s/^ *-R='\(.*\)'.*/\1/p" install.sh)" "$opened/ShoClip.app"
rm -r "$opened"

# GitHub Releases に載せるもの。名前に版を入れず、最新の版をいつも同じ URL で受け取れるようにする。
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
upload="$CARGO_TARGET_DIR/upload"
rm -rf "$upload"
mkdir "$upload"
cp "$dmg" "$upload/ShoClip.dmg"
cp "$app.tar.gz" "$upload"
# アプリが新しい版を調べるときに読む。
cat >"$upload/latest.json" <<JSON
{
  "version": "$version",
  "pub_date": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "platforms": {
    "darwin-aarch64": {
      "url": "https://github.com/hukusuke1007/shoclip/releases/download/v$version/ShoClip.app.tar.gz",
      "signature": "$(cat "$app.tar.gz.sig")"
    }
  }
}
JSON
# install.sh が、壊れていないかを確かめるのに使う。
(cd "$upload" && shasum -a 256 -- *.dmg *.tar.gz >SHA256SUMS)
ls "$upload"/*
