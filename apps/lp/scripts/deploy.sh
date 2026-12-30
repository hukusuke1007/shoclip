#!/bin/bash
# 公式サイトを書き出して、Cloudflare Pages に公開する。初めの準備は README を見る。
set -euo pipefail
cd "$(dirname "$0")/.."

# 番号がないと、数えられないまま公開してしまう。
if ! grep -qE 'ANALYTICS_TOKEN: string = "[0-9a-f]{32}"' src/site.ts ||
  ! grep -qE '"database_id": "[0-9a-f-]{36}"' wrangler.jsonc; then
  echo "src/site.ts と wrangler.jsonc に、計測の番号を入れてください（README の「公開」）。" >&2
  exit 1
fi

pnpm build
npx -y wrangler@4 d1 migrations apply shoclip-lp --remote
npx -y wrangler@4 pages deploy --branch main
