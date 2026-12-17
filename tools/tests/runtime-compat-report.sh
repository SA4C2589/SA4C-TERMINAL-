#!/bin/sh
# Launch the read-only runtime compatibility report.
set -eu
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
exec python3 "$SCRIPT_DIR/runtime-compat-report.py" "$@"
