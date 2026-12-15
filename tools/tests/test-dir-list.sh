#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TOOL="$ROOT/tools/files/dir-list.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
mkdir "$TMP/folder"
printf 'x\n' > "$TMP/folder/zeta.txt"
printf 'y\n' > "$TMP/folder/Alpha.txt"
mkdir "$TMP/folder/subdir"
ln -s "$TMP/folder/Alpha.txt" "$TMP/folder/link"
sh "$TOOL" "$TMP/folder" > "$TMP/list.out"
grep -q 'directory  subdir' "$TMP/list.out"
grep -q 'file       Alpha.txt' "$TMP/list.out"
grep -q 'symlink    link' "$TMP/list.out"
grep -q 'file       zeta.txt' "$TMP/list.out"
sh "$TOOL" "$TMP/folder" 2 > "$TMP/limited.out"
grep -q 'Entries shown: 2' "$TMP/limited.out"
grep -q 'listing truncated' "$TMP/limited.out"
if sh "$TOOL" "$TMP/folder/Alpha.txt" > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: regular file accepted as directory" >&2; exit 1
fi
if sh "$TOOL" "$TMP/folder/link" > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: symlink accepted as directory" >&2; exit 1
fi
if sh "$TOOL" "$TMP/folder" 0 > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: zero limit accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/folder" not-a-number > "$TMP/out" 2> "$TMP/err"; then
  echo "FAIL: invalid limit accepted" >&2; exit 1
fi
echo "PASS: directory listing tests"
