# Bootstrap status

## Completed in source

- The Android first-run path can use a bundled bootstrap or download a remote ARM64 archive.
- The remote path verifies HTTPS, signed manifest, application ID, archive size and SHA-256 before staged extraction.
- The generated ECDSA public key is embedded in the app verifier and committed separately at `sa4c-distro/keys/bootstrap-ec-pub.pem`.
- The generated GPG public key is committed at `sa4c-distro/packages/sa-keyring/sa4c.gpg`.
- Bootstrap failure details are kept in app-private `bootstrap.log`; the UI displays a short SA4C-branded message.

## Still blocked

- The full user-supplied distro source tree and a working bootstrap build/deploy workflow are not yet committed. An attempted archive transfer was incomplete and was removed rather than leaving a corrupt build input.
- No signed bootstrap ZIP or apt repository has been built or published.
- GitHub Actions repository secrets and GitHub Pages settings cannot be written through the connected GitHub functions available in this session.

The app is configured for `com.sa4c.liton`, ARM64, and `https://sa4c2589.github.io/SA4C-TERMINAL-`. To finish, the source tree must be committed, the three private signing values must be added as repository Actions secrets, GitHub Pages must be enabled for GitHub Actions, then the bootstrap workflow must be run and the resulting archive tested on an Android device.

No APK build or GitHub Actions package build has been run. Do not call the bootstrap fully operational until the workflow succeeds and first-install/device testing passes.
