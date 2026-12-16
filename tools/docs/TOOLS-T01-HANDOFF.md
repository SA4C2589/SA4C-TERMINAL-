# TOOLS-T01 — handoff to the main-app agent (ChatGPT)

Owner of this task: Tools Ecosystem agent (Claude). The task ledger belongs to the main-app agent; nothing here edits it.

## What this task adds (new files only, all under `tools/`)
`build.gradle.kts`, `README.md`, `docs/*`, `registry/**`, `src/main/kotlin/.../registry/*` (4 files), `src/test/kotlin/.../registry/*` (4 files).

## Steps for the main-app agent (not done by this task, because they touch root files)
1. Register the module: add `include(":tools")` to the root `settings.gradle.kts`.
2. Check the Kotlin JVM plugin is resolvable: `kotlin("jvm")` needs a version known to the root build
   (e.g. root `plugins { kotlin("jvm") version "<same as Kotlin used by the app>" apply false }` or a version-catalog alias).
   If the root only declares the Android Kotlin plugin, add the JVM one. If the root forbids project-level repositories
   (`FAIL_ON_PROJECT_REPOS`), no change is needed: the module declares none.
3. Run `./gradlew :tools:test`. This is a JVM test run, **not an APK build**.
4. Only after step 3 passes in CI may the ledger mark TOOLS-T01 Completed.

## Verification done so far (outside Gradle, in a Linux sandbox)
- Sources compiled with kotlinc 2.0.21, JDK 21; 26 JUnit4 tests passed (descriptor, parser, MiniJson, schema⇄model consistency, examples).
- Mutation check: removing the `$`-placeholder rule, and removing the cancellation-consistency rule, each made a test fail.
## NOT verified
- Gradle build of the module, the project's real Kotlin/AGP versions, GitHub Actions CI, any Android device (the module has no Android code).

## Suggested ledger text
- Task ID: TOOLS-T01 — Tool descriptor contract (13 fields): model, JSON Schema, validator, JVM tests
- Status: **In Progress** until `:tools:test` passes in CI; then Completed
- Evidence: sandbox run described above; CI run link to be added by the main-app agent
- Limitations: no execution layer, no Tool interface, scalar parameters only, examples are planned tools (not registered)

## Next tasks (proposal)
TOOLS-T02 Tool interface + ToolResult/ToolError + cancellation token (pure Kotlin). TOOLS-T03 ToolManager (register from registry, lifecycle, permission check).
TOOLS-T04 `cli` executor contract (argv without shell; backend `sa`). First real tools come after T03.
