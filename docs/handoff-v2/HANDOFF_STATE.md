# Ztunes native handoff state

## Active product tree

`source/ztunes-recovered-source/src-native-faithful/` is the active Rust/Slint Windows port. The rejected alpha.9 `src-native/` tree was intentionally omitted from this package.

## Source-integrated capabilities to preserve and revalidate

- Native Slint shell, routes, three-panel layout, player bar, navigation and artwork caching.
- Recovered `encore-core`, `innertube` and `player` hosting; V8/BotGuard defaults plus QuickJS cipher path.
- Home, Library, Search/Browse, albums, artists, playlists, liked songs, mixes, podcasts, audiobooks, local files, history and stats models.
- Playback, queue, seek, volume, shuffle, repeat, rating, Autoplay, spoken-word speed, lyrics and chapters.
- Downloads/offline controls, per-track diagnostics/retry/removal, audio devices, equalizer and sleep timer.
- Playlist creation/edit/delete/reorder plus nested Library folders and playlist moves.
- Windows frame persistence, PMv2 DPI foundation, single-instance handoff, tray and SMTC source integration.
- Account snapshot, artwork, auth events, display-only YouTube identities and saved Google accounts.
- Recovered opaque-selector identity switching, saved-account activation/removal, required channel selection and confirmation-gated sign-out/cancel.

## Latest passing source checks

Inspect the retained logs rather than trusting this summary:

- Full default-Skia integrated check: `src-native-faithful/account-switching-skia-check.log` — reported PASS in 3m36s.
- Software source-integration check: `src-native-faithful/account-switching-integration-check.log` — reported PASS in 28.40s.
- Complete Slint surface check: `src-native-faithful/surface-check/account-switching-check.log` — reported PASS in 27.01s.
- Focused backend check: `src-native-faithful/backend-check/account-switching-check.log` — reported PASS in 2m16s.
- Download-store harness: `src-native-faithful/download-store-check/` — 10 tests previously reported passing.

These prove source integration only. They do not prove a linked executable or runtime behavior on Windows.

## Primary remaining blockers

1. Implement the isolated Win32/WebView2 cookie-capture host described in `docs/native-port/SECURE_WINDOWS_SIGN_IN.md` without exposing credentials to Slint.
2. Replace temporary Unicode operational glyphs with a coherent licensed vector icon system while retaining the packaged Ztunes product mark.
3. Apply the next-generation design/motion/component-system requirements in `MASTER_PROMPT_FA.md` without regressing existing core wiring.
4. Runtime-exercise account selection/switch/removal, Library folders, playlists, downloads and error recovery.
5. Complete real-Windows acceptance for boot, mpv playback, audio devices, proxy/routing, frame/DPI, tray, SMTC, media keys and single-instance wake.
6. Build a reproducible Windows x64 Release EXE and tested installer; generate checksums and a build/test report.

## Known build constraints from the prior sandbox

The previous host had approximately 1.9 GiB RAM and no swap. Serial checks used `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1`; generated Slint bindings are isolated in `src-native-faithful/ui/`, and package-local debug information is reduced for large dev-check crates. Do not mistake sandbox memory workarounds for release architecture. Build final artifacts on a sufficiently provisioned real Windows/CI host.

## Required truthfulness

The project is unfinished, unaccepted and unpackaged. Do not call it final until the Windows and installer gates in `MASTER_PROMPT_FA.md` pass.
