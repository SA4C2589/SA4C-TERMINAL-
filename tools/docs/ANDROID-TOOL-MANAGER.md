# Android Tool Manager

The Android-side manager is an initial, isolated implementation in
`app/src/main/java/com/example/tools/`.

## Components

- `ToolRegistryParser`: parses schema version 1 and rejects missing required metadata,
  duplicate/invalid IDs, unsafe relative entrypoint paths, and elevated tools.
- `ToolManager`: lists and inspects tools, checks canonical path containment, command
  dependencies and the permission gate, then delegates execution.
- `ShellToolAdapter`: a narrow callback adapter. The host must supply the existing
  terminal shell/session implementation; this package deliberately creates no shell,
  parser, dispatcher, or process of its own.

## Android asset packaging

The app Gradle source set now includes the repository `tools/` tree as Android assets.
`ToolAssetInstaller` reads `registry/registry.json`, validates it, and copies only the
registry-declared entrypoint files into the app-private `filesDir/sa4c-tools` directory.
It returns the parsed registry JSON and canonical tools root for manager construction.
A Robolectric test has been added for the packaged registry and declared entrypoints.

## Host setup

The host should load the repository registry JSON and create the manager with:

1. the registry JSON string;
2. the canonical `tools/` directory (entrypoints are relative to this directory);
3. a command-availability check backed by the active environment;
4. a command-version check that verifies each declared `minimum_version` (if no verifier is supplied, version-constrained dependencies fail closed);
5. a permission gate that applies the user's approved permissions; and
6. a `ShellToolAdapter` backed by the app's existing shell/session runner.

Do not wire this callback to a new `ProcessBuilder` or run a command string from user
input. The manager only emits a quoted command for the validated registry entrypoint.
The adapter is an integration seam; the terminal command dispatcher is not yet wired
to it. In particular, do not mark any registry entry as `integrated` until dispatch
and on-device execution tests pass.

## Execution contract and limitations

- Only the `posix-shell` interface with command `sh` is currently accepted.
- Tool entrypoints must resolve inside the configured tools root after canonicalization; a symlink that resolves outside the root is rejected.
- Exceptions from dependency/version probes and permission providers fail closed. A failed dependency probe blocks execution as `DEPENDENCY_MISSING`; a failed permission provider blocks it as `PERMISSION_DENIED`.
- Unknown dependency types fail closed. Missing commands and unmet minimum versions fail before execution. The host must supply the version-check callback for tools with a `minimum_version`.
- Elevated tools are rejected during registry parsing.
- The permission gate is mandatory and defaults to the host's explicit policy; there is
  no implicit grant in this package.
- Output is bounded (64 KiB combined by default).
- The injected host runner is responsible for enforcing execution timeout and returning
  `EXECUTION_TIMEOUT` when it expires. This layer does not spawn or forcibly terminate
  the existing app shell.
- Registry metadata is descriptive, not a sandbox. A tool script runs with the privileges
  of the existing shell session. Review scripts and permissions before enabling execution.

## Tests

`ToolManagerTest` covers parsing, duplicate IDs, traversal, missing dependencies,
permission denial, missing entrypoints, unknown tools, injected-runner delegation and
bounded output. Tests also cover duplicate entrypoints, empty registries, invalid categories and execution pairs, non-string metadata, minimum dependency versions, negative output limits, thrown dependency/version/permission callbacks, runner exceptions, and symlinked entrypoints outside the tools root. The Android unit-test CI job ran `:app:testDebugUnitTest` successfully (GitHub Actions run 49542240046). The Tool Manager and Asset Installer Robolectric tests both ran successfully as part of the Android Gradle unit-test task (GitHub Actions run 49542240046).
