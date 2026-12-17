#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TOOL="$ROOT/tools/files/file-inspect.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
printf 'alpha\nbeta\ngamma\n' > "$TMP/sample.txt"
printf '\000\001\002' > "$TMP/binary.bin"
if sh "$TOOL" info "$TMP/sample.txt" >"$TMP/info.out"; then :; else echo "FAIL: info command" >&2; exit 1; fi
grep -q 'Type: regular file' "$TMP/info.out"
grep -q 'Size: 17 bytes' "$TMP/info.out"
sh "$TOOL" preview "$TMP/sample.txt" 5 >"$TMP/preview.out"
grep -q 'alpha' "$TMP/preview.out"
grep -q 'preview truncated at 5 bytes' "$TMP/preview.out"
if sh "$TOOL" preview "$TMP/binary.bin" >"$TMP/out" 2>"$TMP/err"; then
  echo "FAIL: binary preview unexpectedly succeeded" >&2; exit 1
fi
grep -q 'binary data' "$TMP/err"
if sh "$TOOL" info "$TMP/missing" >"$TMP/out" 2>"$TMP/err"; then
  echo "FAIL: missing file unexpectedly succeeded" >&2; exit 1
fi
if sh "$TOOL" info "$TMP" >"$TMP/out" 2>"$TMP/err"; then
  echo "FAIL: directory unexpectedly accepted" >&2; exit 1
fi
ln -s "$TMP/sample.txt" "$TMP/link.txt"
if sh "$TOOL" info "$TMP/link.txt" >"$TMP/out" 2>"$TMP/err"; then
  echo "FAIL: symlink unexpectedly accepted" >&2; exit 1
fi
if sh "$TOOL" preview "$TMP/sample.txt" 0 >"$TMP/out" 2>"$TMP/err"; then
  echo "FAIL: zero preview size unexpectedly accepted" >&2; exit 1
fi
if sh "$TOOL" invalid "$TMP/sample.txt" >"$TMP/out" 2>"$TMP/err"; then
  echo "FAIL: invalid action unexpectedly accepted" >&2; exit 1
fi
echo "PASS: file inspector tests"
