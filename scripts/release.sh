#!/bin/sh
# 版を決めてタグを付ける。GitHub Actions が、リリースの下書きを作る（.github/workflows/release.yml）。
#
# 使い方: pnpm release 0.2.0
set -eu
cd "$(dirname "$0")/.."
stop() {
  echo "$1" >&2
  exit 1
}
version=${1-}
echo "$version" | grep -Eqx '[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?' || stop '使い方: pnpm release 0.2.0'
[ "$(git branch --show-current)" = main ] || stop 'main で実行してください。'
[ -z "$(git status --porcelain)" ] || stop 'コミットしていない変更があります。'
git fetch -q --tags origin main
[ "$(git rev-parse HEAD)" = "$(git rev-parse FETCH_HEAD)" ] || stop 'main が GitHub と揃っていません。'
if git rev-parse -q --verify "refs/tags/v$version" >/dev/null; then stop "v$version は、もうあります。"; fi

pnpm check

# アプリとコマンドの版は、ここの1行で決まる。
sed -i.bak "s/^version = .*/version = \"$version\"/" Cargo.toml
rm Cargo.toml.bak
cargo update --workspace --offline --quiet
if ! git diff --quiet; then git commit -qam "$version にする"; fi
git tag -a "v$version" -m "ShoClip $version"
git push -q --atomic origin main "v$version"
echo "v$version を付けました。下書きができたら、確かめて公開してください。"
echo "https://github.com/hukusuke1007/shoclip/releases"
