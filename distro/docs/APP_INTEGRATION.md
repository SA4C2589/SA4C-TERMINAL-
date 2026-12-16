# Wiring the bootstrap into the SA4C-TERMINAL app

The distro produces `bootstrap-<arch>.zip` laid out exactly like Termux bootstraps
(`SYMLINKS.txt` + files). If your app is based on termux-app, its installer already knows
how to extract it; you only change **where it comes from** and **what it is built for**.

## 1. Package name must match everywhere
`APP_PACKAGE` in `config/sa4c.conf` is already set to `com.sa4c.liton`. It must equal, character for character:
- `applicationId` in `app/build.gradle`
- the constants class (`TermuxConstants` in termux-app forks: package name, `TERMUX_FILES_DIR_PATH`, `TERMUX_PREFIX_DIR_PATH`)
- the `sharedUserId`/provider authorities if you use plugins

Prefix will be `/data/data/<APP_PACKAGE>/files/usr`. Changing the name later means a full rebuild.

## 2. targetSdk 28 (important)
Android 10+ blocks executing files from the app's data directory when `targetSdkVersion >= 29`.
Termux solves this by `targetSdkVersion 28`. Do the same:

```gradle
android { defaultConfig { targetSdkVersion 28 } }
```
Consequence: not publishable on Google Play with this setting — distribute via GitHub Releases / F-Droid.
(Alternative: ship an exec-via-linker or proot approach — slower and much more work.)

## 3. Replace the embedded bootstrap with a verified download
1. Copy `BootstrapVerifier.kt` into the app, fix its `package` line.
2. Paste `keys/bootstrap-ec-pub.pem` into `PUBLIC_KEY_PEM`.
3. In the installer (TermuxInstaller in termux-app forks) replace the "load bootstrap from APK assets" block with:

```kotlin
val zip = BootstrapVerifier.downloadVerified(
    baseUrl = "https://raw.githubusercontent.com/SA4C2589/SA4C-TERMINAL-/distro-pub",   // = REPO_URL in config/sa4c.conf
    expectedAppPackage = context.packageName,
    abi = Build.SUPPORTED_ABIS[0],
    dest = File(context.cacheDir, "bootstrap.zip"),
) { done, total -> /* update progress UI */ }
// then feed `zip` to the existing extraction code (ZipInputStream -> staging dir -> rename to usr)
```
4. Keep the existing "extract to staging dir, then atomic rename" logic — it prevents half-installed states.

(Optional, for offline first run: also put the signed zip + manifest in `assets/` and verify the same way.)

## 4. First-run sanity
After extraction the app should run `$PREFIX/bin/sa doctor` once and show the result.
`sa-core` already prints a welcome hint on first login shell.

## 5. Updating the bootstrap safely
Bootstrap is only for **new installs**. Existing users update through `sa upgrade`
(signed apt repo). Bump the manifest only when the base layout changes.
