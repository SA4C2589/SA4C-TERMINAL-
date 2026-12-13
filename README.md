
## Real shell and package manager (new)

* **Shell tab**: real PTY terminal (Termux emulator engine): vim, nano, htop, tmux work. Extra keys, tabs, pinch zoom.
* **Alpine / Ubuntu 24.04 / Kali Linux** install buttons: downloads proot + the root filesystem (Kali = NetHunter minimal rootfs, `.tar.xz`). Enter with `alpine`, `ubuntu`, `kali`. `pkg install <name>` uses apk or apt; `pkg use <distro>` switches. After installing Kali run e.g. `pkg install kali-linux-headless` or single tools (nmap, sqlmap...).
* The old tab is now called **Console** (sandboxed simulation); its package output no longer pretends to download things.
* `targetSdk` is 28 so downloaded binaries can execute (Android 10+ rule). Not suitable for Play Store; distribute the APK via GitHub/F-Droid.
* Not verified on a real device from the build environment: please test Install Linux and `pkg install` and report any error.

## Termux-style extras (new)

* Linux: Alpine, Ubuntu 24.04, Debian 13 (trixie), Kali (NetHunter minimal). `pkg use <distro>` selects the apk/apt target.
* `termux-setup-storage` / **STOR** key: phone storage at `~/storage/*` and `/sdcard` inside Linux.
* `termux-clipboard-get|set`, `termux-toast`, `termux-vibrate`, `termux-notification`, `termux-battery-status`, `termux-open`, `termux-wake-lock|unlock`, `termux-info` (the app must be open).
* **WAKE** key (wake lock) and **KEEP** key (wake lock + battery-optimisation exemption) keep shells alive in the background.
* `~/.sa4c/boot/*.sh` (executable) run after the phone boots.
* `sa4c-backup <distro> [file]` / `sa4c-restore <distro> <file>`.
* Inside any Linux: `sa4c-desktop` starts XFCE over VNC (connect a VNC app to 127.0.0.1:5901).
* `top`/`ps`/`free` get stand-ins for /proc files Android hides. `SA4C_PROOT_FAST=1` tries proot's faster seccomp mode.
* `sa4c-help` prints everything. On Android 12+ also run once from a PC: `adb shell device_config put activity_manager max_phantom_processes 2147483647`.

Known limits that cannot be fixed in an app: no real root (systemd, Docker, mount, raw-socket tools), proot is slower than native, Windows/Wine entries in the Console are simulations, Play Store is not possible with targetSdk 28.
