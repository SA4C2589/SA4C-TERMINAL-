# SA4C-TERMINAL

SA4C-TERMINAL is an Android terminal and Linux workspace with a real PTY shell, multiple tabs, keyboard shortcuts, file workspace, and optional Linux distributions.

## Linux environments

- Install Alpine, Ubuntu 24.04, Debian 13, or Kali Linux from the Shell screen.
- Kali offers the official Minimal, Nano, and Full NetHunter root filesystem choices. Full needs substantially more free storage (allow about 12 GB); the app checks available storage before installation.
- Launch an installed environment from the graphical Linux controls or type its command in the shell: `alpine`, `ubuntu`, `debian`, or `kali`.
- Package commands: `pkg update`, `pkg install <package>`, and `pkg use <distro>`. When the native shell package manager takes precedence, use `sa4c-pkg` for Linux distributions (for example, `sa4c-pkg use kali` and `sa4c-pkg update`).
- Package management runs with PRoot's simulated administrator identity. Linux sessions themselves start as an unprivileged user.

## SA4C features

- Multiple terminal tabs, extra keys, adjustable text size, and colour themes.
- Phone storage access, clipboard integration, notifications, and background session support.
- Workspace files, script shortcuts, backup and restore helpers.
- Optional desktop sessions through a VNC client.

## Important limitations

Linux distributions run inside PRoot, not as a native Linux kernel. PRoot's simulated root identity is limited to the app's private files and does not grant Android device root. Features requiring kernel-level privileges, such as systemd, Docker daemon access, mounting filesystems, or raw hardware access, may not work.

Third-party components and their required notices are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
