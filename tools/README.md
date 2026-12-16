# SA4C-TERMINAL Tools System

This directory is the independent home for reusable tools and the versioned integration contract used to connect them to the Android application.

## Scope and boundaries

- Focus on legitimate system administration, local development, diagnostics, file operations, and environment helpers.
- Keep tool implementations independent; use the central registry and the app adapter contract rather than creating duplicate command frameworks.
- Do not modify docs/DEVELOPMENT-TASK-LEDGER.md; the app's 120 development changes are owned by a separate workstream.
- Do not build APKs or change the main branch from this workstream.
- Inspect the latest second-edition commit and relevant paths before every change. Avoid files owned by other workstreams.
- Never claim a tool works or is integrated until its documented tests have actually been run.

## Layout

| Path | Responsibility |
|---|---|
| registry/ | Versioned tool catalog and registry contract |
| core/ | Tool Manager and app integration interface specifications |
| system/ | Read-only system and environment diagnostics |
| files/ | Safe local file inspection and management |
| network/ | Authorized network connectivity diagnostics |
| developer/ | Development helpers and language runners |
| packages/ | Package-manager discovery and safe wrappers |
| environment/ | Runtime and platform compatibility checks |
| utilities/ | General-purpose utilities and Android compatibility helpers |
| tests/ | Automated tests and test fixtures |
| docs/ | Architecture, design notes, and compatibility notes |

## Available tools

