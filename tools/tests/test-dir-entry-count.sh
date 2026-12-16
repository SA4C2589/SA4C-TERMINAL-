#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TOOL="$ROOT/tools/files/dir-entry-count.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
mkdir "$TMP/folder" "$TMP/folder/nested"
printf 'x' > "$TMP/folder/file.txt"
ln -s "$TMP/folder/file.txt" "$TMP/folder/link"
ln -s "$TMP/folder/nested" "$TMP/folder/dir-link"
sh "$TOOL" "$TMP/folder" > "$TMP/report.out"
grep -q '^Regular files: 1$' "$TMP/report.out"
grep -q '^Directories: 1$' "$TMP/report.out"
grep -q '^Symbolic links: 2$' "$TMP/report.out"
grep -q '^Other entries: 0$' "$TMP/report.out"
grep -q '^Classified total: 4$' "$TMP/report.out"
if sh "$TOOL" "$TMP/folder/file.txt" >/dev/null 2>&1; then
  echo "FAIL: regular file accepted as directory" >&2; exit 1
fi
ln -s "$TMP/folder" "$TMP/folder-link"
if sh "$TOOL" "$TMP/folder-link" >/dev/null 2>&1; then
  echo "FAIL: symlink directory accepted" >&2; exit 1
fi
sh "$TOOL" "$TMP/folder/nested" > "$TMP/empty.out"
grep -q '^Classified total: 0$' "$TMP/empty.out"
echo "PASS: directory entry count tests"
