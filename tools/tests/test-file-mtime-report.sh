#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TOOL="$ROOT/tools/files/file-mtime-report.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
mkdir "$TMP/folder" "$TMP/folder/nested" "$TMP/empty"
printf 'old' > "$TMP/folder/old.txt"
printf 'new' > "$TMP/folder/new.txt"
printf 'nested' > "$TMP/folder/nested/ignored.txt"
touch -t 202001010000 "$TMP/folder/old.txt"
touch -t 202501010000 "$TMP/folder/new.txt"
ln -s "$TMP/folder/new.txt" "$TMP/folder/link.txt"
sh "$TOOL" "$TMP/folder" > "$TMP/report.out"
grep -q 'Regular files analyzed: 2' "$TMP/report.out"
FIRST=$(grep 'Z  ' "$TMP/report.out" | head -n 1)
case "$FIRST" in
  *"new.txt") ;;
  *) echo "FAIL: newest file not listed first: $FIRST" >&2; exit 1 ;;
esac
grep -q '2025-01-01T00:00:00Z' "$TMP/report.out"
if grep -q 'ignored\|link.txt' "$TMP/report.out"; then
  echo "FAIL: nested file or symlink included" >&2; exit 1
fi
sh "$TOOL" "$TMP/folder" 1 > "$TMP/limited.out"
grep -q 'additional files omitted' "$TMP/limited.out"
sh "$TOOL" "$TMP/empty" > "$TMP/empty.out"
grep -q 'no regular files found' "$TMP/empty.out"
if sh "$TOOL" "$TMP/folder" 0 >/dev/null 2>&1; then
  echo "FAIL: zero result limit accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/folder" invalid >/dev/null 2>&1; then
  echo "FAIL: invalid result limit accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/folder/old.txt" >/dev/null 2>&1; then
  echo "FAIL: regular file accepted as directory" >&2; exit 1
fi
ln -s "$TMP/folder" "$TMP/folder-link"
if sh "$TOOL" "$TMP/folder-link" >/dev/null 2>&1; then
  echo "FAIL: symlink directory accepted" >&2; exit 1
fi
echo "PASS: file modification-time report tests"
