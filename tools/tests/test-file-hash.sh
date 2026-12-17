#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
TOOL="$ROOT/tools/files/file-hash.sh"
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT HUP INT TERM

printf 'SA4C checksum test\n' > "$TMP/input.txt"
EXPECTED=$(python3 -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$TMP/input.txt")
OUTPUT=$(sh "$TOOL" "$TMP/input.txt")
printf '%s\n' "$OUTPUT" | grep -F "$EXPECTED" >/dev/null

# Streaming path: hash a file larger than one read chunk.
python3 -c 'import sys; open(sys.argv[1],"wb").write(b"x" * (2 * 1024 * 1024 + 17))' "$TMP/large.bin"
LARGE_EXPECTED=$(python3 -c 'import hashlib,sys; h=hashlib.sha256(); f=open(sys.argv[1],"rb"); [h.update(b) for b in iter(lambda:f.read(65536),b"")]; print(h.hexdigest())' "$TMP/large.bin")
sh "$TOOL" "$TMP/large.bin" | grep -F "$LARGE_EXPECTED" >/dev/null

# A symlink to a regular file must not be followed.
ln -s "$TMP/input.txt" "$TMP/link"
if sh "$TOOL" "$TMP/link" >/dev/null 2>&1; then
  echo "FAIL: symlink was accepted" >&2
  exit 1
fi
if sh "$TOOL" "$TMP" >/dev/null 2>&1; then
  echo "FAIL: directory was accepted" >&2
  exit 1
fi
if sh "$TOOL" "$TMP/missing" >/dev/null 2>&1; then
  echo "FAIL: missing file was accepted" >&2
  exit 1
fi
if sh "$TOOL" >/dev/null 2>&1; then
  echo "FAIL: missing argument was accepted" >&2
  exit 1
fi
sh "$TOOL" --help | grep -F "Usage:" >/dev/null
echo "PASS: file hash tests"
