# Package contents and exclusions

## Included

- Root Cargo workspace files and lockfile.
- Recovered Rust crates under `crates/`.
- Recovered UI/reference implementation under `ui/`.
- Active native port under `src-native-faithful/`, including focused harnesses and retained validation logs.
- Recovered Tauri-era code under `src-tauri/` strictly as a behavioral/API reference, especially account login/session behavior; it is not the new application UI architecture.
- Native-port documentation and parity matrix under `docs/native-port/`.
- Product identity assets, reference screenshots, multi-resolution PNG icons and Windows ICO.
- Repository scripts, licensing and third-party notices.
- The V2 master prompt and handoff documentation at package root.

## Intentionally excluded

- `src-native/`: rejected alpha.9 product/UI dead end.
- All `target/`, `node_modules/`, build, dist, out, coverage and cache directories.
- Git internals and local environment state.
- Python virtual environments and bytecode.
- Any credential/key file pattern such as `.env`, PEM, PFX, P12 or private key files.

## Important distinction

`source/ztunes-recovered-source/SOURCE_MANIFEST.sha256` belongs to the original recovered-source tree and is retained as historical recovery evidence. `SHA256SUMS.txt` at the handoff root is the authoritative manifest for this package.

## Assets

The recovered 768×768 transparent mark is the source of truth for the application identity. The handoff adds derived Windows-ready icon sizes under:

`source/ztunes-recovered-source/src-native-faithful/assets/icons/`

These derived files do not replace the original mark. UI action icons are not claimed complete and must be implemented as a separate licensed vector family according to the master prompt.
