#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
TOOL="$ROOT/tools/files/empty-file-report.sh"
mkdir "$TMP/dir"
: > "$TMP/dir/empty.txt"
printf 'data' > "$TMP/dir/filled.txt"
mkdir "$TMP/dir/subdir"
: > "$TMP/dir/subdir/nested-empty.txt"
ln -s "$TMP/dir/empty.txt" "$TMP/dir/link"

out=$(sh "$TOOL" "$TMP/dir")
printf '%s\n' "$out" | grep -qx 'Empty regular files: 1'
printf '%s\n' "$out" | grep -qx 'empty.txt'
if printf '%s\n' "$out" | grep -q 'nested-empty.txt'; then
  echo "FAIL: recursive scan occurred" >&2; exit 1
fi
out=$(sh "$TOOL" "$TMP/dir" 1)
printf '%s\n' "$out" | grep -qx 'empty.txt'
if sh "$TOOL" "$TMP/dir" 0 >/dev/null 2>&1; then
  echo "FAIL: invalid limit accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/dir/empty.txt" >/dev/null 2>&1; then
  echo "FAIL: file accepted as directory" >&2; exit 1
fi
ln -s "$TMP/dir" "$TMP/dir-link"
if sh "$TOOL" "$TMP/dir-link" >/dev/null 2>&1; then
  echo "FAIL: symlink directory accepted" >&2; exit 1
fi
echo "PASS: empty-file report tests"
