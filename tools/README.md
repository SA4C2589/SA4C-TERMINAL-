# SA4C-TERMINAL Tools System

This directory is the independent home for reusable command-line tools and helper utilities maintained separately from the Android application.

## Scope and boundaries

- Focus on legitimate system administration, local development, diagnostics, file operations, and environment helpers.
- Keep tools modular and avoid unnecessary changes to the Android application or its build configuration.
- Do not modify `docs/DEVELOPMENT-TASK-LEDGER.md`; the app's 120 development changes are owned by a separate workstream.
- Do not build APKs or change the `main` branch from this workstream.
- Inspect the latest `second-edition` commit and relevant paths before every change. Avoid files owned by other workstreams.
- Never claim a tool works until its documented tests have actually been run.

## Planned layout

| Path | Responsibility |
|---|---|
| `system/` | Read-only system and environment information |
| `files/` | Safe local file inspection and management |
| `network/` | Network connectivity and configuration diagnostics |
| `developer/` | Text, JSON, hashing, encoding, and development helpers |
| `packages/` | Package-manager discovery and safe wrapper helpers |
| `utilities/` | General-purpose utilities and Android compatibility helpers |
| `tests/` | Automated tests and test fixtures for tools |
| `docs/` | Design notes, compatibility notes, and tool-specific documentation |

Directories are added incrementally as their first tool or documentation is introduced.

## Available tools

- [Go Language Runner](developer/GO-RUNNER.md): run a local Go source file or package directory using an already-installed Go toolchain. No automatic installation or app integration.

## Tool implementation checklist

For each tool:

1. Define its purpose, supported platforms, inputs, outputs, and failure behavior.
2. Identify permissions and dependencies; prefer least privilege and read-only behavior by default.
3. Implement clear argument validation and safe handling of paths, process output, and user data.
4. Add automated tests for normal cases, invalid input, and relevant edge cases.
5. Document installation, usage examples, dependencies, limitations, and test commands.
6. Run the tests in an appropriate environment and record exactly what was tested.
7. Commit only tool-owned paths to `second-edition`, after checking the branch head again.

## Security requirements

- No credential harvesting, data exfiltration, unauthorized access, stealth, persistence, or offensive attack functionality.
- Network utilities must be diagnostic and operate only on systems/networks the user is authorized to inspect.
- File utilities must validate paths and avoid destructive defaults; require explicit confirmation for destructive actions.
- Do not log secrets, tokens, private keys, or unnecessary personal data.
- Do not silently elevate privileges or execute downloaded code.

## Compatibility notes

SA4C-TERMINAL runs in an Android environment with Linux userspace compatibility layers. A tool must detect and document platform limitations rather than assume a conventional Linux kernel, root access, systemd, Docker, or unrestricted hardware access.

## Status

Initial structure and governance documentation only. No executable tools have been implemented or tested yet.
