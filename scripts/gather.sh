#!/bin/sh
# OS ごとに作ったファイルを、1つのリリースにまとめる。Linux の分を latest.json に足し、SHA256SUMS を作り直す。
#
# 使い方: scripts/gather.sh <ファイルを集めたフォルダ> <版>
set -eu
cd "$1"
version=$2
sha256sum -c SHA256SUMS
for pair in x86_64:x64 aarch64:arm64; do
  file="ShoClip-linux-${pair#*:}.deb"
  jq --arg platform "linux-${pair%:*}-deb" --rawfile signature "$file.sig" \
    --arg url "https://github.com/hukusuke1007/shoclip/releases/download/v$version/$file" \
    '.platforms[$platform] = {url: $url, signature: ($signature | rtrimstr("\n"))}' \
    latest.json >merged.json
  mv merged.json latest.json
  rm "$file.sig"
done
sha256sum -- *.dmg *.tar.gz *.deb >SHA256SUMS
cat SHA256SUMS
