# SA4C-TERMINAL Development Task Ledger

Branch: `second-edition` only  
Milestone: 120 distinct, substantive development tasks before the next APK build.

## Counting rules

- Count a meaningful feature, fix, security improvement, or test as one task.
- Multiple commits for the same task count once.
- Every task has a unique ID and records its associated commit SHA(s).
- Do not infer task totals from commit totals.
- Historical task audit is pending; no previous tasks are counted in this initial ledger until their changes are reviewed.

## Workflow and build usage policy

- Run GitHub Actions workflows or builds only when the task genuinely requires CI, Android/Compose compilation, packaging, or a remote integration that cannot be reliably validated locally.
- Prefer local static checks and focused host-side tests when they provide sufficient evidence.
- Do not trigger workflows merely to create commits, push unrelated changes, or produce routine status signals.
- Avoid APK builds until 120 distinct tasks are verified complete, unless the user explicitly changes this requirement.
- Record why a workflow/build was necessary and inspect its result before claiming success.

## Task register (previously recorded tasks)

| Task ID | Description | Commit SHA(s) | Status |
|---|---|---|---|
| D11-T01 | Limit bootstrap manifest repair workflow push trigger to changes in its own workflow file, while retaining manual dispatch, to avoid unnecessary Actions runs on unrelated pushes. | `9cb8441c9faa21e3180ae16d8d2909730568f80a` | Committed; workflow configuration verified |
| D11-T02 | Add per-Linux-environment storage usage display to Environment Manager, calculating installed rootfs size on the IO dispatcher and showing a calculating state while the scan runs. | `7bb5fe2e59e2929cb3eb297a687b3c4267116273` | Existing implementation reviewed; helper and UI logic inspected |
| D11-T03 | Integrate first-run ARM64 bootstrap retrieval from the GitHub Release: publish archive metadata (size and SHA-256), configure the Release endpoint, and verify package identity, archive size and checksum before handing the archive to the installer. | `1beea3b786539991be146b0b711ea6541e1bceb4` | Diff and affected source/docs reviewed; signature-authenticity limitation explicitly documented |
| D11-T04 | Keep detailed bootstrap failure diagnostics in the app-private `bootstrap.log` while showing users a short SA4C-branded error message instead of exposing stack traces in the UI. | `bc1c42e60356579ca540ce74aabea8a98c386c70` | Historical diff reviewed and current implementation confirmed in `ShellViewModel.kt` |
| D11-T05 | Connect first-run setup to the verified remote bootstrap downloader when no bundled archive exists; expose download/install progress, retain bundled-asset support, and remove the temporary downloaded archive after installation. | `3ccd5f15e5675a3b11ebc0943e67604202b21cc6` | Historical diff reviewed; current first-run setup flow inspected in `ShellViewModel.kt` |
| D11-T06 | Add a built-in, restricted local HTML preview: resolve files only inside SA4C home/distro storage, enforce a 2 MiB limit, disable JavaScript/file/content/network access in WebView, and expose the preview through terminal and workspace flows. | `441d1125991a96f7830af3d2fdfa128f6f2c49f0` | Historical feature diff and current policy/tests/docs inspected; tests not executed in this review |
| D11-T07 | Harden bootstrap ZIP symlink metadata handling: cap metadata reads, reject absolute/NUL/blank targets, reject duplicate or colliding link records, validate resolved targets remain inside the install prefix, and add tests for valid relative links and unsafe absolute targets. | `0d9c8efed48d9580526785f4c7ea0353dac87f8c`, `ca74c7198c7123e7c12bee9b2af91d15343e5f68`, `b5ec92c342fbb8b3d87e5929bbcc9075b339e80c`, `4802d53aef8edfa8d01e8bde1c7185e854f2bf08` | Historical diffs reviewed; current `NativeBootstrap.kt` and unit tests inspected; tests not executed in this review |
| D11-T08 | Add resumable bootstrap/package builds: cache completed package outputs and build-prefix state between Actions runs, restore saved state before rebuilding, and save progress even after a failed run; subsequent workflow fixes move archive handling to the permitted output directory and transfer cached state through the host/container boundary. | `8b43adb26edf641dbd696419b87c73b8fd1b6236`, `844fdd163eafce72d0d58e62fd2cc94e7e3b64da` | Historical workflow diffs reviewed; Actions run/build behavior not newly executed in this review |
| D11-T09 | Bundle the ARM64 PRoot runtime, loader and supporting libraries in app assets; install them into the private SA4C prefix and configure distro launchers to use the bundled loader/runtime instead of downloading PRoot during environment setup. | `e21bb4716d9cb37de3b2ab723007a20e93d9a322` | Historical diff and current `LinuxInstaller.kt`/`sa4c-distro` implementation inspected; Android runtime not device-tested |
| D11-T10 | Fix terminal renderer initialization ordering: set text size before applying the optional typeface, because text-size setup creates the renderer that typeface setup accesses. | `e0080db4d2b8c05484b602a09f6a8684ee7afe4a` | Historical diff reviewed and current `ShellScreen.kt` ordering confirmed; Android UI runtime not device-tested |
| D11-T11 | Add a repeatable host-side regression test for Linux environment backup/restore: verify gzip archive creation, round-trip restoration, preservation of the pre-restore rootfs, and rejection of a corrupt archive without damaging the active environment. | `b9040e749ee2b8cd16ba8c2506b9bdf4498977a5` | Test executed in a Linux host container on 2026-12-15; PASS for all four assertions. Android-device/SAF validation remains pending |
| D11-T13 | Expand `TarGz` regression coverage for maximum entry count, per-entry byte limits, total expanded-byte limits, and truncated file bodies; align traversal-path coverage with the extractor's reject-archive policy. | `62559d8d39ff6687d72d0bda140ab9ff8aa20681`, `f3c68c0db3e972b11fb0ea9a34c169a1b460f43d` | Regression scenarios compiled and executed in a local Kotlin host harness; all 6 `ShellCoreTest` scenarios passed. Android Gradle/JUnit integration remains pending. |
| D11-T14 | Improve CI build diagnostics and runner reliability: preserve APK/package build logs, surface concise failure annotations in GitHub Actions, and replace unsafe upstream disk cleanup with targeted runner cleanup that preserves Docker's container image blob store. | `470c565d8f5fc7ba5ed6d247c2ce24254cbd0bf9` | Historical workflow diff reviewed; current `build-apk.yml` and `build-packages.yml` contain the changes. No workflow rerun triggered during this audit. |
| D11-T15 | Make bootstrap package builds more resilient to flaky optional sources: skip only designated optional packages when downloads fail, try verified GNU mirrors for nano while preserving the recipe checksum, and retain a backup artifact of built packages for recovery. | `bc8425472121ea144e54db8da6534b46bf649f25` | Historical diff reviewed; current `build-packages.yml` confirms optional-package fallback, mirror fallback and package artifact retention. Workflow was not rerun during this audit. |
| D11-T16 | Make the terminal command picker aware of the native SA4C bootstrap: show native package-management and environment commands when the native bootstrap is ready, while retaining the legacy command list otherwise. | `baf4df5f43a25ad1d8779b4565f443a255ca8aac` | Historical diff reviewed; current `ShellScreen.kt` confirms the native-ready conditional and command list. Android UI interaction was not device-tested. |
| D11-T17 | Align the Android application ID, Tasker broadcast instructions, and package-build workflow with the SA4C package identity `com.sa4c.liton`. | `6cc4526ef74abc5a8e9577a01fcaf4031212686a`, `ed72f057b3ab1a02a17e3e7f00629a4396450d76` | Historical diffs reviewed; current Gradle configuration, `sa4c-tasker` script, and `build-packages.yml` use the SA4C package ID. Build/integration test not run. |
| D11-T18 | Add a single automatic retry for the full ARM64 bootstrap package build after a transient source/mirror failure, with a delay while retaining already completed package work. | `ed72f057b3ab1a02a17e3e7f00629a4396450d76` | Historical diff reviewed; current `build-packages.yml` contains the one-retry wrapper. Workflow was not rerun during this audit. |
| D11-T19 | Expand third-party license notices to cover bundled PRoot support libraries and Termux-derived colour themes, including their upstream sources and license obligations. | `d822d6308c661d0a741f7c93f9f0e92eae7a33c1`, `c80a84f4ad8268e3788498b214fd90b5199ad0c6` | Historical diffs reviewed; current `THIRD_PARTY_NOTICES.md` contains both disclosures. This is a documentation/compliance check, not a legal review. |
| D11-T20 | Add an independent floating terminal service with a movable overlay window, dedicated PTY session, foreground notification, clipboard integration, and explicit overlay-permission flow. | `3d9239ffdb67f46b1f4cd1b66d845144871df2ec` | Current service and manifest inspected; Android overlay permission and foreground-service behavior not device-tested. |
| D11-T21 | Add an in-app VNC/RFB desktop client and Compose desktop screen for connecting to the local Linux desktop, rendering frames, and forwarding touch, keyboard, and scroll input. | `3d9239ffdb67f46b1f4cd1b66d845144871df2ec` | Current `VncRfbClient.kt`, `DesktopScreen.kt`, and navigation integration inspected; live VNC interoperability not tested. |
| D11-T22 | Add selectable terminal colour themes from bundled properties assets, persist the selected theme, and refresh active terminal sessions when the theme changes. | `3d9239ffdb67f46b1f4cd1b66d845144871df2ec` | Current theme loading, preference persistence, assets, and picker integration inspected; visual rendering not device-tested. |
| D11-T23 | Add user-managed terminal shortcuts from `~/.shortcuts`, list available script files, and launch executable scripts directly or non-executable scripts through `sh` in a new terminal tab. | `3d9239ffdb67f46b1f4cd1b66d845144871df2ec` | Current `ShellViewModel.kt` shortcut discovery/launch and picker integration inspected; execution not device-tested. |
| D11-T24 | Add an opt-in Tasker/MacroDroid script bridge: `sa4c-tasker enable` creates a private random token, exported broadcast receiver checks the token and script-name allowlist, and disable revokes the token; add receiver validation tests. | `3d9239ffdb67f46b1f4cd1b66d845144871df2ec` | Current receiver, script, manifest, and unit test inspected; test source not executed in this audit. |
| D11-T25 | Add an optional QEMU-based Debian VM launcher with architecture selection, package setup, resumable disk download, SHA-512 verification before activation, configurable RAM/CPU/disk size, and loopback-only forwarded ports. | `3d9239ffdb67f46b1f4cd1b66d845144871df2ec` | Current launcher and guest script inspected; QEMU execution/performance and VM boot not tested on Android. |
| D11-T26 | Persist the user-selected terminal font size in app preferences, restore it on the next app launch, and clamp stored values to the supported 8–30 sp range so invalid/stale preferences cannot produce an unusable text size. | `cf2fad56a4ea7fb1242d7a773a5c538271ee0bdb` | Source change committed and read back from `second-edition`; persistence logic inspected. Android restart/UI behavior and Gradle tests not run. |
| D11-T27 | Fix virtual text entry so the terminal Ctrl/Alt toggles are passed to the first Unicode code point typed, then cleared so the remaining characters are entered normally; this aligns typed-text behavior with the existing modifier-key contract. | `5328cd3022f5088f27fca8ba58c3c19aca3b5d4f` | Updated source committed and read back from `second-edition`; modifier consumption logic inspected. Android keyboard interaction and Gradle tests not run. |

