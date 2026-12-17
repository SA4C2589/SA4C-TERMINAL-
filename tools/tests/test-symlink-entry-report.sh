#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
TOOL="$ROOT/tools/files/symlink-entry-report.sh"
mkdir "$TMP/dir" "$TMP/target-dir"
: > "$TMP/dir/regular"
: > "$TMP/target-file"
ln -s "$TMP/target-file" "$TMP/dir/file-link"
ln -s "$TMP/target-dir" "$TMP/dir/dir-link"
ln -s "$TMP/missing-target" "$TMP/dir/broken-link"
out=$(sh "$TOOL" "$TMP/dir")
printf '%s\n' "$out" | grep -qx 'Symbolic links: 3'
printf '%s\n' "$out" | grep -F -x -q 'broken-link'
printf '%s\n' "$out" | grep -F -x -q 'dir-link'
printf '%s\n' "$out" | grep -F -x -q 'file-link'
if printf '%s\n' "$out" | grep -q 'regular\|target-file\|target-dir'; then
  echo "FAIL: regular file or target path disclosed" >&2; exit 1
fi
out=$(sh "$TOOL" "$TMP/dir" 2)
printf '%s\n' "$out" | grep -q 'additional links omitted'
if sh "$TOOL" "$TMP/dir" 0 >/dev/null 2>&1; then
  echo "FAIL: invalid limit accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/dir/regular" >/dev/null 2>&1; then
  echo "FAIL: file accepted as directory" >&2; exit 1
fi
ln -s "$TMP/dir" "$TMP/dir-link"
if sh "$TOOL" "$TMP/dir-link" >/dev/null 2>&1; then
  echo "FAIL: symlink directory accepted" >&2; exit 1
fi
echo "PASS: symlink-entry report tests"
