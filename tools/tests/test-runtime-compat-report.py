#!/usr/bin/env python3
"""Unit tests for the runtime compatibility report."""
import importlib.util
import json
import os
import subprocess
import sys
import unittest

SCRIPT = os.path.join(os.path.dirname(__file__), "runtime-compat-report.py")
SPEC = importlib.util.spec_from_file_location("runtime_compat_report", SCRIPT)
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class RuntimeCompatibilityTests(unittest.TestCase):
    def test_android_markers_are_detected_without_exposing_values(self):
        report = MODULE.build_report({"ANDROID_ROOT": "/private/device/path"})
        self.assertEqual(report["platform"]["android_markers"], "detected")
        self.assertNotIn("/private/device/path", repr(report))

    def test_proot_markers_are_detected(self):
        report = MODULE.build_report({"PROOT_TMP_DIR": "/private/proot/path"})
        self.assertEqual(report["platform"]["proot_markers"], "detected")
        self.assertNotIn("/private/proot/path", repr(report))

    def test_absent_markers_are_not_assumed(self):
        report = MODULE.build_report({})
        self.assertEqual(report["platform"]["android_markers"], "not-detected")
        self.assertEqual(report["platform"]["proot_markers"], "not-detected")

    def test_report_contains_capability_fields(self):
        report = MODULE.build_report({})
        self.assertIn("scandir_fd", report["filesystem"])
        self.assertIn("stat_follow_symlinks_false", report["filesystem"])
        self.assertIn("o_nofollow_constant", report["filesystem"])
        self.assertIn("o_directory_constant", report["filesystem"])
        self.assertIn("symlink_open_no_follow", report["filesystem"])
        self.assertIn(report["filesystem"]["symlink_open_no_follow"],
                      ("supported", "unsupported", "blocked", "followed", "unknown"))

    def test_scope_does_not_claim_device_certification(self):
        report = MODULE.build_report({})
        self.assertIn("does not certify", report["scope"])

    def test_json_cli_outputs_parseable_report(self):
        result = subprocess.run(
            [sys.executable, SCRIPT, "--json"],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            universal_newlines=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        parsed = json.loads(result.stdout)
        self.assertIn("filesystem", parsed)

    def test_cli_rejects_unknown_arguments(self):
        result = subprocess.run(
            [sys.executable, SCRIPT, "--unknown"],
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            universal_newlines=True,
        )
        self.assertEqual(result.returncode, 2)


if __name__ == "__main__":
    unittest.main()
