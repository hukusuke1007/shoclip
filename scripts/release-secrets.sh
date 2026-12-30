#!/bin/sh
# リリースに使う鍵を、GitHub の Environment「release」に登録する。値は画面に出さない。
# main と v* のタグで動いたワークフローだけが、鍵を読めるようにする。
# 証明書の書き出し方は docs/RELEASE.md の「鍵を GitHub に登録する」。
#
# 使い方: scripts/release-secrets.sh <書き出した証明書.p12>
set -eu
stop() {
  echo "$1" >&2
  exit 1
}
[ $# -eq 1 ] && [ -f "$1" ] || stop '使い方: scripts/release-secrets.sh <書き出した証明書.p12>'
keys="$HOME/.appstoreconnect"
repository=$(gh repo view --json nameWithOwner --jq .nameWithOwner)
# 無料プランの非公開リポジトリでは、Environment を使えない。
[ "$(gh repo view --json visibility --jq .visibility)" = PUBLIC ] || stop 'リポジトリを公開してから実行してください。'

printf '書き出すときに決めた、証明書のパスワード: '
trap 'stty echo 2>/dev/null || true' EXIT
stty -echo 2>/dev/null || true
IFS= read -r PASSWORD
stty echo 2>/dev/null || true
echo
export PASSWORD

# ほかの証明書が一緒に入っていたら登録しない。
subjects=$(/usr/bin/openssl pkcs12 -in "$1" -passin env:PASSWORD -nokeys 2>/dev/null |
  grep '^subject=' | grep -v 'Certification Authority\|Root CA') ||
  stop 'パスワードが違うか、証明書を読めません。'
if [ "$(echo "$subjects" | wc -l)" -ne 1 ] || ! echo "$subjects" | grep -q 'Developer ID Application'; then
  stop '「Developer ID Application」の証明書を1つだけ書き出してください。'
fi
/usr/bin/openssl pkcs12 -in "$1" -passin env:PASSWORD -nocerts -nodes 2>/dev/null | grep -q 'PRIVATE KEY' ||
  stop '秘密鍵が入っていません。「自分の証明書」から書き出してください。'

set -- "$1" "$keys"/private_keys/AuthKey_*.p8
[ $# -eq 2 ] && [ -f "$2" ] || stop "$keys/private_keys に、公証の鍵を1つだけ置いてください。"
notary=$2
key=$(basename "$notary" .p8)

environment="repos/$repository/environments/release"
echo '{"deployment_branch_policy":{"protected_branches":false,"custom_branch_policies":true}}' |
  gh api -X PUT "$environment" --silent --input -
allowed=$(gh api "$environment/deployment-branch-policies" --jq '.branch_policies[].name')
allow() {
  echo "$allowed" | grep -Fqx "$2" ||
    gh api -X POST "$environment/deployment-branch-policies" --silent -f type="$1" -f name="$2"
}
allow branch main
allow tag 'v*'

register() { gh secret set "$1" --env release --repo "$repository"; }
base64 <"$1" | register APPLE_CERTIFICATE
printf %s "$PASSWORD" | register APPLE_CERTIFICATE_PASSWORD
register APPLE_API_KEY_P8 <"$notary"
printf %s "${key#AuthKey_}" | register APPLE_API_KEY
tr -d '\n' <"$keys/issuer_id" | register APPLE_API_ISSUER
tr -d '\n' <"$HOME/.tauri/shoclip-updater.key" | register TAURI_SIGNING_PRIVATE_KEY
security find-generic-password -s shoclip-updater-key -w | tr -d '\n' | register TAURI_SIGNING_PRIVATE_KEY_PASSWORD
echo "$repository の release に7つ登録しました。"
