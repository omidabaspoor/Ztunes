# Building Ztunes for Windows 10/11

Ztunes is a Tauri 2 desktop application: a Rust backend, a SvelteKit static frontend, WebView2, SQLite, and dynamically linked libmpv. Windows x64 is the supported distribution target.

The Windows configuration builds both installer formats:

- NSIS `.exe`
- Windows Installer `.msi`

The main executable is `Ztunes.exe` and the bundle identifier is `app.ztunes.desktop`.

## 1. Required tools

Install on Windows 10 or Windows 11 x64:

1. **Visual Studio 2022 Build Tools** with **Desktop development with C++** and a Windows 10/11 SDK.
2. **Rust stable MSVC**:
   ```powershell
   rustup toolchain install stable-x86_64-pc-windows-msvc
   rustup default stable-x86_64-pc-windows-msvc
   rustup component add rustfmt clippy
   ```
3. **Node.js 24** and Corepack:
   ```powershell
   corepack enable
   ```
4. **Tauri CLI 2**:
   ```powershell
   cargo install tauri-cli --version "^2" --locked
   ```
5. **Microsoft Edge WebView2 Runtime**. It is normally present on supported Windows systems; use the Evergreen runtime on a clean test VM if needed.

## 2. Install frontend dependencies

From the repository root:

```powershell
corepack pnpm --dir ui install --frozen-lockfile
```

Never regenerate the lockfile as part of a release build. A lockfile change must be reviewed as a source change.

## 3. Prepare libmpv

Ztunes needs a 64-bit libmpv build compatible with Windows 10/11. Avoid packages compiled only for AVX2/`x86_64-v3`, because they exclude older supported PCs.

A typical prebuilt development package contains:

- `libmpv-2.dll`
- `libmpv.dll.a` (MinGW import library)
- headers

The Rust build uses MSVC and needs `mpv.lib`, not the MinGW `.dll.a`. In a **Developer PowerShell for VS 2022**, create an MSVC import library from the DLL exports:

```powershell
$MpvDir = "C:\deps\libmpv"
Set-Location $MpvDir

$names = dumpbin /exports libmpv-2.dll |
  Select-String -Pattern '^\s+\d+\s+[0-9A-Fa-f]+\s+[0-9A-Fa-f]+\s+(\w+)' |
  ForEach-Object { $_.Matches[0].Groups[1].Value }

@("EXPORTS") + ($names | ForEach-Object { "    $_" }) |
  Set-Content mpv.def -Encoding ascii

lib /def:mpv.def /name:libmpv-2.dll /out:mpv.lib /machine:x64
```

Point Rust at the import library for the current shell:

```powershell
$env:RUSTFLAGS = "-L native=C:\deps\libmpv"
```

Copy the runtime DLL into the Tauri resource directory:

```powershell
Copy-Item C:\deps\libmpv\libmpv-2.dll .\src-tauri\libmpv-2.dll
```

`libmpv-2.dll` is intentionally gitignored. Do not commit third-party binaries without recording their origin, version, licence, and SHA-256.

## 4. Validate before packaging

Run all source-level gates:

```powershell
corepack pnpm --dir ui check
npx --yes node@24 ui/src/lib/run-checks.mjs
corepack pnpm --dir ui build

cargo fmt --all -- --check
cargo check --workspace
cargo test -p ztunes-app --lib
```

For CI machines with limited RAM, use one job for Rust tests:

```powershell
$env:CARGO_BUILD_JOBS = "1"
$env:CARGO_PROFILE_TEST_DEBUG = "0"
cargo test -p ztunes-app --lib
```

The full `encore-core` unit-test binary is unusually large because the playback/extraction stack includes V8. Run it on a suitably provisioned Windows CI runner:

```powershell
cargo test -p encore-core --lib
```

## 5. Build the application

For an unsigned local validation build:

```powershell
cargo tauri build
```

Tauri merges `src-tauri/tauri.windows.conf.json` over the base configuration and emits bundles under:

```text
target\release\bundle\nsis\
target\release\bundle\msi\
```

The installer must contain `libmpv-2.dll` beside `Ztunes.exe`. Verify the installed app on a clean Windows 10 VM and a clean Windows 11 VM, not only on the build machine.

## 6. Inspect load-time imports

Run the repository check against the release executable:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\check-windows-imports.ps1 `
  -Exe .\target\release\Ztunes.exe
```

Unexpected load-time DLLs can make the application fail before it can display an error. The recovered tree intentionally starts with an empty, fail-closed allowlist; populate it only after reviewing the first controlled Windows release-candidate build. If the expected imports later change, review why before updating the baseline.

## 7. Code signing

Public releases must sign all executable artifacts with a certificate owned by the Ztunes publisher:

- `Ztunes.exe`
- the NSIS installer
- the MSI package
- any updater payload introduced later

Use SHA-256 for the file digest and RFC 3161 timestamping. Keep signing keys in the CI secret store or hardware-backed key service; never place a PFX file or password in the repository.

Example shape only—the certificate provider and timestamp URL must be configured by the publisher:

```powershell
signtool sign /fd SHA256 /tr https://timestamp.example.invalid /td SHA256 /a .\Ztunes.exe
signtool verify /pa /all /v .\Ztunes.exe
```

Do not copy the placeholder timestamp URL into production.

## 8. Release smoke test

On clean Windows 10 and Windows 11 virtual machines:

1. Install the signed NSIS package.
2. Launch Ztunes and confirm WebView2 and libmpv load.
3. Search, start playback, seek, pause, resume, and switch tracks.
4. Import a small Spotify playlist and inspect unmatched items.
5. Restart and verify library, settings, and queue persistence.
6. Test `ztunes://` links.
7. Install over a copy of old `app.spotless.desktop` data and verify migration without loss.
8. Uninstall and repeat with the MSI package.
9. Confirm Windows signature status and SmartScreen reputation behavior.

## 9. Current alpha limitations

- Automatic updates are intentionally disabled until a Ztunes-owned, signed feed exists.
- Device sync is intentionally hidden until an official companion exists.
- A public support URL and release-signing identity still need to be assigned.
- The recovered source has not yet produced a signed Windows 10/11 release in this workspace.
