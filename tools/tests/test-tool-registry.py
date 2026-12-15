#!/usr/bin/env python3
"""Validate repository tool registry metadata without executing any tool."""
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
REGISTRY = ROOT / "tools" / "registry" / "registry.json"
ALLOWED_CATEGORIES = {"system", "files", "network", "developer", "packages", "environment", "utilities"}
REQUIRED = {"id", "name", "description", "version", "category", "entrypoint", "execution", "requirements", "permissions", "status"}


def main():
    data = json.loads(REGISTRY.read_text(encoding="utf-8"))
    assert data.get("schema_version") == 1, "unsupported schema_version"
    tools = data.get("tools")
    assert isinstance(tools, list), "tools must be a list"
    seen = set()
    for item in tools:
        missing = REQUIRED - item.keys()
        assert not missing, f"missing fields: {sorted(missing)}"
        tool_id = item["id"]
        assert re.fullmatch(r"[a-z][a-z0-9]*(?:[.-][a-z0-9]+)+", tool_id), f"invalid tool id: {tool_id}"
        assert tool_id not in seen, f"duplicate tool id: {tool_id}"
        seen.add(tool_id)
        assert item["category"] in ALLOWED_CATEGORIES, f"invalid category: {item['category']}"
        assert item["execution"].get("interface") in {"posix-shell", "android-process"}, f"unsupported interface: {tool_id}"
        entry = pathlib.PurePosixPath(item["entrypoint"])
        assert not entry.is_absolute() and ".." not in entry.parts, f"unsafe entrypoint: {tool_id}"
        assert entry.parts and entry.parts[0] in ALLOWED_CATEGORIES, f"entrypoint outside category: {tool_id}"
        actual = ROOT / "tools" / pathlib.Path(*entry.parts)
        assert actual.is_file(), f"entrypoint missing: {tool_id}: {actual}"
        assert item["status"].get("integration") in {"standalone", "adapter-ready", "integrated", "unavailable", "failed"}, f"invalid integration state: {tool_id}"
        assert isinstance(item["requirements"], list), f"requirements must be a list: {tool_id}"
    print(f"PASS: validated {len(tools)} tool registry entr(y/ies)")


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        sys.exit(1)
