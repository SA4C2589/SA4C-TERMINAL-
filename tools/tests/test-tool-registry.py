#!/usr/bin/env python3
"""Validate repository tool registry metadata without executing any tool."""
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
REGISTRY = ROOT / "tools" / "registry" / "registry.json"
ALLOWED_CATEGORIES = {"system", "files", "network", "developer", "packages", "environment", "utilities"}
INTEGRATION_STATES = {"standalone", "adapter-ready", "integrated", "unavailable", "failed"}
EXECUTION_INTERFACES = {"posix-shell", "android-process"}
EXECUTION_COMMANDS = {"sh", "python3", "android-process"}
COMMAND_NAME = re.compile(r"[A-Za-z0-9_.+-]+")
SEMVER = re.compile(r"\\d+\\.\\d+\\.\\d+")
REQUIRED = {"id", "name", "description", "version", "category", "entrypoint", "execution", "requirements", "permissions", "status"}


class RegistryValidationError(ValueError):
    """Raised when registry metadata violates the registry contract."""


def _require(condition, message):
    if not condition:
        raise RegistryValidationError(message)


def validate_registry(data, root=ROOT):
    """Validate registry data and ensure entrypoints resolve inside tools/."""
    _require(isinstance(data, dict), "registry must be an object")
    _require(type(data.get("schema_version")) is int and data["schema_version"] == 1, "unsupported schema_version")
    _require(isinstance(data.get("registry_version"), str) and re.fullmatch(r"\d+\.\d+\.\d+", data["registry_version"]), "registry_version must be semantic version x.y.z")
    tools = data.get("tools")
    _require(isinstance(tools, list) and tools, "tools must be a non-empty list")
    seen_ids, seen_entries = set(), set()
    for index, item in enumerate(tools):
        prefix = f"tools[{index}]"
        _require(isinstance(item, dict), f"{prefix} must be an object")
        missing = REQUIRED - item.keys()
        _require(not missing, f"{prefix} missing fields: {sorted(missing)}")
        for field in ("id", "name", "description", "version"):
            _require(isinstance(item[field], str) and item[field].strip(), f"{prefix}.{field} must be a non-empty string")
        if field == "version":
            _require(SEMVER.fullmatch(item[field]) is not None, f"{prefix}.version must be semantic version x.y.z")
        tool_id = item["id"]
        _require(re.fullmatch(r"[a-z][a-z0-9]*(?:[.-][a-z0-9]+)+", tool_id) is not None, f"invalid tool id: {tool_id}")
        _require(tool_id not in seen_ids, f"duplicate tool id: {tool_id}")
        seen_ids.add(tool_id)
        category = item["category"]
        _require(isinstance(category, str) and category in ALLOWED_CATEGORIES, f"invalid category: {category}")
        entrypoint = item["entrypoint"]
        _require(isinstance(entrypoint, str) and entrypoint.strip(), f"invalid entrypoint: {tool_id}")
        entry = pathlib.PurePosixPath(entrypoint)
        _require(not entry.is_absolute() and ".." not in entry.parts and "\\" not in entrypoint, f"unsafe entrypoint: {tool_id}")
        _require(len(entry.parts) >= 2 and entry.parts[0] == category, f"entrypoint outside category: {tool_id}")
        _require(entrypoint not in seen_entries, f"duplicate entrypoint: {entrypoint}")
        seen_entries.add(entrypoint)
        tools_root = (pathlib.Path(root) / "tools").resolve()
        actual = (tools_root / pathlib.Path(*entry.parts)).resolve()
        _require(actual != tools_root and tools_root in actual.parents, f"entrypoint escapes tools directory: {tool_id}")
        _require(actual.is_file(), f"entrypoint missing: {tool_id}: {entrypoint}")
        execution = item["execution"]
        _require(isinstance(execution, dict), f"execution must be an object: {tool_id}")
        interface = execution.get("interface")
        command = execution.get("command")
        _require(isinstance(interface, str) and interface in EXECUTION_INTERFACES, f"unsupported interface: {tool_id}")
        _require(isinstance(command, str) and command in EXECUTION_COMMANDS, f"unsupported execution command: {tool_id}")
        _require((interface == "android-process" and command == "android-process") or (interface == "posix-shell" and command in {"sh", "python3"}), f"incompatible execution interface/command: {tool_id}")
        _require(isinstance(item["requirements"], list), f"requirements must be a list: {tool_id}")
        for requirement in item["requirements"]:
            _require(isinstance(requirement, dict) and requirement.get("type") == "command", f"invalid requirement: {tool_id}")
            name = requirement.get("name")
            _require(isinstance(name, str) and COMMAND_NAME.fullmatch(name) is not None, f"requirement command missing or unsafe: {tool_id}")
            minimum_version = requirement.get("minimum_version")
            _require(minimum_version is None or (isinstance(minimum_version, str) and minimum_version.strip()), f"invalid minimum_version: {tool_id}")
        permissions = item["permissions"]
        _require(isinstance(permissions, dict), f"permissions must be an object: {tool_id}")
        _require(permissions.get("elevation") == "never", f"elevated tools are not permitted: {tool_id}")
        _require(all(isinstance(permissions.get(k), str) and permissions[k].strip() for k in ("network", "filesystem")), f"permission declarations incomplete: {tool_id}")
        status = item["status"]
        _require(isinstance(status, dict), f"status must be an object: {tool_id}")
        integration = status.get("integration")
        _require(isinstance(integration, str) and integration in INTEGRATION_STATES, f"invalid integration state: {tool_id}")
        _require(isinstance(status.get("distribution"), str) and status["distribution"].strip(), f"distribution status missing: {tool_id}")
        _require(isinstance(status.get("test_status"), str) and status["test_status"].strip(), f"test status missing: {tool_id}")
    return len(tools)


def main():
    data = json.loads(REGISTRY.read_text(encoding="utf-8"))
    count = validate_registry(data)
    print(f"PASS: validated {count} tool registry entr(y/ies)")


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        sys.exit(1)