- [Go Language Runner](developer/GO-RUNNER.md): standalone wrapper for a preinstalled Go toolchain. Registered as standalone; not yet invoked through the Android app Tool Manager.
- [Environment Report](environment/ENV-REPORT.md): read-only platform and dependency report. Registered as standalone; no app integration yet.
- [Runtime Compatibility Probe](tests/RUNTIME-COMPATIBILITY.md): read-only Python, shell, Android/PRoot marker, and filesystem capability snapshot; diagnostic helper, not a device certification.
- [JSON Checker and Formatter](utilities/JSON-TOOL.md): validates or formats JSON without modifying the source file. Registered as standalone; no app integration yet.
- [Read-only File Inspector](files/FILE-INSPECT.md): reports metadata and previews a bounded amount of text from one regular file; rejects symlinks and non-regular files.
- [Read-only Directory Listing](files/DIR-LIST.md): lists bounded names and entry types from one directory without recursion or following symlinks.
- [Read-only File Name Search](files/FILE-SEARCH.md): finds case-insensitive filename substring matches in one directory, with bounded scanning and no recursion.
- [Read-only File Extension Analyzer](files/FILE-EXT-REPORT.md): summarizes regular-file counts by extension in one directory without reading contents or recursing.
- [Read-only File Size Analyzer](files/FILE-SIZE-REPORT.md): reports total size and largest regular files in one directory using metadata only.
- [Read-only Permission Auditor](files/PERMISSION-AUDIT.md): reports permission modes and group/world-writable flags without changing permissions.
- [Read-only SHA-256 File Hasher](files/FILE-HASH.md): computes a streaming digest for one regular file without modifying it; rejects symlinks.
- [Read-only File Line Counter](files/FILE-LINE-COUNT.md): counts bytes and logical lines in one regular file without printing contents; rejects symlinks.
- [Read-only Empty File Report](files/EMPTY-FILE-REPORT.md): lists zero-byte regular files in one directory using metadata only, with bounded non-recursive scanning.
- [Read-only Hidden Entry Report](files/HIDDEN-ENTRY-REPORT.md): lists hidden regular files and directories using metadata only, with bounded non-recursive scanning; standalone CI passed on Python 3.8, 3.12, and 3.13 (run #92).
- [Read-only Symbolic Link Entry Report](files/SYMLINK-ENTRY-REPORT.md): lists symbolic-link entry names without resolving targets; bounded, non-recursive and read-only.
- [Read-only File Modification-Time Report](files/FILE-MTIME-REPORT.md): lists regular files newest-first using UTC modification timestamps; metadata-only, bounded and non-recursive.
- [Read-only Directory Entry Counter](files/DIR-ENTRY-COUNT.md): counts immediate regular files, directories, symbolic links, and other entries using no-follow metadata; bounded and non-recursive.
- [Read-only Text Encoding Probe](files/TEXT-ENCODING-PROBE.md): checks a bounded file prefix for common BOMs, UTF-8 validity, and binary-like markers without printing content.

## Registry and integration

- The authoritative catalog is registry/registry.json.
- Required metadata and lifecycle states are defined in registry/REGISTRY-CONTRACT.md.
- The Android boundary and execution policy are defined in core/TOOL-INTEGRATION-INTERFACE.md.
- Architecture audit and integration sequence are in docs/ARCHITECTURE.md.
- Initial Android Tool Manager implementation and its current host-integration boundary are documented in docs/ANDROID-TOOL-MANAGER.md.
- Unified test suite: sh tools/tests/run-all-tests.sh
- Test coverage and limitations: tools/tests/README.md
- Registry validation: python3 tools/tests/test-tool-registry.py
- Environment report tests: sh tools/tests/test-env-report.sh
- Runtime compatibility tests: python3 tools/tests/test-runtime-compat-report.py
- Go runner tests: sh tools/tests/test-go-runner.sh
- JSON utility tests: sh tools/tests/test-json-tool.sh
- File inspector tests: sh tools/tests/test-file-inspect.sh
- Directory listing tests: sh tools/tests/test-dir-list.sh
- File name search tests: sh tools/tests/test-file-search.sh
- File extension analyzer tests: sh tools/tests/test-file-ext-report.sh
- File size analyzer tests: sh tools/tests/test-file-size-report.sh
- Permission auditor tests: sh tools/tests/test-permission-audit.sh
- SHA-256 file hasher tests: sh tools/tests/test-file-hash.sh
- File line counter tests: sh tools/tests/test-file-line-count.sh
- Empty file report tests: sh tools/tests/test-empty-file-report.sh
- Hidden entry report tests: sh tools/tests/test-hidden-entry-report.sh
- Symbolic link entry report tests: sh tools/tests/test-symlink-entry-report.sh
- File modification-time report tests: sh tools/tests/test-file-mtime-report.sh
- Directory entry counter tests: sh tools/tests/test-dir-entry-count.sh
- Text encoding probe tests: sh tools/tests/test-text-encoding-probe.sh

The registry is metadata, not an authorization grant. The initial Android Tool Manager now validates registry metadata, dependencies, canonical paths, permission gates, and bounded output before delegating to an injected host runner. Android assets are packaged from tools/ and ToolAssetInstaller copies only declared entrypoints. The existing terminal dispatcher is not yet wired to the adapter; timeout enforcement remains the host runner's responsibility.

## Tool implementation checklist

1. Define purpose, supported platforms, inputs, outputs, and failure behavior.
2. Identify permissions and dependencies; prefer least privilege and read-only behavior by default.
3. Implement clear argument validation and safe handling of paths, process output, and user data.
4. Add automated tests for normal cases, invalid input, edge cases, and compatibility.
5. Document installation, usage, dependencies, limitations, and test commands.
6. Run tests in an appropriate environment and record exactly what was tested.
7. Commit only tool-owned paths to second-edition, after checking the branch head again.

## Security requirements

- No credential harvesting, data exfiltration, unauthorized access, stealth, persistence, or offensive attack functionality.
- Network utilities must be diagnostic and operate only on systems/networks the user is authorized to inspect.
- File utilities must validate paths and avoid destructive defaults; require explicit confirmation for destructive actions.
- Do not log secrets, tokens, private keys, or unnecessary personal data.
- Do not silently elevate privileges or execute downloaded code.

## Compatibility notes

SA4C-TERMINAL runs in an Android environment with Linux userspace compatibility layers. A tool must detect and document platform limitations rather than assume a conventional Linux kernel, root access, systemd, Docker, or unrestricted hardware access.


## Verified status

- Standalone Tools System suite: all 20 test groups passed on Python 3.8, 3.12, and 3.13 in GitHub Actions run [#49726721254](https://github.com/SA4C2589/SA4C-TERMINAL-/actions/runs/49726721254). The run validates the standalone tools suite; it is not an Android/PRoot device test.
- Registry: 16 positive/negative contract tests pass in the completed CI matrix. Android registry parsing has been tightened to enforce non-empty registries, strict string fields, semantic versions, category and entrypoint placement, unique entrypoints, compatible execution contracts, dependency declarations, permission elevation policy, and known lifecycle states. Android Tool Manager JVM tests passed in GitHub Actions run [49583513845](https://github.com/SA4C2589/SA4C-TERMINAL-/actions/runs/49583513845).
- Go runner: wrapper tests use a mock go executable; they do not compile a real Go program. Module proxy, checksum database, and toolchain auto-downloads are disabled during go run. The launched program is not sandboxed and may use the current user's permissions.
- Environment Report: smoke tests now also verify that the current directory path is not disclosed.
- JSON Checker and Formatter: input is read with a hard 10 MiB bound (including stdin); source files are never modified.
- File Inspector, Directory Listing, File Name Search, File Extension Analyzer, File Size Analyzer, Permission Auditor, SHA-256 File Hasher, and File Line Counter: standalone tools with bounded output/scanning where documented, no recursion, and read-only behavior. Directory Listing now caps scans at 5,000 entries as well as output at 500 entries.
- Android Tool Manager and Asset Installer: isolated code and Robolectric tests passed in GitHub Actions run 49542240046. The host must provide a version-check callback for version-constrained dependencies; otherwise those dependencies fail closed. The terminal dispatcher is not wired to the adapter, timeout-safe execution is still a host responsibility, and no tool is marked integrated.
- File Line Counter: tool and test group passed in the Python 3.8/3.12/3.13 CI matrix.
- Empty File Report: tool and test group passed in the Python 3.8/3.12/3.13 CI matrix.
- Hidden Entry Report: tool and test group passed in CI run [#92](https://github.com/SA4C2589/SA4C-TERMINAL-/actions/runs/49723866812), Python 3.8/3.12/3.13.
- Symbolic Link Entry Report: all 17 standalone test groups passed on Python 3.8, 3.12, and 3.13 in GitHub Actions run [#100](https://github.com/SA4C2589/SA4C-TERMINAL-/actions/runs/49724189317).
- File Modification-Time Report: standalone test coverage passed on Python 3.8, 3.12, and 3.13.
- Directory Entry Counter: included in the 20-group standalone suite; all three Python matrix jobs passed.
- Text Encoding Probe: included in the 20-group standalone suite; all three Python matrix jobs passed. It checks only a 64 KiB prefix and does not claim definitive encoding detection.
- Platform coverage: Linux CI does not prove Android/PRoot device compatibility. No APK build, on-device execution, or terminal-dispatcher integration has been completed.

## Execution security

See [Execution Security Boundaries](docs/EXECUTION-SECURITY-BOUNDARIES.md) for host trust boundaries, why dispatcher integration is deferred, and the outstanding Android/PRoot device validation checklist.
