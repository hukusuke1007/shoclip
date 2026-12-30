#!/usr/bin/env bash
# CI で、外から取ってくるコマンドを動かす。失敗するか2分で終わらなければ、3回までやり直す。
#
# 使い方: scripts/ci-install.sh <コマンド> [引数...]
set -uo pipefail
# 打ち切るときに子のプロセスもまとめて止められるよう、ジョブごとにグループを分ける。
set -m

limit=120
tries=3

run() {
  "$@" </dev/null &
  local job=$!
  (
    sleep "$limit"
    echo "${limit}秒で終わらないので打ち切ります" >&2
    # 普通に止めると、pnpm と Playwright は、sudo で動く apt-get が終わるまで待ち続ける。
    kill -KILL -- "-$job"
  ) &
  local timer=$!
  wait "$job"
  local status=$?
  kill -- "-$timer" 2>/dev/null
  wait "$timer" 2>/dev/null
  return "$status"
}

# 途中の apt-get を片付け、配布元を変える。取り終えたパッケージは残り、次はその続きから始まる。
reset_apt() {
  # sudo で動いているため、グループを止めても残る。
  sudo pkill -x apt-get
  while pgrep -x 'apt-get|dpkg' >/dev/null; do sleep 1; done
  sudo dpkg --configure -a
  # ランナーは Azure の配布元を最初に使う。apt は、応答がなければ次の配布元に移るが、遅いだけなら待ち続ける。
  sudo sed -i '/azure/d' /etc/apt/apt-mirrors.txt
}

for ((try = 1; try <= tries; try++)); do
  if ((try > 1)); then
    echo "やり直します（${try}/${tries}）" >&2
    if [ "$(uname)" = Linux ]; then reset_apt; fi
  fi
  run "$@" && exit 0
done
echo "${tries}回試しても終わりませんでした: $*" >&2
exit 1
