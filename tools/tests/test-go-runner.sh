#!/bin/sh
# Offline tests for the Go runner; no real Go installation is required.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
RUNNER="$ROOT/tools/developer/go-runner.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM
mkdir -p "$TMP/bin" "$TMP/project"
: > "$TMP/project/main.go"
cat > "$TMP/bin/go" <<'MOCK'
#!/bin/sh
printf '%s\n' "$@" > "$GO_ARGS_FILE"
printf 'GOPROXY=%s\nGOSUMDB=%s\nGOTOOLCHAIN=%s\n' "$GOPROXY" "$GOSUMDB" "$GOTOOLCHAIN" > "$GO_ENV_FILE"
printf 'mock-go-ok\n'
MOCK
chmod +x "$TMP/bin/go"
export PATH="$TMP/bin:$PATH" GO_ARGS_FILE="$TMP/args" GO_ENV_FILE="$TMP/env"
sh "$RUNNER" help >/dev/null
sh "$RUNNER" run "$TMP/project/main.go" 'argument with spaces' --flag >/dev/null
grep -Fx 'run' "$GO_ARGS_FILE" >/dev/null
grep -Fx "$TMP/project/main.go" "$GO_ARGS_FILE" >/dev/null
grep -Fx 'argument with spaces' "$GO_ARGS_FILE" >/dev/null
grep -Fx -- '--flag' "$GO_ARGS_FILE" >/dev/null
grep -Fx 'GOPROXY=off' "$TMP/env" >/dev/null
grep -Fx 'GOSUMDB=off' "$TMP/env" >/dev/null
grep -Fx 'GOTOOLCHAIN=local' "$TMP/env" >/dev/null
sh "$RUNNER" run "$TMP/project" >/dev/null
grep -Fx "$TMP/project" "$GO_ARGS_FILE" >/dev/null
if sh "$RUNNER" run "$TMP/missing.go" >/dev/null 2>&1; then
  echo "FAIL: missing target was accepted" >&2; exit 1
fi
if sh "$RUNNER" run "$TMP/project/not-go.txt" >/dev/null 2>&1; then
  echo "FAIL: non-Go file was accepted" >&2; exit 1
fi
echo "PASS: Go runner wrapper and offline dependency tests"
