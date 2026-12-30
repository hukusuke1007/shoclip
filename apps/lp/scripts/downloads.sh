#!/bin/sh
# リリースのファイルごとに、GitHub から受け取られた回数を表示する。.dmg は人が、.app.tar.gz は curl での導入と
# アプリの更新が、.deb はそのどちらもが受け取る。
set -eu
gh api --paginate repos/hukusuke1007/shoclip/releases --jq '
  .[] | .tag_name as $tag | .assets[]
  | select(.name | test("\\.(dmg|tar\\.gz|deb)$")) | [$tag, .name, .download_count] | @tsv'
