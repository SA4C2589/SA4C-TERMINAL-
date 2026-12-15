# SA4C Bootstrap integration status

## Added to the Android app source

- `BootstrapVerifier.kt` verifies the signed manifest, HTTPS source, expected application ID, archive size, and SHA-256 before an archive is made available to the extractor.
- The verifier fails closed while its embedded public-key placeholder remains unchanged.
- Native bootstrap failures are written to the app-private `files/bootstrap.log`; the terminal UI now shows a short SA4C-branded message instead of exposing raw exception text.

## Not yet enabled

The automatic remote bootstrap flow is not enabled. Before wiring it into first-run installation, the project still needs:

1. A real HTTPS repository URL in the distro build configuration.
2. Generated signing keys; private keys must be stored only as GitHub Actions secrets.
3. The matching generated public key embedded in `BootstrapVerifier.kt`.
4. A successfully built and published signed bootstrap archive and manifest.
5. A tested connection from the verified download to the existing staged `NativeBootstrap.install` path.

No APK build or GitHub Actions build was run for this change. The default `main` branch was not modified.
