#!/usr/bin/env python3
"""Negative and positive contract tests for the SA4C tool registry validator."""
import copy
import importlib.util
import json
import pathlib
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
VALIDATOR = pathlib.Path(__file__).with_name("test-tool-registry.py")
spec = importlib.util.spec_from_file_location("tool_registry_validator", VALIDATOR)
validator = importlib.util.module_from_spec(spec)
spec.loader.exec_module(validator)
BASE = json.loads((ROOT / "tools/registry/registry.json").read_text(encoding="utf-8"))


class RegistryContractTests(unittest.TestCase):
    def test_repository_registry_is_valid(self):
        self.assertEqual(validator.validate_registry(BASE), len(BASE["tools"]))

    def assert_invalid(self, mutate, expected):
        data = copy.deepcopy(BASE)
        mutate(data)
        with self.assertRaisesRegex(validator.RegistryValidationError, expected):
            validator.validate_registry(data)

    def test_rejects_duplicate_ids(self):
        self.assert_invalid(lambda d: d["tools"].append(copy.deepcopy(d["tools"][0])), "duplicate tool id")

    def test_rejects_duplicate_entrypoints(self):
        self.assert_invalid(lambda d: d["tools"][1].update(category="developer", entrypoint=d["tools"][0]["entrypoint"]), "duplicate entrypoint")

    def test_rejects_parent_traversal(self):
        self.assert_invalid(lambda d: d["tools"][0].update(entrypoint="developer/../../outside.sh"), "unsafe entrypoint")

    def test_rejects_wrong_category_directory(self):
        self.assert_invalid(lambda d: d["tools"][0].update(entrypoint="environment/go-runner.sh"), "outside category")

    def test_rejects_missing_entrypoint(self):
        self.assert_invalid(lambda d: d["tools"][0].update(entrypoint="developer/missing.sh"), "entrypoint missing")

    def test_rejects_unsupported_interface(self):
        self.assert_invalid(lambda d: d["tools"][0]["execution"].update(interface="arbitrary"), "unsupported interface")

    def test_rejects_elevation(self):
        self.assert_invalid(lambda d: d["tools"][0]["permissions"].update(elevation="required"), "elevated tools")

    def test_rejects_unknown_integration_state(self):
        self.assert_invalid(lambda d: d["tools"][0]["status"].update(integration="magic"), "invalid integration state")

    def test_rejects_malformed_requirements(self):
        self.assert_invalid(lambda d: d["tools"][0].update(requirements=[{"type": "url"}]), "invalid requirement")

    def test_rejects_invalid_registry_version(self):
        self.assert_invalid(lambda d: d.update(registry_version="latest"), "semantic version")

    def test_rejects_boolean_schema_version(self):
        self.assert_invalid(lambda d: d.update(schema_version=True), "schema_version")

    def test_rejects_invalid_tool_version(self):
        self.assert_invalid(lambda d: d["tools"][0].update(version="stable"), "semantic version")

    def test_rejects_unsafe_requirement_command(self):
        self.assert_invalid(lambda d: d["tools"][0]["requirements"][0].update(name="../sh"), "unsafe")

    def test_rejects_incompatible_execution_pair(self):
        self.assert_invalid(lambda d: d["tools"][0]["execution"].update(interface="android-process"), "incompatible execution")

    def test_rejects_symlink_escape(self):
        data = copy.deepcopy(BASE)
        with tempfile.TemporaryDirectory() as temporary:
            root = pathlib.Path(temporary)
            tools_root = root / "tools"
            tools_root.mkdir()
            for item in data["tools"]:
                target = tools_root / item["entrypoint"]
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text("# fixture\\n", encoding="utf-8")
            outside = root / "outside.sh"
            outside.write_text("# outside fixture\\n", encoding="utf-8")
            entrypoint = tools_root / data["tools"][0]["entrypoint"]
            entrypoint.unlink()
            try:
                entrypoint.symlink_to(outside)
            except (NotImplementedError, OSError) as exc:
                self.skipTest(f"symlinks unavailable in this environment: {exc}")
            with self.assertRaisesRegex(validator.RegistryValidationError, "escapes tools directory"):
                validator.validate_registry(data, root=root)


if __name__ == "__main__":
    unittest.main(verbosity=2)
