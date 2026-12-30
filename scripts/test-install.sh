#!/bin/bash
# install.sh を、偽の配布元と一時フォルダで試す。本物の「アプリケーション」には何も置かない。
set -eu
cd "$(dirname "$0")/.."
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
release="$root/release"
export HOME="$root/home" PATH="$root/bin:$PATH" ASKED="$root/asked"
mkdir -p "$release" "$root/bin" "$root/Applications" "$HOME"

check() {
  if ! eval "$2"; then
    echo "✘ $1" >&2
    cat "$root/output" >&2
    exit 1
  fi
  echo "✓ $1"
}

fake() {
  printf '#!/bin/sh\n%s\n' "$2" >"$root/bin/$1"
  chmod +x "$root/bin/$1"
}

# 動かす環境。OS、CPU、macOS の版。
on() {
  fake uname "case \$1 in -s) echo $1 ;; *) echo $2 ;; esac"
  fake sw_vers "echo ${3-}"
}

# 終了コードを返し、出力は output に残す。
install() { sh "$root/install.sh" "$@" >"$root/output" 2>&1; }

pack() {
  mkdir -p "$root/ShoClip.app/Contents/MacOS"
  printf '#!/bin/sh\necho "shoclip %s"\n' "$1" >"$root/ShoClip.app/Contents/MacOS/shoclip"
  chmod +x "$root/ShoClip.app/Contents/MacOS/shoclip"
  tar -czf "$release/ShoClip.app.tar.gz" -C "$root" ShoClip.app
  (cd "$release" && shasum -a 256 ShoClip.app.tar.gz >SHA256SUMS)
}

says() { grep -Fq -- "$1" "$root/output"; }
has() { [ "$("$command")" = "shoclip $1" ] && [ "$("$app/Contents/MacOS/shoclip")" = "shoclip $1" ]; }

sed -e "s|folder=/Applications|folder=$root/Applications|" -e "s|/etc/os-release|$root/os-release|" \
  install.sh >"$root/install.sh"
check '置き場所を、一時フォルダに変えた' '! cmp -s install.sh "$root/install.sh"'

fake curl 'for last; do :; done
while [ "$1" != -o ]; do shift; done
echo "$last" >>"$ASKED"
cp "'"$release"'/${last##*/}" "$2"'
fake sysctl 'exit 1'
app="$root/Applications/ShoClip.app"
command="$HOME/.local/bin/shoclip"

pack 0.1.0
for system in 'FreeBSD amd64' 'Linux x86_64' 'Darwin x86_64' 'Darwin arm64 13.7'; do
  # shellcheck disable=SC2086
  on $system
  check "$system では、何も置かずに理由を伝える" \
    '! install && says "ShoClip was not installed" && [ ! -e "$ASKED" ] && [ ! -e "$app" ] && [ ! -e "$command" ]'
done
check '古い macOS では、版を伝える' 'says "macOS 14 or later, and this Mac has 13.7"'

on Darwin arm64 14.0
check '公証のないものは入れない' '! install && says "signature" && [ ! -e "$app" ] && [ ! -e "$command" ]'
fake codesign 'case "$*" in *app.product.shoclip*subject.OU*notarized*) ;; *) exit 1 ;; esac'

check 'アプリと、その中へのリンクを置く' \
  'install && has 0.1.0 && [ "$(readlink "$command")" = "$app/Contents/MacOS/shoclip" ]'
check '開き方と、要る許可を伝える' 'says "open -a ShoClip" && says "permission to record the screen"'
check 'パスが通っていなければ、足す行を案内する' 'says "export PATH="'
check 'ほかのファイルは作らない' \
  '[ "$(find "$HOME" ! -type d)" = "$command" ] && [ "$(ls -A "$root/Applications")" = ShoClip.app ]'
check '最新の版を取りに行く' 'grep -q "/releases/latest/download/SHA256SUMS$" "$ASKED"'

