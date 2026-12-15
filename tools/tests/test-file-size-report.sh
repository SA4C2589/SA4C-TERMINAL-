#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TOOL="$ROOT/tools/files/file-size-report.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
mkdir "$TMP/folder" "$TMP/folder/nested" "$TMP/empty"
printf '12345' > "$TMP/folder/big.bin"
printf 'abc' > "$TMP/folder/small.txt"
printf '1234567' > "$TMP/folder/larger.dat"
printf 'nested-data' > "$TMP/folder/nested/ignored.bin"
ln -s "$TMP/folder/larger.dat" "$TMP/folder/link.bin"
sh "$TOOL" "$TMP/folder" > "$TMP/report.out"
grep -q 'Regular files analyzed: 3' "$TMP/report.out"
grep -q 'Total size of analyzed files: 15 bytes' "$TMP/report.out"
FIRST=$(grep 'bytes  ' "$TMP/report.out" | head -n 1)
case "$FIRST" in
  *"larger.dat") ;;
  *) echo "FAIL: largest file not listed first: $FIRST" >&2; exit 1 ;;
esac
sh "$TOOL" "$TMP/folder" 1 > "$TMP/limited.out"
grep -q 'results limited to 1' "$TMP/limited.out"
if grep -q 'ignored' "$TMP/report.out"; then
  echo "FAIL: analyzer recursed into nested directory" >&2; exit 1
fi
sh "$TOOL" "$TMP/empty" > "$TMP/empty.out"
grep -q 'Regular files analyzed: 0' "$TMP/empty.out"
if sh "$TOOL" "$TMP/folder" 0 > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: zero result limit accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/folder" invalid > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: invalid result limit accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/folder/big.bin" > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: regular file accepted as directory" >&2; exit 1
fi
echo "PASS: file size analyzer tests"
