#!/usr/bin/env bash
# Runs INSIDE ghcr.io/termux/package-builder. Builds the package lists for each arch.
# env: PHASE=base|dev|all   ARCHS="aarch64 ..."
set -euo pipefail
cd /home/builder/termux-packages
PHASE="${PHASE:-base}"
lists=()
[[ $PHASE == base || $PHASE == all ]] && lists+=(/sa-config/packages.base)
[[ $PHASE == dev  || $PHASE == all ]] && lists+=(/sa-config/packages.dev)
mapfile -t PKGS < <(cat "${lists[@]}" | sed 's/#.*//' | awk 'NF' | awk '!s[$0]++')
for arch in $ARCHS; do
  echo "=== building ${#PKGS[@]} packages for $arch ==="
  ./build-package.sh -a "$arch" "${PKGS[@]}"
done
ls -lh output/*.deb | tail -n 20
