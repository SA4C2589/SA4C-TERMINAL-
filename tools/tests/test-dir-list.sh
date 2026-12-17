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
python3 - "$ROOT/tools/files/dir-list.py" "$TMP/folder" <<'PY'
import contextlib
import importlib.util
import io
import sys
script, directory = sys.argv[1:]
spec = importlib.util.spec_from_file_location("dir_list", script)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
module.MAX_SCANNED = 2
output = io.StringIO()
with contextlib.redirect_stdout(output):
    assert module.main(["dir-list.py", directory]) == 0
assert "scan stopped at 2 entries" in output.getvalue()
PY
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
