#!/usr/bin/env bash
# specs/ の TLA+ の仕様を TLC で検査する。Java が必要。
#
# <名前>.cfg は成功し、<名前>.broken*.cfg は条件に違反しなければならない。
set -euo pipefail
cd "$(dirname "$0")/.."

version=1.7.4
sha256=936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88
jar=target/tools/tla2tools-$version.jar

if [ ! -f "$jar" ]; then
  mkdir -p target/tools
  curl -fsSL -o "$jar.part" \
    "https://github.com/tlaplus/tlaplus/releases/download/v$version/tla2tools.jar"
  mv "$jar.part" "$jar"
fi
if command -v sha256sum >/dev/null; then sum=(sha256sum); else sum=(shasum -a 256); fi
echo "$sha256  $jar" | "${sum[@]}" -c - >/dev/null || {
  echo "$jar の内容が違います" >&2
  exit 1
}

failed=0
for config in specs/*.cfg; do
  name=$(basename "$config" .cfg)
  module=${name%%.*}
  log=target/tools/$name.log
  code=0
  java -XX:+UseParallelGC -cp "$jar" tlc2.TLC -workers auto -deadlock \
    -metadir "target/tools/states/$name" -config "$config" "specs/$module.tla" \
    >"$log" 2>&1 || code=$?

  # 12 は不変条件、13 は時相の条件の違反。それ以外は仕様の書き間違いなど。
  case "$name:$code" in
    *.broken*:12 | *.broken*:13) echo "ok   ${name}（期待どおり違反を検出）" ;;
    *.broken*) echo "NG   ${name}（違反を検出できない。終了コード ${code}）"; failed=1 ;;
    *:0) echo "ok   ${name}（$(grep -oE '[0-9,]+ distinct states found' "$log" | tail -1)）" ;;
    *) echo "NG   ${name}（終了コード ${code}）"; tail -40 "$log"; failed=1 ;;
  esac
done
exit $failed
