# Bootstrap status

The Android app's first-run setup now supports a remote signed bootstrap when no bundled archive exists. The app checks the package ID, ECDSA manifest signature, archive size and SHA-256 before staged extraction. The configured ARM64 repository is the GitHub Pages project URL.

The source archive is the user-supplied SA4C distro source with the app ID and repository URL corrected and generated public signing keys included. No private key is included.

Remaining external setup: add the three GitHub Actions secrets from the private handoff file and enable GitHub Pages with the GitHub Actions source. Then run the manual **Build SA4C Bootstrap** workflow with `phase=base`. This package build is intentionally not triggered automatically and no APK build is run.

The first real build still needs validation against the current upstream package-builder and bootstrap generator. A successful workflow run and a device first-install test are required before calling the bootstrap fully verified.
