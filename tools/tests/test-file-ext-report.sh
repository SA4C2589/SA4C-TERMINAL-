#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TOOL="$ROOT/tools/files/file-ext-report.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
mkdir "$TMP/folder" "$TMP/folder/nested" "$TMP/empty"
printf 'a\n' > "$TMP/folder/a.TXT"
printf 'b\n' > "$TMP/folder/b.txt"
printf 'c\n' > "$TMP/folder/data.JSON"
printf 'd\n' > "$TMP/folder/.env"
printf 'e\n' > "$TMP/folder/README"
printf 'nested\n' > "$TMP/folder/nested/ignored.txt"
ln -s "$TMP/folder/a.TXT" "$TMP/folder/linked.txt"
sh "$TOOL" "$TMP/folder" > "$TMP/report.out"
grep -q 'Regular files analyzed: 5' "$TMP/report.out"
grep -q '\.txt *2' "$TMP/report.out"
grep -q '\.json *1' "$TMP/report.out"
grep -q '\[no extension\] *2' "$TMP/report.out"
if grep -q 'ignored' "$TMP/report.out"; then
  echo "FAIL: analyzer recursed into nested directory" >&2; exit 1
fi
sh "$TOOL" "$TMP/empty" > "$TMP/empty.out"
grep -q 'Regular files analyzed: 0' "$TMP/empty.out"
grep -q 'no regular files found' "$TMP/empty.out"
if sh "$TOOL" "$TMP/folder/a.TXT" > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: regular file accepted as directory" >&2; exit 1
fi
if sh "$TOOL" > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: missing argument accepted" >&2; exit 1
fi
echo "PASS: file extension analyzer tests"
