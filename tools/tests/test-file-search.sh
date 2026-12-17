#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TOOL="$ROOT/tools/files/file-search.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
mkdir "$TMP/folder" "$TMP/folder/nested"
printf 'secret contents\n' > "$TMP/folder/Report.TXT"
printf 'x\n' > "$TMP/folder/invoice-2026.pdf"
printf 'x\n' > "$TMP/folder/other.txt"
ln -s "$TMP/folder/Report.TXT" "$TMP/folder/report-link"
sh "$TOOL" "$TMP/folder" report > "$TMP/matches.out"
grep -q 'file       Report.TXT' "$TMP/matches.out"
grep -q 'symlink    report-link' "$TMP/matches.out"
if grep -q 'nested' "$TMP/matches.out"; then
  echo "FAIL: search recursed into subdirectory" >&2; exit 1
fi
sh "$TOOL" "$TMP/folder" invoice 1 > "$TMP/limited.out"
grep -q 'Matches shown: 1' "$TMP/limited.out"
if sh "$TOOL" "$TMP/folder" '' > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: empty query accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/folder/Report.TXT" report > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: regular file accepted as directory" >&2; exit 1
fi
if sh "$TOOL" "$TMP/folder" report 0 > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: zero result limit accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/folder" report invalid > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: invalid result limit accepted" >&2; exit 1
fi
echo "PASS: file name search tests"
