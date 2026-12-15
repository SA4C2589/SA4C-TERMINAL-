# SA4C Bootstrap integration

The Android app code on `second-edition` now has a first-run remote bootstrap path. It downloads the signed manifest and archive over HTTPS, checks the app ID, ECDSA signature, size and SHA-256, and only then passes the ZIP to the staged installer.

Configured values:
- App ID: `com.sa4c.liton`
- Target architecture: ARM64 (`arm64-v8a`)
- Repository URL: `https://sa4c2589.github.io/SA4C-TERMINAL-`

Public signing keys are committed at:
- `sa4c-distro/keys/bootstrap-ec-pub.pem`
- `sa4c-distro/packages/sa-keyring/sa4c.gpg`

**Not yet complete:** the supplied distro source tree has not yet been fully added to this repository, and the GitHub Actions build/deploy workflow is not installed. Therefore no bootstrap archive or apt repository has been published yet. The app's remote install path will not succeed until those are in place.

The matching private signing keys are in the separate private handoff file `SA4C-GitHub-Actions-Secrets.txt` in this conversation's generated files. Add them as repository Actions secrets named `GPG_PRIVATE_KEY`, `GPG_KEY_ID`, and `BOOTSTRAP_EC_PRIVATE_KEY`. Never commit those private keys.

GitHub Pages must also be enabled with **GitHub Actions** as its publishing source. No APK build or bootstrap package build has been run.
