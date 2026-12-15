# SA4C Bootstrap integration

- App ID: `com.sa4c.liton`
- Repository base URL: `https://sa4c2589.github.io/SA4C-TERMINAL-`
- Target device architecture: ARM64 (`arm64-v8a`)
- The Android app downloads the manifest over HTTPS, verifies its ECDSA signature, checks the expected app ID and archive size/SHA-256, then passes the verified archive to the staged installer.
- The public GPG and ECDSA keys are stored in the source archive. The matching private keys are not stored in Git.

## One-time repository setup

Download the separately provided `SA4C-GitHub-Actions-Secrets.txt` handoff file and add its three values under GitHub repository Settings → Secrets and variables → Actions:

1. `GPG_PRIVATE_KEY`
2. `GPG_KEY_ID`
3. `BOOTSTRAP_EC_PRIVATE_KEY`

Then open Settings → Pages and select **GitHub Actions** as the build and deployment source.

## Build

Open Actions → **Build SA4C Bootstrap**, select `phase=base` and `publish=pages`, then run it. The workflow validates the secrets before cloning/building packages. The first package build may take several hours. It does not build an APK.

Do not commit or share the private signing keys. If they are compromised, rotate them and update the app's embedded ECDSA public key before publishing again.
