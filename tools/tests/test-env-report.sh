#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
TOOL="$ROOT/tools/environment/env-report.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
sh -n "$TOOL"
OUTPUT=$(cd "$TMP" && SHELL="$TMP/private-shell" sh "$TOOL")
printf '%s\n' "$OUTPUT" | grep -q '^SA4C Environment Report$'
printf '%s\n' "$OUTPUT" | grep -q '^Shell: '
printf '%s\n' "$OUTPUT" | grep -q '^Dependency go '
printf '%s\n' "$OUTPUT" | grep -q '^Current directory: not disclosed$'
printf '%s\n' "$OUTPUT" | grep -q 'intentionally omits environment variables'
case "$OUTPUT" in
  *"$TMP"*) echo "FAIL: environment report exposed a private path" >&2; exit 1 ;;
esac
NO_SHELL_OUTPUT=$(cd "$TMP" && (unset SHELL; sh "$TOOL"))
printf '%s\n' "$NO_SHELL_OUTPUT" | grep -q '^Shell: unknownprintf '%s\n' 'PASS: environment report smoke and privacy tests'

printf '%s\n' 'PASS: environment report smoke and privacy tests'
