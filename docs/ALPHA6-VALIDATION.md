# Ztunes 1.1.0-alpha.6 — release-candidate validation

Validated in the Linux build sandbox. This report covers the repaired editable source tree, the cross-compiled x86-64 Windows application, and its unsigned NSIS installer.

## Included repairs

- Asynchronous Google/YouTube login cookie capture and handoff
- Saved-account switching and add-account session clearing
- Close-to-tray, second-instance activation, window restoration, and off-screen recovery
- Tray mini-player controls and Windows System Media Transport Controls
- Desktop and podcast Data Saver enforcement
- Explicit-download priority and automatic listened-track cache retirement
- Windows Network List Manager metered/offline detection

Windows taskbar thumbnail transport buttons are not implemented. The tray flyout and SMTC are the supported Windows transport integrations.

## Validation results

| Check | Result |
|---|---|
| Frozen-lockfile frontend dependency install | PASS |
| `pnpm check` / Svelte diagnostics | PASS — 0 errors, 0 warnings |
| Node 22 frontend self-check suite | PASS — 45/45 |
| Static frontend production build | PASS |
| Targeted login suite | PASS — 5/5 |
| Targeted podcast Data Saver tests | PASS |
| Targeted desktop Data Saver tests | PASS |
| Targeted pending automatic-cache tests | PASS |
| Complete no-default-features core suite | 590 passed, 5 environment/resource-related failures, 33 ignored |
| `cargo fmt --all -- --check` | PASS |
| Default-feature Windows MSVC release cross-build | PASS |
| NSIS archive integrity (`7zz t`) | PASS — all 11 files |
| Extracted payload byte comparison | PASS |
| Windows executable import allowlist | PASS — 37 reviewed load-time DLLs; no delay-load directory |

The five complete-suite failures occurred in the audio-less sandbox and in Japanese romanization cases without the expected resources. The sandbox emitted expected PipeWire/ALSA warnings.

## Windows build

- Target: `x86_64-pc-windows-msvc`
- Profile: release, default features
- Rust: 1.100.0
- `cargo-xwin`: 0.24.1
- Application: `Ztunes.exe`, PE32+ x86-64 Windows GUI
- Application version resource: `1.1.0-alpha.6`
- Installer: current-user NSIS, unsigned
- Installer version string: `1.1.0-alpha.6`
- Installer size: 68,671,050 bytes
- Installer SHA-256: `278e9a4dea326395a97e7ddfd929627d65208ea941fb68a3897a365a94803529`
- Application SHA-256 after NSIS bundle-type patching: `97956d2a763848719038235db57f7549b1d54ee47f4437ba7cf91f8e7b742beb`

The installer payload contains the application, `libmpv-2.dll`, `vulkan-1.dll`, `vcruntime140.dll`, and `vcruntime140_1.dll`. Extraction and byte-for-byte comparisons against the packaging inputs passed.

The normal application crate declaration, `crate-type = ["staticlib", "cdylib", "rlib"]`, was restored before source publication. The constrained cross-build temporarily emitted only the desktop-required `rlib` to avoid unnecessary cross-target artifacts.

## Source archive

- File: `Ztunes_1.1.0-alpha.6_source-latest.zip`
- Includes the editable source, lockfiles, Windows import library, Vulkan loader, and Visual C++ runtime packaging inputs
- Excludes generated `target`, `target-windows`, `node_modules`, `.svelte-kit`, and frontend `build` directories
- Excludes the 121.8 MB `libmpv-2.dll`; obtain the x64 DLL as documented before rebuilding the Windows installer

## Required native validation

Cross-compilation and static inspection do not replace native execution. Before public release, smoke-test the installer on Windows 10 and Windows 11, including login, account switching, tray behavior, second-instance restore, Data Saver, explicit downloads, offline/metered transitions, and playback. Keep the validated alpha.5 installer available until alpha.6 completes those tests.
