#!/usr/bin/env python3
"""Read-only runtime capability probe for Android/PRoot/Linux compatibility.

The probe creates only a temporary directory and files under the system temp
location, then removes them automatically. It never changes system settings.
"""
from __future__ import print_function

import errno
import json
import os
import platform
import shutil
import sys
import tempfile


def _probe_filesystem_capabilities():
    results = {
        "scandir_fd": "unknown",
        "stat_follow_symlinks_false": "unknown",
        "o_nofollow_constant": "supported" if hasattr(os, "O_NOFOLLOW") else "unsupported",
        "o_directory_constant": "supported" if hasattr(os, "O_DIRECTORY") else "unsupported",
        "symlink_open_no_follow": "unknown",
        "directory_fd_identity": "unknown",
    }

    try:
        with tempfile.TemporaryDirectory(prefix="sa4c-compat-") as temp_dir:
            sample = os.path.join(temp_dir, "sample.txt")
            with open(sample, "w") as handle:
                handle.write("probe")
            link = os.path.join(temp_dir, "sample-link")
            try:
                os.symlink(sample, link)
                flags = os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0)
                try:
                    link_fd = os.open(link, flags)
                except OSError as exc:
                    results["symlink_open_no_follow"] = (
                        "supported" if exc.errno == errno.ELOOP
                        else "unsupported" if exc.errno in (errno.EINVAL, errno.ENOTSUP, errno.EOPNOTSUPP)
                        else "blocked"
                    )
                else:
                    os.close(link_fd)
                    results["symlink_open_no_follow"] = "followed"
            except (OSError, NotImplementedError):
                results["symlink_open_no_follow"] = "unsupported"
            directory_fd = os.open(
                temp_dir,
                os.O_RDONLY | getattr(os, "O_DIRECTORY", 0) | getattr(os, "O_NOFOLLOW", 0),
            )
            try:
                before = os.fstat(directory_fd)
                try:
                    entries = list(os.scandir(directory_fd))
                    results["scandir_fd"] = "supported"
                    if entries:
                        try:
                            entries[0].stat(follow_symlinks=False)
                            results["stat_follow_symlinks_false"] = "supported"
                        except (OSError, TypeError, NotImplementedError):
                            results["stat_follow_symlinks_false"] = "unsupported"
                except (OSError, TypeError, NotImplementedError):
                    results["scandir_fd"] = "unsupported"
                after = os.fstat(directory_fd)
                results["directory_fd_identity"] = (
                    "supported" if (before.st_dev, before.st_ino) == (after.st_dev, after.st_ino)
                    else "unstable"
                )
            finally:
                os.close(directory_fd)
    except (OSError, NotImplementedError) as exc:
        # Do not include paths or exception text: reports should remain private.
        results["probe_error"] = type(exc).__name__

    return results


def build_report(environ=None):
    env = os.environ if environ is None else environ
    android_markers = bool(env.get("ANDROID_ROOT") or env.get("ANDROID_DATA"))
    proot_markers = any(
        key in env for key in ("PROOT_TMP_DIR", "PROOT_LOADER", "PROOT_L2S_DIR")
    )
    shell_path = shutil.which("sh")
    python_ok = sys.version_info >= (3, 8)

    return {
        "report": "SA4C-TERMINAL Runtime Compatibility",
        "python": {
            "version": platform.python_version(),
            "minimum_3_8": "supported" if python_ok else "unsupported",
        },
        "platform": {
            "system": platform.system() or "unknown",
            "machine": platform.machine() or "unknown",
            "android_markers": "detected" if android_markers else "not-detected",
            "proot_markers": "detected" if proot_markers else "not-detected",
            "detection_note": "Environment markers are hints, not proof of Android or PRoot execution.",
        },
        "commands": {
            "posix_sh": "available" if shell_path else "missing",
            "python3": "available" if shutil.which("python3") else "missing",
        },
        "filesystem": _probe_filesystem_capabilities(),
        "scope": "Capability probe only; this does not certify Android device or PRoot compatibility.",
    }


def main():
    report = build_report()
    if len(sys.argv) > 1 and sys.argv[1] == "--json":
        print(json.dumps(report, indent=2, sort_keys=True))
        return 0
    if len(sys.argv) > 1:
        print("Usage: runtime-compat-report.py [--json]", file=sys.stderr)
        return 2

    print(report["report"])
    print("-------------------------------")
    print("Python: {} ({})".format(report["python"]["version"], report["python"]["minimum_3_8"]))
    for section in ("platform", "commands", "filesystem"):
        print("{}:".format(section.capitalize()))
        for key, value in report[section].items():
            print("  {}: {}".format(key.replace("_", " "), value))
    print(report["scope"])
    return 0


if __name__ == "__main__":
    sys.exit(main())
