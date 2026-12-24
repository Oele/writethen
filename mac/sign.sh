#!/bin/bash
# Signs target/mac/WriteThen.app with the maker's certificate and has Apple approve it, so that macOS opens it
# without a warning. Only GitHub does this, for what it publishes, with these in the environment:
#   SIGN_KEY, SIGN_CERTIFICATE     the private key (PEM) and the "Developer ID Application" certificate (base64 of the .cer)
#   NOTARY_KEY, NOTARY_KEY_ID, NOTARY_ISSUER   the key for Apple's notary service (.p8) and what it is known by
# `sign.sh sign` before the application is tried, so that what is tried is what is published; `sign.sh approve` after.
set -euo pipefail
cd "$(dirname "$0")/.."
APP=target/mac/WriteThen.app
ZIP=target/mac/WriteThen.zip
umask 077
WORK=$(mktemp -d)
KEYCHAIN=$WORK/signing.keychain-db
end() {
  security delete-keychain "$KEYCHAIN" 2> /dev/null || true
  rm -f "$WORK/key.pem" "$WORK/certificate.cer" "$WORK/certificate.pem" "$WORK/both.p12" "$WORK/notary.p8" "$WORK/said.json"
}
trap end EXIT

sign() {
  local password
  password=$(openssl rand -hex 20)
  printf '%s\n' "$SIGN_KEY" > "$WORK/key.pem"
  printf '%s' "$SIGN_CERTIFICATE" | base64 --decode > "$WORK/certificate.cer"
  openssl x509 -inform DER -in "$WORK/certificate.cer" -out "$WORK/certificate.pem"
  openssl pkcs12 -export -inkey "$WORK/key.pem" -in "$WORK/certificate.pem" -out "$WORK/both.p12" -passout "pass:$password"
  security create-keychain -p "$password" "$KEYCHAIN"
  security unlock-keychain -p "$password" "$KEYCHAIN"
  security import "$WORK/both.p12" -k "$KEYCHAIN" -P "$password" -T /usr/bin/codesign > /dev/null
  security set-key-partition-list -S apple-tool:,apple: -s -k "$password" "$KEYCHAIN" > /dev/null
  # codesign looks for the certificates between this one and Apple's in the keychains of the list.
  # shellcheck disable=SC2046
  security list-keychains -d user -s "$KEYCHAIN" $(security list-keychains -d user | tr -d '"')
  codesign --force --options runtime --timestamp --keychain "$KEYCHAIN" --sign "Developer ID Application" "$APP"
  codesign --verify --strict --verbose=2 "$APP"
  codesign --display --verbose=2 "$APP" 2>&1 | grep -E '^(Authority|TeamIdentifier|Timestamp|flags|CodeDirectory)' || true
}

approve() {
  printf '%s\n' "$NOTARY_KEY" > "$WORK/notary.p8"
  local as=(--key "$WORK/notary.p8" --key-id "$NOTARY_KEY_ID" --issuer "$NOTARY_ISSUER")
  ditto -c -k --keepParent "$APP" "$ZIP"
  xcrun notarytool submit "$ZIP" "${as[@]}" --wait --timeout 15m --output-format json > "$WORK/said.json" || true
  local id status
  id=$(plutil -extract id raw -o - "$WORK/said.json")
  status=$(xcrun notarytool info "$id" "${as[@]}" --output-format json | plutil -extract status raw -o - -)
  echo "Apple says of $id: $status"
  case $status in
    Accepted) ;;
    "In Progress")
      # It is signed, and that is what goes out: macOS asks Apple itself when it is opened for the first time.
      echo "::warning::Apple has not approved this build yet"
      return ;;
    *) xcrun notarytool log "$id" "${as[@]}"; exit 1 ;;
  esac
  # The approval goes along with the application, for a Mac without a network.
  xcrun stapler staple "$APP"
  ditto -c -k --keepParent "$APP" "$ZIP"
  spctl --assess --type execute --verbose=2 "$APP"
}

case ${1:-} in
  sign) sign ;;
  approve) approve ;;
  *) echo "sign.sh sign|approve" >&2; exit 2 ;;
esac
