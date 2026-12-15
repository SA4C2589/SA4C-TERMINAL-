#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TOOL="$ROOT/tools/utilities/json-tool.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
printf '%s\n' '{"z":1,"a":[true,false]}' > "$TMP/input.json"
cp "$TMP/input.json" "$TMP/original.json"
sh -n "$TOOL"
sh "$TOOL" check "$TMP/input.json" | grep -q '^Valid JSON:'
sh "$TOOL" format "$TMP/input.json" > "$TMP/formatted.json"
python3 - "$TMP/formatted.json" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf-8") as stream:
    value = json.load(stream)
assert value == {"z": 1, "a": [True, False]}
PY
cmp "$TMP/input.json" "$TMP/original.json"
printf '%s\n' '{"stdin":true}' | sh "$TOOL" check - | grep -q '^Valid JSON:'
printf '%s\n' '{"stdin":true}' | sh "$TOOL" format - | grep -q '"stdin": true'
printf '%s\n' '{"broken":' > "$TMP/bad.json"
if sh "$TOOL" check "$TMP/bad.json" >"$TMP/out" 2>"$TMP/err"; then
  echo "FAIL: malformed JSON was accepted" >&2; exit 1
fi
grep -q 'Invalid JSON:.*:1:' "$TMP/err"
if sh "$TOOL" check "$TMP/missing.json" >/dev/null 2>&1; then
  echo "FAIL: missing file was accepted" >&2; exit 1
fi
python3 - "$TMP/oversized.json" <<'PY'
import sys
with open(sys.argv[1], "wb") as stream:
    stream.truncate(10 * 1024 * 1024 + 1)
PY
if sh "$TOOL" check "$TMP/oversized.json" >"$TMP/out" 2>"$TMP/err"; then
  echo "FAIL: oversized JSON file was accepted" >&2; exit 1
fi
grep -q 'input exceeds 10485760 bytes' "$TMP/err"
if sh "$TOOL" check >/dev/null 2>&1; then
  echo "FAIL: invalid arguments were accepted" >&2; exit 1
fi
echo "PASS: JSON utility tests"
