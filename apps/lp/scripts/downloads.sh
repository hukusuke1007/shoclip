#!/bin/bash
# ダウンロードの数を表示する。`--local` を付けると、手元でボタンを押した分を読む。
set -euo pipefail
cd "$(dirname "$0")/.."

echo "サイトのボタンが押された回数（日本時間）"
npx -y wrangler@4 d1 execute shoclip-lp "${1:---remote}" --command "
  SELECT button, page,
    SUM(count) FILTER (WHERE day = date('now', '+9 hours')) AS today,
    SUM(count) FILTER (WHERE day > date('now', '+9 hours', '-7 days')) AS week,
    SUM(count) AS total
  FROM downloads GROUP BY button, page ORDER BY total DESC"

echo "GitHub から受け取られた回数の合計（.dmg は人が、.tar.gz は curl での導入とアプリの更新が受け取る）"
gh api --paginate repos/hukusuke1007/shoclip/releases --jq '
  .[] | .tag_name as $tag | .assets[]
  | select(.name | test("\\.(dmg|tar\\.gz)$")) | [$tag, .name, .download_count] | @tsv'
