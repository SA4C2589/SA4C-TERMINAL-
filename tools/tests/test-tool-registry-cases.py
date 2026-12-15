#!/usr/bin/env python3
"""Negative and positive contract tests for the SA4C tool registry validator."""
import copy
import importlib.util
import json
import pathlib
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


if __name__ == "__main__":
    unittest.main(verbosity=2)
