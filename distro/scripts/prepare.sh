#!/usr/bin/env bash
# Rebrands a fresh termux-packages checkout for SA4C and injects our packages.
# usage: scripts/prepare.sh <path-to-termux-packages>
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TP="${1:?usage: prepare.sh <termux-packages dir>}"
# shellcheck disable=SC1091
source "$ROOT/config/sa4c.conf"
die() { echo "prepare: $*" >&2; exit 1; }

[[ $APP_PACKAGE =~ ^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)+$ ]] || die "invalid APP_PACKAGE: $APP_PACKAGE"
[[ $REPO_URL == https://* ]] || die "REPO_URL must be https://"
APT_URL="${REPO_URL}/repo"
[[ ${#APP_PACKAGE} -le 11 ]] || echo "WARN: APP_PACKAGE is longer than 'com.termux' (10 chars); some upstream patches/binaries assume the prefix length. Shorter names are safest." >&2

# 1) app package name (property name differs between termux-packages versions)
PROPS="$TP/scripts/properties.sh"
[[ -f $PROPS ]] || die "$PROPS not found"
if grep -qE '^TERMUX_APP__PACKAGE_NAME=' "$PROPS"; then
  sed -i -E "s|^(TERMUX_APP__PACKAGE_NAME=).*|\1\"$APP_PACKAGE\"|" "$PROPS"
elif grep -qE '^TERMUX_APP_PACKAGE=' "$PROPS"; then
  sed -i -E "s|^(TERMUX_APP_PACKAGE=).*|\1\"$APP_PACKAGE\"|" "$PROPS"
else
  die "could not find the app package variable in $PROPS — open it and set it manually"
fi
echo "ok: app package -> $APP_PACKAGE"

# 2) point default repo URLs at ours
grep -rlE 'packages(-cf)?\.termux\.(dev|org)' "$TP/packages/termux-tools" "$TP/scripts" 2>/dev/null \
  | xargs -r sed -i -E "s#https?://packages(-cf)?\.termux\.(dev|org)/apt/termux-main#${APT_URL}#g"

# 3) bootstrap uses our keyring instead of termux-keyring
sed -i 's/termux-keyring/sa-keyring/g' "$TP/scripts/generate-bootstraps.sh" || true

# 4) inject packages (with placeholders resolved)
for p in sa-core sa-keyring sa-editor; do
  rm -rf "$TP/packages/$p"; cp -r "$ROOT/packages/$p" "$TP/packages/$p"
  grep -rl '@REPO_URL@' "$TP/packages/$p" | xargs -r sed -i "s|@REPO_URL@|$REPO_URL|g"
done
[[ -f $ROOT/packages/sa-keyring/sa4c.gpg ]] || die "packages/sa-keyring/sa4c.gpg missing — run scripts/gen-keys.sh"

# 5) mirrors list shipped in sa-core
{
  echo "# name url   (first entry is the default; others are failover)"
  echo "primary $APT_URL"
  for m in $MIRRORS; do echo "${m%%|*} ${m#*|}"; done
} > "$TP/packages/sa-core/mirrors.list"
echo "ok: prepared $TP"
