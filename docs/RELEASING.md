# Releasing Ztunes for Windows

Ztunes public releases target Windows 10/11 x64 and provide signed NSIS and MSI installers. This document is a release gate, not an assertion that the current alpha is ready.

## Required release artifacts

- Signed `Ztunes.exe`
- Signed NSIS installer
- Signed MSI package
- SHA-256 checksum file
- Corresponding source archive required by GPL-3.0-or-later
- Release notes including migration and known issues
- Software Bill of Materials or dependency inventory

An updater manifest and updater payload are required only after Ztunes has its own signed update service. Never restore the inherited Spotless updater endpoint or keys.

## Release checklist

1. **Version**
   - Update the workspace version and `src-tauri/tauri.conf.json` together.
   - Use SemVer prerelease labels for alpha, beta, and release candidates.
   - Confirm the UI reports the same version.

2. **Source validation**
   ```powershell
   corepack pnpm --dir ui install --frozen-lockfile
   corepack pnpm --dir ui check
   npx --yes node@24 ui/src/lib/run-checks.mjs
   corepack pnpm --dir ui build
   cargo fmt --all -- --check
   cargo check --workspace
   cargo test -p ztunes-app --lib
   cargo test -p encore-core --lib
   ```

3. **Build provenance**
   - Use a pinned Windows CI image and locked Rust/Node dependency resolution.
   - Record Rust, Cargo, Node, pnpm, WebView2 bootstrapper, and libmpv versions.
   - Record the SHA-256 and source URL of third-party runtime DLLs.

4. **Package**
   - Build from a clean checkout.
   - Produce NSIS and MSI packages.
   - Verify that the installed executable is `Ztunes.exe` and the application identifier is `app.ztunes.desktop`.

5. **Sign and timestamp**
   - Sign the executable before packaging when required by the chosen installer flow.
   - Sign both final installers.
   - Use SHA-256 and an RFC 3161 timestamp.
   - Verify every signature independently with `signtool verify /pa /all /v`.

6. **Migration regression**
   - Test a fresh install.
   - Test migration from a copy of `app.spotless.desktop` data.
   - Test the older `app.encore.desktop` fallback.
   - Verify database, downloads, credentials, preferences, history, artwork paths, and deep links.
   - Confirm the old folder is never deleted or overwritten when the destination already exists.

7. **Windows matrix**
   - Clean Windows 10 x64 VM.
   - Clean Windows 11 x64 VM.
   - Standard user account and path containing non-ASCII characters.
   - Install, upgrade, repair/uninstall, and reinstall using both package formats.

8. **Playback and import smoke tests**
   - Signed-out YouTube Music playback.
   - Optional YouTube account sign-in and restart.
   - Queue, seek, volume, media keys, downloads, and local persistence.
   - Spotify import with matched, ambiguous, and unmatched tracks.
   - Offline/error behavior and recovery after network interruption.

9. **Compliance**
   - Include GPL-3.0-or-later licence text.
   - Publish the exact corresponding source.
   - Retain Spotless and Limusic attribution.
   - Publish third-party notices for bundled components.

10. **Publish**
    - Upload signed artifacts and checksums from CI, not a developer desktop.
    - Verify download hashes and signatures after upload.
    - Keep automatic updates disabled until the release feed, payload signatures, rollback plan, and key rotation procedure have been independently tested.

## Stop-ship conditions

Do not publish when any of these is true:

- An artifact is unsigned or has an invalid timestamp.
- A source/check/test gate fails.
- Migration has not been tested on disposable copies of real legacy data.
- The installer depends on an undeclared DLL.
- The updater references infrastructure or keys not controlled by Ztunes.
- GPL source or attribution is missing.
- Windows 10 or Windows 11 smoke testing is incomplete.
