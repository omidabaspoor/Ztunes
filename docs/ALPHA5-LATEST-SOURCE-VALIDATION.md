# Ztunes 1.1.0-alpha.5 — latest source validation

Validated on 2026-11-23 in the Linux build sandbox. This report covers the current editable source tree and the replacement Windows installer rebuilt from it.

## Current source follow-ups

- Authentication convergence and saved-account switching
- Hidden smart-cache storage, limits, retention semantics, and explicit-download priority
- Lyrics matching/fallback/offset handling
- Responsive signed-out Home and sign-in experience
- Expanded/fullscreen Now Playing and lyrics presentation
- Album and artist sticky table containment fix (`overflow-clip`)
- Hermetic podcast artwork in the development backend
- Development backend restricted to `import.meta.env.DEV`

## Validation results

| Check | Result |
|---|---|
| `pnpm check` / Svelte diagnostics | PASS — 0 errors, 0 warnings |
| Node 22 frontend self-check suite | PASS — 45/45 |
| `cargo check -p encore-core` | PASS |
| `cargo check -p encore-core --tests` | PASS, with 3 pre-existing test-target warnings |
| `cargo xwin check --target x86_64-pc-windows-msvc -p ztunes-app` | PASS |
| Targeted Rust formatting of modified files | PASS |
| Static frontend production build | PASS |
| Production bundle devmock exclusion scan | PASS |
| Rebuilt development-browser routes | PASS — Home, Settings, album, artist, podcast show |
| Album sticky table visual check | PASS — no header/table overlap |
| Podcast development artwork | PASS — local SVG fixture; no external podcast-art request |

The first frontend build attempt was killed after exhausting the sandbox's small `/tmp` tmpfs. After removing an unrelated 594 MiB temporary Rust harness, the same source built successfully in 26 seconds. This was an environment-resource issue rather than a source/build error.

## Browser evidence

- `/home/user/ztunes-final-home.png`
- `/home/user/ztunes-final-settings.png`
- `/home/user/ztunes-final-album.png`
- `/home/user/ztunes-final-artist.png`
- `/home/user/ztunes-final-podcast.png`

These captures came from a rebuilt Vite development session using the current source, not the older static preview.

## Windows status

The complete desktop package passes a Linux-hosted MSVC compatibility check through `cargo-xwin`, including Tauri, `ring`, V8/BotGuard, libmpv bindings, the core, and the Windows application crate. A full x86-64 release executable and NSIS installer were then produced from this source. To stay within the sandbox memory limit, that release build disabled LTO, used eight codegen units, and emitted only the desktop-required `rlib` for the application library; the normal source manifest was restored afterward. The installer was extracted, statically inspected, uploaded, downloaded back, and compared byte-for-byte. A native Windows 10/11 launch smoke test is still recommended because cross-compilation and static inspection are not substitutes for running the program on Windows.

## Source archive

- File: `Ztunes_1.1.0-alpha.5_source-latest.zip`
- Excludes generated `target`, `node_modules`, `.svelte-kit`, and `build` directories

## Replacement public installer

- Filename: `Ztunes_1.1.0-alpha.5_x64-setup.exe`
- Size: `68,692,629` bytes
- SHA-256: `2362b2fb215511dfab0c1d4f9689508b930346e3dabce27c44fc2f4bf1f5d502`
- MD5: `9736fa75d833cbeaebc664ff9c503bc2`
- Google Drive ID: `19kHepurWdI0Yv5vO8BN54Vckv7Lb7f5Z`
- Download: <https://drive.google.com/uc?id=19kHepurWdI0Yv5vO8BN54Vckv7Lb7f5Z&export=download>

`7zz t` passed all 11 archive files. The extracted x86-64 application, libmpv, Visual C++ runtime, and Vulkan runtime were inspected and hashed. The public file was downloaded back and matched the local deliverable byte-for-byte. The previous Drive file was renamed as superseded and made private after verification.
