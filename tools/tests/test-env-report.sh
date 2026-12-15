#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/../.." && pwd)
TOOL="$ROOT/tools/environment/env-report.sh"
sh -n "$TOOL"
OUTPUT=$(sh "$TOOL")
printf '%s\n' "$OUTPUT" | grep -q '^SA4C Environment Report$'
printf '%s\n' "$OUTPUT" | grep -q '^Shell: '
printf '%s\n' "$OUTPUT" | grep -q '^Dependency go '
printf '%s\n' "$OUTPUT" | grep -q 'intentionally omits environment variables'
printf '%s\n' 'PASS: environment report smoke tests'
