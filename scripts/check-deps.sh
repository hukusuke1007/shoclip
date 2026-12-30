#!/usr/bin/env bash
# 依存しているクレートの脆弱性、ライセンス、入手元を cargo-deny で調べる。決まりは deny.toml に書く。
#
# 脆弱性の一覧を取りに行くため、ネットワークが要る。
set -euo pipefail
cd "$(dirname "$0")/.."

version=0.22.3
case "$(uname -sm)" in
  "Darwin arm64")
    target=aarch64-apple-darwin
    sha256=be9bf38764d7b87998a27cd1897e507161bd6ac18fca12609cb292b6853ba4c9 ;;
  "Linux x86_64")
    target=x86_64-unknown-linux-musl
    sha256=f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c ;;
  "Linux aarch64")
    target=aarch64-unknown-linux-musl
    sha256=7058ed596d0c395c793f8b9da2a5f9c1701bcf80988bead0e3774b30fc15b68d ;;
  *)
    echo "この環境向けの cargo-deny は配布されていません。cargo install cargo-deny で入れて、cargo deny check を実行してください。" >&2
    exit 1 ;;
esac
name=cargo-deny-$version-$target
archive=target/tools/$name.tar.gz

if [ ! -f "$archive" ]; then
  mkdir -p target/tools
  curl -fsSL -o "$archive.part" \
    "https://github.com/EmbarkStudios/cargo-deny/releases/download/$version/$name.tar.gz"
  mv "$archive.part" "$archive"
fi
if command -v sha256sum >/dev/null; then sum=(sha256sum); else sum=(shasum -a 256); fi
echo "$sha256  $archive" | "${sum[@]}" -c - >/dev/null || {
  echo "$archive の内容が違います" >&2
  exit 1
}
tar -xzf "$archive" -C target/tools

"target/tools/$name/cargo-deny" --locked check
