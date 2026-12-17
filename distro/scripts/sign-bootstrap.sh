#!/usr/bin/env bash
# Writes manifest.json (sha256 + size per bootstrap zip) and signs it with ECDSA P-256.
# usage: scripts/sign-bootstrap.sh <dir-with-bootstrap-*.zip>
# env: BOOTSTRAP_EC_KEY_FILE (path to bootstrap-ec.pem)
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck disable=SC1091
source "$ROOT/config/sa4c.conf"
DIR="${1:?dir}"; KEY="$(realpath "${BOOTSTRAP_EC_KEY_FILE:?set BOOTSTRAP_EC_KEY_FILE}")"
cd "$DIR"
{
  printf '{\n  "app_package": "%s",\n  "created": "%s",\n  "files": [\n' "$APP_PACKAGE" "$(date -u +%FT%TZ)"
  first=1
  for z in bootstrap-*.zip; do
    [[ $first -eq 1 ]] || printf ',\n'; first=0
    printf '    {"name": "%s", "sha256": "%s", "size": %s}' "$z" "$(sha256sum "$z" | cut -d' ' -f1)" "$(stat -c %s "$z")"
  done
  printf '\n  ]\n}\n'
} > manifest.json
openssl dgst -sha256 -sign "$KEY" manifest.json | base64 -w0 > manifest.sig
echo "signed manifest.json ($(grep -c sha256 manifest.json) files)"
