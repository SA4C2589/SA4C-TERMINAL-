#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TOOL="$ROOT/tools/files/permission-audit.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
mkdir "$TMP/folder" "$TMP/folder/nested"
printf 'x\n' > "$TMP/folder/public.txt"
chmod 666 "$TMP/folder/public.txt"
printf 'y\n' > "$TMP/folder/private.txt"
chmod 600 "$TMP/folder/private.txt"
printf 'nested\n' > "$TMP/folder/nested/hidden.txt"
ln -s "$TMP/folder/public.txt" "$TMP/folder/link"
sh "$TOOL" "$TMP/folder" > "$TMP/audit.out"
grep -q '0666  file       WORLD-WRITABLE,GROUP-WRITABLE' "$TMP/audit.out"
grep -q '0600  file       -' "$TMP/audit.out"
grep -q '0777  symlink    -' "$TMP/audit.out"
grep -q 'Group/world-writable entries: 1' "$TMP/audit.out"
if grep -q 'hidden.txt' "$TMP/audit.out"; then
  echo "FAIL: auditor recursed into nested directory" >&2; exit 1
fi
if sh "$TOOL" "$TMP/folder/public.txt" > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: regular file accepted as directory" >&2; exit 1
fi
if sh "$TOOL" > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: missing argument accepted" >&2; exit 1
fi
echo "PASS: permission audit tests"
