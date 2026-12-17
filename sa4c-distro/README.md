# SA4C Bootstrap integration

The Android app downloads its first-run ARM64 bootstrap from the public GitHub Release named `apt-aarch64`.

Configured values:
- App ID: `com.sa4c.liton`
- Target architecture: ARM64 (`arm64-v8a`)
- Release base URL: `https://github.com/SA4C2589/SA4C-TERMINAL-/releases/download/apt-aarch64`

## Automatic publishing

Run **Build SA4C native runtime packages** manually from GitHub Actions with the `packages` input left empty. The workflow builds the base bootstrap, validates the app identity, uploads `bootstrap-aarch64.zip`, and publishes `bootstrap-manifest.json` containing the archive size and SHA-256 hash.

No repository Actions secrets and no GitHub Pages configuration are required. The workflow uses GitHub's automatically provided `GITHUB_TOKEN` to update the Release.

The app follows GitHub's HTTPS release redirects, checks the manifest's app package, archive size and SHA-256, and only then passes the ZIP to the staged installer.

## Security note

This simplified design provides transport security through HTTPS and detects accidental corruption or mismatched release assets. Since the manifest and archive are both served from the same public Release, SHA-256 alone does not prove who published them. A future update should add signed manifests or another independently trusted signature mechanism.

The public signing-key files retained in this repository are not used by this simplified bootstrap download path.