pack 0.2.0
mkfifo "$root/hold"
bash -c 'exec -a "$1" cat' _ "$app/Contents/MacOS/shoclip" <>"$root/hold" >/dev/null &
running=$!
disown
trap 'kill "$running" 2>/dev/null || true; rm -rf "$root"' EXIT
sleep 0.2
check 'もう一度動かすと、新しい版になる' 'PATH="$HOME/.local/bin:$PATH" install && has 0.2.0 && ! says "export PATH="'
check '動いている ShoClip は終わらせず、開き直しを案内する' 'kill -0 "$running" && says "Quit it from the menu bar"'
kill "$running"

check '版を選べる' \
  'install --version 0.1.5 && grep -q "/releases/download/v0.1.5/ShoClip.app.tar.gz" "$ASKED" && says "open -a"'
check '知らない指定では止まる' '! install --nope && says "unknown option"'

pack 0.3.0
echo broken >>"$release/ShoClip.app.tar.gz"
check '中身が違うものは入れず、前の版を残す' '! install && says "checksum" && has 0.2.0'
rm "$release/ShoClip.app.tar.gz"
check '取れなければ、前の版を残す' '! install && says "could not download" && has 0.2.0'

pack 0.4.0
rm "$root/bin/codesign"
check '公証のないものには入れ替えない' '! install && says "signature" && has 0.2.0'
fake codesign 'exit 0'
rm "$command"
echo other >"$command"
check '別の shoclip は上書きせず、伝える' \
  'install && [ "$(cat "$command")" = other ] && says "was left alone" && [ "$("$app/Contents/MacOS/shoclip")" = "shoclip 0.4.0" ]'

rm -rf "$command" "$app"
chmod 500 "$root/Applications"
app="$HOME/Applications/ShoClip.app"
check '「アプリケーション」に書けなければ、ホームの下に置く' 'install && has 0.4.0'

rm -rf "$command" "$app"
sed '$d' "$root/install.sh" >"$root/cut.sh"
check '途中で切れたスクリプトは、何もしない' \
  'sh "$root/cut.sh" >"$root/output" 2>&1 && [ ! -s "$root/output" ] && [ ! -e "$command" ]'

# ここから Linux。apt には何もさせず、渡されたものを残す。
ubuntu() { printf 'ID=ubuntu\nVERSION_ID="%s"\nPRETTY_NAME="Ubuntu %s"\n' "$1" "$1" >"$root/os-release"; }
fake apt-get 'echo "apt-get $*" >>"$ASKED"
for last; do :; done
cp "$last" "$HOME/installed.deb"'
fake sudo 'echo sudo >>"$ASKED"; exec "$@"'
fake id 'echo 1000'
fake pgrep 'exit 1'
echo new >"$release/ShoClip-linux-x64.deb"
(cd "$release" && shasum -a 256 -- *.deb >SHA256SUMS)
on Linux x86_64

ubuntu 24.04
: >"$ASKED"
check '古い Ubuntu では、何も取らずに版を伝える' \
  '! install && says "Ubuntu 26.04 or later, and this is Ubuntu 24.04" && [ ! -s "$ASKED" ]'
ubuntu 26.04
check 'Ubuntu では、.deb を apt で入れる' \
  'install && [ "$(cat "$HOME/installed.deb")" = new ] && grep -q "^sudo" "$ASKED" && says "from your apps"'
check 'リンクは作らない' '[ ! -e "$command" ]'
fake id 'echo 0'
: >"$ASKED"
check 'root なら、sudo を使わない' 'install && ! grep -q "^sudo" "$ASKED"'
fake pgrep 'exit 0'
check '動いていれば、開き直しを案内する' 'install && says "Quit it from the top bar"'
rm "$HOME/installed.deb"
echo broken >>"$release/ShoClip-linux-x64.deb"
check '中身が違う .deb は、入れない' '! install && says "checksum" && [ ! -e "$HOME/installed.deb" ]'
on Linux riscv64
check '配っていない CPU では、そう伝える' '! install && says "no version for riscv64"'
