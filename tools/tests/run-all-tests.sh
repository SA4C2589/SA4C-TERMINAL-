#!/bin/sh
# Run the standalone Tools System checks in a predictable order.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$ROOT"

run_step() {
  label=$1
  shift
  printf '\n== %s ==\n' "$label"
  "$@"
}

command -v python3 >/dev/null 2>&1 || {
  echo "ERROR: python3 is required to run the Tools System tests." >&2
  exit 127
}
command -v sh >/dev/null 2>&1 || {
  echo "ERROR: POSIX sh is required to run the Tools System tests." >&2
  exit 127
}

run_step "Registry metadata validation" python3 tools/tests/test-tool-registry.py
run_step "Registry contract tests" python3 tools/tests/test-tool-registry-cases.py
run_step "Environment Report" sh tools/tests/test-env-report.sh
run_step "Runtime Compatibility Probe" python3 tools/tests/test-runtime-compat-report.py
run_step "Go Runner" sh tools/tests/test-go-runner.sh
run_step "JSON Utility" sh tools/tests/test-json-tool.sh
run_step "Read-only File Inspector" sh tools/tests/test-file-inspect.sh
run_step "Read-only Directory Listing" sh tools/tests/test-dir-list.sh
run_step "Read-only File Name Search" sh tools/tests/test-file-search.sh
run_step "Read-only File Extension Analyzer" sh tools/tests/test-file-ext-report.sh
run_step "Read-only File Size Analyzer" sh tools/tests/test-file-size-report.sh
run_step "Read-only Permission Auditor" sh tools/tests/test-permission-audit.sh
run_step "Read-only SHA-256 File Hasher" sh tools/tests/test-file-hash.sh
run_step "Read-only File Line Counter" sh tools/tests/test-file-line-count.sh
run_step "Read-only Empty File Report" sh tools/tests/test-empty-file-report.sh
run_step "Read-only Hidden Entry Report" sh tools/tests/test-hidden-entry-report.sh
run_step "Read-only Symbolic Link Entry Report" sh tools/tests/test-symlink-entry-report.sh
run_step "Read-only File Modification-Time Report" sh tools/tests/test-file-mtime-report.sh
run_step "Read-only Directory Entry Counter" sh tools/tests/test-dir-entry-count.sh
run_step "Read-only Text Encoding Probe" sh tools/tests/test-text-encoding-probe.sh

printf '\n%s\n' "PASS: all standalone Tools System test groups completed."
