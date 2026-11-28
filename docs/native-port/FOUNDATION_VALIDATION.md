# Faithful native port — foundation validation

Date: 2026-11-21

## Scope validated

Working tree: `src-native-faithful/`

- Slint native scene graph; no Tauri, Wry, WebView2, HTML UI, or browser-rendered application surface.
- Recovered 64px / 8px-gap / three-panel / 72px shell geometry and Ztunes visual tokens.
- Recovered Ztunes mark is used by the application and window icon.
- Native Home, Browse, Search, Album, Artist, Playlist, Podcasts, Audiobooks, Settings, right-panel and player-bar foundations.
- Home shortcuts/shelves, Library rows, categorized Search songs/cards, and Album/Artist/Playlist/Liked/daily-mix detail models now come from the recovered core rather than representative music content.
- Entity playback preserves original `SongItem` rows, source ids, continuation tokens, and `PlayContext`; slow stale entity responses are discarded.
- Existing `encore-core` and `innertube` models are direct dependencies, with desktop defaults intact (V8 BotGuard and Japanese romanization) plus the browser-free QuickJS cipher feature.
- Native host boots the recovered core off the UI thread, receives core/mpv events, requests categorized search/Home/Library/entity data, and wires transport/seek/volume and row/collection playback commands.
- Windows lifecycle foundation includes stable taskbar identity, heartbeat lease, second-launch foreground permission, stale-instance recovery, restore/unminimize and Win32 foreground activation.
- Normal core HTTP sockets are retained. Windows automatic/manual browser-proxy selection is applied separately through the recovered registry/PAC discovery path. No VPN implementation was added.

## Commands and results

| Validation | Result |
|---|---|
| `cargo check` after full core + Windows proxy-path integration | PASS — latest clean run completed in 4m 46s; no warnings or errors |
| Post-route-model `cargo check` | PASS — clean cold-target run completed in 4m 30s; no warnings or errors (`src-native-faithful/route-model-check.log`) |
| `cargo fmt --check` after formatting | PASS |
| Direct model/core dependencies | `encore-core`, `innertube`, `serde_json`, `slint`, `tracing`, `tracing-subscriber` |
| Slint UI compile | PASS as part of the build script and `cargo check` |
| Focused Windows lifecycle `cargo xwin check --target x86_64-pc-windows-msvc` | PASS; no warnings or errors (`src-native-faithful/windows-lifecycle-check/windows-check.log`) |
| Full native Windows cross-check | INCOMPLETE: the all-dependency xwin check exceeded the sandbox's 30-minute window while compiling the recovered V8/Skia stack; it was stopped and generated targets were deleted |
| Native shell render under Xvfb + Skia software | PASS before the core bridge was linked; captured at `src-native-faithful/shell-preview.png` |
| Full debug executable link with V8/Skia/core | NOT COMPLETED in the sandbox: the unoptimized link/build exceeded the 30-minute tool window and was stopped to avoid exhausting the filesystem |
| Real Windows execution | NOT RUN |

`src-native-faithful/cargo-check.log` contains the earlier successful full proxy-path check; `route-model-check.log` contains the latest clean model-boundary check. Large generated target trees are disposable validation artifacts and are not release output.

## Important limitations

This is a source milestone, not a release. Core-backed Home, Library, Search, Album, Artist, Playlist, Liked Songs, and daily-mix models are integrated, but Browse, podcasts, audiobooks, settings, right panels and many advanced workflows still contain foundation-only or representative UI. Artwork URL caching/loading, full continuation/action/menu behavior, and the complete parity matrix are not closed. The integrated executable has not been fully linked or run. Windows lifecycle/taskbar/tray/SMTC/DPI/routing/installer acceptance has not been performed.

No installer should be produced from this milestone.