#!/bin/sh
# コードの中のコメントで lint を止めると、useEffect の禁止などをすり抜けられる。
# 例外は、理由を添えて .oxlintrc.json と .fallowrc.jsonc に書く。
cd "$(dirname "$0")/.." || exit 1
if git grep -nE --untracked '(oxlint|eslint)-disable|fallow-(ignore|override)|@ts-(ignore|nocheck)' -- 'apps/**/*.ts' 'apps/**/*.tsx'; then
  echo "lint を止めるコメントは使えません。例外は .oxlintrc.json か .fallowrc.jsonc に書いてください。" >&2
  exit 1
fi