## In progress (not counted toward the milestone yet)

| Task ID | Description | Commit SHA(s) | Status |
|---|---|---|---|
| D11-T12 | Add Android Storage Access Framework export/import for a selected Linux rootfs. Export uses the existing app-managed backup script; import extracts into a staging directory with bounded entry/expanded-size limits, checks the SA4C marker and distribution identity, preserves the previous rootfs, and asks for confirmation before replacing the current environment. | `7c2b2420834070eced9666a16dd5bae5881d7fdf`, `d97f1e6572daf7cf86e03831bccffd09dcb913eb`, `fb0eaaa8e138715d0bdddd19a2488be989d462e1`, `61b218682bcc1ed682e5a5d57289f774c9d7170e`, `a0d2bf7e1a276d0e72e512ad957f85f7c25bc5ad`, `c3b537d171e9b8a362daaf2c43d11c228d0dc21e` | Implementation committed; the backup helper passes a local Kotlin syntax/type check against lightweight API stubs. A real Android/Compose Gradle compile, automated import/export tests, and device validation are still pending. Not counted as complete yet. |

## Backup/restore scope and limitations

- Existing `sa4c-backup` archives only the selected app-managed Linux root filesystem; shared home files are explicitly excluded.
- Existing `sa4c-restore` validates gzip integrity and archive path traversal, extracts into staging, and preserves the previous rootfs during replacement.
- Host regression test executed on 2026-12-15: gzip archive creation and integrity, marker presence, restore round-trip, preservation of the pre-restore rootfs, and corrupt-archive rejection without changing the active rootfs all passed.
- SAF document-picker controls, Kotlin import/export handling, and a confirmed rollback action are committed. The rollback path preserves both rootfs copies and validates the saved distro identity. The helper passed a Kotlin compiler check against lightweight Android/API stubs; the host shell backup/restore regression test and a rollback harness both passed. No real Android/Compose Gradle build, SAF provider integration test, or Android-device test has run. No APK build was triggered.
- Import rejects archives without the selected distro's expected `ID` in `etc/os-release`, and staging extraction is bounded to 500,000 entries, 16 GiB per entry, and 64 GiB expanded data.
- `TarGz` regression scenarios for entry count, per-entry size, expanded size, truncation, traversal rejection, and safe symlink handling were compiled and executed in a local Kotlin host harness; all 6 test methods passed. This was not a Gradle/JUnit Android build.
- Do not call backup/restore fully device-verified until Android/PRoot testing is completed.

## Progress

- Completed task rows credited toward the milestone: 26
- Target: 120
- Remaining completed tasks: 94
- Historical task audit: pending
- In-progress task rows not yet credited: 1
- APK build: deferred until 120 verified tasks are complete
