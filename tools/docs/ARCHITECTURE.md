# Tools Ecosystem Architecture

## Layers
1. Tool packages: independent implementations grouped by category.
2. Tool manifests: metadata and requirements for each tool.
3. Central registry: registry/registry.json, the authoritative list of repository-managed tools.
4. Tool Manager: validates registry entries, dependencies, readiness, permissions, execution, and bounded event logging.
5. Android adapter: a narrow Kotlin bridge from the existing terminal command dispatcher to the Tool Manager.
6. Existing app runtime: owns terminal sessions, environment selection, UI, and lifecycle.

## Current application facts
- Android application UI uses Kotlin and Jetpack Compose.
- Gradle modules currently include :app, :terminal-emulator, and :terminal-view.
- The app already has command execution and built-in tool dispatch in Sa4cEnvironmentRepository, with helpers in BuiltInCliTools, PosixAndGitTools, and Sa4cScriptEngine.
- The app already has an embedded Python/JavaScript-like script engine and existing package/environment screens. New tools must reuse these facilities where appropriate instead of creating duplicate runtimes.
- The standalone Go runner delegates to a preinstalled go executable and is not yet integrated into the app.

## Integration sequence
1. Keep repository tools independently testable.
2. Validate the registry schema and tool metadata.
3. Implement the Android registry loader and Tool Manager in an isolated package.
4. Add one narrow sa4c-tools command adapter to the existing dispatcher, after checking for concurrent edits.
5. Add unit tests for registry parsing, duplicate IDs, path traversal rejection, dependency checks, permissions, and result/error mapping.
6. Add instrumentation or Robolectric integration tests for dispatch and execution.
7. Only then mark an individual tool integrated.

## Scope separation
Tools work is limited to tools/** by default. Any app-side adapter change must be isolated, justified, checked against the latest branch, and kept to the smallest possible set of app-owned files. Never modify docs/DEVELOPMENT-TASK-LEDGER.md, build APKs, change main, or revert unrelated commits.
