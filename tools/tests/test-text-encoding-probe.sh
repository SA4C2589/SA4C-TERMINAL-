#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TOOL="$ROOT/tools/files/text-encoding-probe.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
printf 'hello world\n' > "$TMP/utf8.txt"
printf '\357\273\277hello\n' > "$TMP/bom.txt"
printf '\377\376h\000i\000' > "$TMP/utf16.txt"
printf '\377\000\376\000' > "$TMP/binary.bin"
: > "$TMP/empty"
dd if=/dev/zero of="$TMP/large.bin" bs=65536 count=2 2>/dev/null
sh "$TOOL" "$TMP/utf8.txt" > "$TMP/out"
grep -q 'valid UTF-8 sample' "$TMP/out"
grep -q 'Sample complete: yes' "$TMP/out"
sh "$TOOL" "$TMP/bom.txt" | grep -q 'UTF-8 BOM'
sh "$TOOL" "$TMP/utf16.txt" | grep -q 'UTF-16 LE BOM'
sh "$TOOL" "$TMP/binary.bin" | grep -q 'binary-like sample'
sh "$TOOL" "$TMP/empty" | grep -q 'empty file'
sh "$TOOL" "$TMP/large.bin" > "$TMP/large.out"
grep -q 'Bytes inspected: 65536' "$TMP/large.out"
grep -q 'Sample complete: no' "$TMP/large.out"
ln -s "$TMP/utf8.txt" "$TMP/link"
if sh "$TOOL" "$TMP/link" >/dev/null 2>&1; then
  echo "FAIL: symlink accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP" >/dev/null 2>&1; then
  echo "FAIL: directory accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/missing" >/dev/null 2>&1; then
  echo "FAIL: missing file accepted" >&2; exit 1
fi
if sh "$TOOL" >/dev/null 2>&1; then
  echo "FAIL: missing argument accepted" >&2; exit 1
fi
echo "PASS: text encoding probe tests"
