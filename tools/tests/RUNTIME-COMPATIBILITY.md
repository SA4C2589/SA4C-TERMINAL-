# Runtime Compatibility Probe

## Purpose
Provides a read-only snapshot of Python, POSIX shell, Android/PRoot environment
markers, and selected filesystem API capabilities. It is intended to help
identify which follow-up tests are appropriate on an Android/PRoot device.

## Usage
From the repository root:

    sh tools/tests/runtime-compat-report.sh
    sh tools/tests/runtime-compat-report.sh --json

## Safety and privacy
- Creates a short-lived temporary directory and sample file under the system
  temporary directory to probe file-descriptor APIs; automatic cleanup follows.
- Does not modify system configuration, install packages, access the network,
  or request elevated permissions.
- Reports only whether Android/PRoot marker variables are present; it never
  prints their values or other environment variables.
- Does not print user names, home directories, tokens, or private paths.

## Interpretation
- Android and PRoot markers are hints only. Their absence does not prove the
  runtime is not Android/PRoot, and their presence is not a full certification.
- Filesystem capability results describe the current Python/OS process only. The `symlink_open_no_follow` probe attempts a real symlink open with `O_NOFOLLOW`: `supported` means the link was rejected with the expected loop error, `followed` means the platform followed it despite the flag, `blocked` means it failed for another reason, and `unsupported` means the operation could not be exercised.
- `supported` means the local probe succeeded; `unsupported` means the
  operation was unavailable or rejected; `unknown` means it could not be
  established.
- A successful Linux CI run is not Android device validation.

## Tests
Run:

    python3 tools/tests/test-runtime-compat-report.py

The tests validate marker handling, privacy of marker values, report shape, and presence of the no-follow symlink capability result.
They do not emulate Android, PRoot, or device-specific filesystem behavior.
