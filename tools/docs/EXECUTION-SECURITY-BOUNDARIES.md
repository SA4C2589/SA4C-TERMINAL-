# Tool Execution Security Boundaries

## Current status

The Tool Manager and asset installer are implemented and covered by Android JVM/Robolectric tests. They are not connected to the app's terminal dispatcher. No tool is currently certified as integrated or safe for unattended execution on an Android/PRoot device.

## Trust boundaries

- The registry is validated metadata, not a sandbox or a signature. A registry-declared script executes with the privileges of the host shell session.
- Tool scripts must be reviewed as code before they are distributed or enabled.
- The manager currently accepts only the `posix-shell` interface with the `sh` command. Other declared interfaces are rejected at execution time.
- Entry points are canonicalized and must resolve below the configured tools root. Symlinks resolving outside that root are rejected.
- Dependency/version probes and permission callbacks are host-supplied. If any of these callbacks throws, execution fails closed.
- The host runner must enforce output bounds, execution timeout, cancellation, and safe session ownership. The manager's output truncation is a second boundary, not a substitute for bounding data while it is produced.
- The adapter does not create a shell or process. It delegates to the existing host session.

## Why dispatcher integration is deferred

The existing persistent terminal session uses a blocking line reader to wait for a command completion marker. It does not currently expose a per-command deadline, safe cancellation, or a reliable way to recover the shared session after a timed-out command. Calling it from Tool Manager without those guarantees could block the terminal indefinitely or mix output from adjacent commands.

Do not wire the Tool Manager to that blocking path until the host session has a tested command lifecycle with:

1. a deadline enforced independently of tool output;
2. cancellation/termination that does not leave the shared reader in an unknown state;
3. serialized ownership of the session while a tool runs;
4. bounded stdout/stderr collection while reading, not only after completion;
5. reliable exit-code and timeout reporting; and
6. regression tests proving that a timed-out tool cannot corrupt the next interactive command.

Do not add a second shell process, shell parser, or command dispatcher as a shortcut.

## Android/PRoot compatibility limits

The runtime compatibility probe checks selected Python filesystem capabilities and reports Android/PRoot environment markers as hints. It now attempts an actual symlink open with `O_NOFOLLOW`; a constant being present alone is not proof that the operation works. These results describe the process running the probe, not every app-private filesystem or PRoot mount.

Linux GitHub Actions tests validate portable behavior only. They do not prove:
- execution under the app's actual Android shell;
- behavior on the device's PRoot filesystem and mounts;
- Android storage permission behavior;
- device-specific symlink and file-descriptor semantics;
- shell-session timeout/cancellation; or
- full terminal-dispatcher integration.

## Device validation checklist (not yet run)

- Run the runtime compatibility report inside the actual app environment and retain its JSON output without private paths or environment values.
- Confirm the report says `symlink_open_no_follow: supported`; investigate `followed`, `blocked`, or `unsupported` before relying on no-follow protections.
- Install the registry and declared entrypoints into app-private storage, then verify every installed path remains beneath the tools root.
- Exercise missing dependency, insufficient version, permission denial, callback exception, missing entrypoint, and symlink escape cases.
- Verify output limits, execution timeout, cancellation, and recovery of the next interactive shell command.
- Only after those checks pass should dispatcher integration be considered.

## Current conclusion

Standalone tools and the isolated Android manager have automated test coverage. Device compatibility and safe execution through the live terminal remain unverified. The correct current state is **adapter-ready / not integrated**, not device-ready.
