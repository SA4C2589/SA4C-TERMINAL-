#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
TOOL="$ROOT/tools/files/hidden-entry-report.sh"
mkdir "$TMP/dir"
: > "$TMP/dir/.hidden-file"
mkdir "$TMP/dir/.hidden-dir"
: > "$TMP/dir/.hidden-dir/nested"
: > "$TMP/dir/visible"
ln -s "$TMP/dir/.hidden-file" "$TMP/dir/.hidden-link"
out=$(sh "$TOOL" "$TMP/dir")
printf '%s\n' "$out" | grep -qx 'Hidden entries: 2'
printf '%s\n' "$out" | grep -F -x -q '.hidden-file [file]'
printf '%s\n' "$out" | grep -F -x -q '.hidden-dir [directory]'
if printf '%s\n' "$out" | grep -q 'nested\|hidden-link\|visible'; then
  echo "FAIL: recursive scan or symlink/visible entry included" >&2; exit 1
fi
out=$(sh "$TOOL" "$TMP/dir" 1)
printf '%s\n' "$out" | grep -q 'additional matches omitted'
if sh "$TOOL" "$TMP/dir" 0 >/dev/null 2>&1; then
  echo "FAIL: invalid limit accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/dir/.hidden-file" >/dev/null 2>&1; then
  echo "FAIL: file accepted as directory" >&2; exit 1
fi
ln -s "$TMP/dir" "$TMP/dir-link"
if sh "$TOOL" "$TMP/dir-link" >/dev/null 2>&1; then
  echo "FAIL: symlink directory accepted" >&2; exit 1
fi
echo "PASS: hidden-entry report tests"
