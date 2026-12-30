#!/bin/sh
# GitHub Actions の macOS で、署名の証明書と公証の鍵を使えるようにする。値は Secrets から環境変数で受け取る。
set -eu
keychain="$RUNNER_TEMP/signing.keychain-db"
certificate="$RUNNER_TEMP/certificate.p12"
password=$(uuidgen)
umask 077

printf %s "$APPLE_API_KEY_P8" >"$RUNNER_TEMP/notary.p8"
printf %s "$APPLE_CERTIFICATE" | base64 -D >"$certificate"
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 21600 "$keychain"
security unlock-keychain -p "$password" "$keychain"
security import "$certificate" -k "$keychain" -f pkcs12 -P "$APPLE_CERTIFICATE_PASSWORD" -T /usr/bin/codesign
rm "$certificate"
# codesign が、確認の画面を出さずに鍵を使えるようにする。
security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$keychain" >/dev/null
security list-keychains -d user -s "$keychain"

# 公開される記録に、証明書の名義とチーム ID を残さない。
security find-identity -p codesigning "$keychain" |
  sed -n 's/.*"\(Developer ID Application: \(.*\) (\(.*\))\)".*/\1\
\2\
\3/p' | sort -u | while IFS= read -r secret; do echo "::add-mask::$secret"; done
