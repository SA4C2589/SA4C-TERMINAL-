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

- Go runner: standalone; mock wrapper tests previously passed. A real Go compile/run in the target Android environment has not been verified.
- Environment Report: standalone; shell syntax and smoke tests passed in a local POSIX shell test harness.
- JSON Checker and Formatter: standalone; wrapper tests passed in a local temporary harness. A full repository checkout run and Android target verification remain pending.
- Registry: metadata validation and 16 positive/negative contract tests are defined. Coverage includes path traversal, symlink escape, schema/version types, execution-interface compatibility, dependency command validation, and permission declarations. The previously reported 11-case suite passed in a local fixture harness; the newer cases and full repository checkout suite have not yet been executed. Re-run both registry test commands from a full checkout before release.
- Read-only File Inspector: standalone; implementation, wrapper, documentation, and safety tests added. The file-inspector test script passed in a local reconstructed harness; full-repository unified suite and Android target verification remain pending.
- Read-only Directory Listing: standalone; implementation, wrapper, documentation, and safety tests added. Test execution is pending.
- Read-only File Name Search: standalone; implementation, wrapper, documentation, and safety tests added. Test execution is pending.
- Read-only File Extension Analyzer: standalone; implementation, wrapper, documentation, and safety tests added. Test execution is pending.
- Read-only File Size Analyzer: standalone; implementation, wrapper, documentation, and safety tests added. Test execution is pending.
- Read-only Permission Auditor: standalone; implementation, wrapper, documentation, and safety tests added. Test execution is pending.
- Android Tool Manager and shell adapter: implemented as an isolated integration seam; unit tests added but not executed in this environment. The registry and declared scripts are now packaged as Android assets and can be installed into app-private storage by ToolAssetInstaller. The terminal command dispatcher and on-device execution are not yet integrated; timeout-safe execution through the persistent shell remains a prerequisite. No tool is currently marked integrated.
