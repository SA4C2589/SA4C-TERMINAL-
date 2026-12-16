#!/usr/bin/env bash
# Generates YOUR signing keys. Run once, on your own machine. Never commit keys/private.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
OUT=keys/private
[[ ${1:-} == --dev ]] && OUT=keys/dev   # TEMPORARY mode used by CI: keys are committed to the repo (see docs/SECURITY-LATER.md)
mkdir -p "$OUT"
[[ -e $OUT/gpg-private.asc ]] && { echo "keys already exist in $OUT — refusing to overwrite"; exit 1; }

# 1) apt repository key (GPG, RSA 4096, no passphrase so CI can use it)
export GNUPGHOME; GNUPGHOME="$(mktemp -d)"; chmod 700 "$GNUPGHOME"
gpg --batch --passphrase '' --quick-generate-key "SA4C Repository <repo@sa4c.local>" rsa4096 sign never
KEYID="$(gpg --list-secret-keys --with-colons | awk -F: '/^sec/ {print $5; exit}')"
gpg --export "$KEYID" > packages/sa-keyring/sa4c.gpg
gpg --armor --export-secret-keys "$KEYID" > $OUT/gpg-private.asc
echo "$KEYID" > $OUT/gpg-key-id.txt
rm -rf "$GNUPGHOME"

# 2) bootstrap manifest key (ECDSA P-256) — the app embeds the PUBLIC half
openssl ecparam -name prime256v1 -genkey -noout -out $OUT/bootstrap-ec.pem
openssl ec -in $OUT/bootstrap-ec.pem -pubout -out keys/bootstrap-ec-pub.pem 2>/dev/null

[[ $OUT == keys/dev ]] && { echo "dev keys written to $OUT (public repo = NOT secret; temporary)"; exit 0; }
cat <<MSG

Done. Next:
  GitHub repo -> Settings -> Secrets and variables -> Actions, add:
    GPG_PRIVATE_KEY          = contents of $OUT/gpg-private.asc
    GPG_KEY_ID               = $KEYID
    BOOTSTRAP_EC_PRIVATE_KEY = contents of $OUT/bootstrap-ec.pem
  Commit (public, safe):  packages/sa-keyring/sa4c.gpg  and  keys/bootstrap-ec-pub.pem
  NEVER commit keys/private/. Keep a backup somewhere offline.
MSG
