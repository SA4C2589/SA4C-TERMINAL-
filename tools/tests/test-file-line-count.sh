#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
TOOL="$ROOT/tools/files/file-line-count.sh"

: > "$TMP/empty"
out=$(sh "$TOOL" "$TMP/empty")
printf '%s\n' "$out" | grep -qx 'Bytes: 0'
printf '%s\n' "$out" | grep -qx 'Lines: 0'

printf 'one\ntwo\n' > "$TMP/terminated"
out=$(sh "$TOOL" "$TMP/terminated")
printf '%s\n' "$out" | grep -qx 'Bytes: 8'
printf '%s\n' "$out" | grep -qx 'Lines: 2'

printf 'one\ntwo' > "$TMP/unclosed"
out=$(sh "$TOOL" "$TMP/unclosed")
printf '%s\n' "$out" | grep -qx 'Bytes: 7'
printf '%s\n' "$out" | grep -qx 'Lines: 2'

python3 - "$TMP/multichunk" <<'PY'
import sys
with open(sys.argv[1], "wb") as stream:
    stream.write(b"x" * (2 * 1024 * 1024 + 9) + b"\nlast")
PY
out=$(sh "$TOOL" "$TMP/multichunk")
printf '%s\n' "$out" | grep -qx 'Bytes: 2097166'
printf '%s\n' "$out" | grep -qx 'Lines: 2'

ln -s "$TMP/terminated" "$TMP/link"
if sh "$TOOL" "$TMP/link" >/dev/null 2>&1; then
  echo "FAIL: symlink accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP" >/dev/null 2>&1; then
  echo "FAIL: directory accepted" >&2; exit 1
fi
if sh "$TOOL" "$TMP/missing" >/dev/null 2>&1; then
  echo "FAIL: missing file accepted" >&2; exit 1
fi
before=$(cksum "$TMP/terminated")
sh "$TOOL" "$TMP/terminated" >/dev/null
after=$(cksum "$TMP/terminated")
[ "$before" = "$after" ]

echo "PASS: file line counter tests"
