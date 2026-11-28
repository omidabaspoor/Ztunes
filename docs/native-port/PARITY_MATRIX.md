# Ztunes native Windows port — feature and screen parity matrix

**Source of truth:** recovered application under `ui/src/`, the reusable Rust core under `crates/`, and the shipped alpha.8 build as a runtime reference.

**Architecture constraint:** the replacement UI is native Rust/Slint only. No Tauri, Wry, WebView2, HTML, or browser-rendered application surfaces are permitted in the product. The rejected alpha.9 UI is not a product baseline.

Status legend: `REFERENCE` = inventoried from the recovered app; `FOUNDATION` = native structure exists; `PARTIAL PORT` = real recovered behavior/data is wired but the full workflow is not closed; `PORT` = behavior/data wiring is still to be ported; `WIN TEST` = must pass on real Windows before acceptance.

## 1. Application shell and lifecycle

| Surface / behavior | Recovered source | Native target | Current status | Acceptance evidence |
|---|---|---|---|---|
| 64px top bar | `ui/src/lib/shell/TopBar.svelte` | Exact native shell row, centered home/search, back/forward/logo, profile/bell, Windows controls | FOUNDATION | Pixel comparison at 100/125/150/200% DPI |
| Three-panel body | `ui/src/routes/+layout.svelte` | Library + main + optional right panel, rounded dark surfaces, 8px app gaps | FOUNDATION | Screenshots at narrow/default/wide sizes |
| Resizable library | `LibrarySidebar.svelte`, `layout.svelte`, `ResizeHandle.svelte` | Drag resize, 72px rail, persisted width, keyboard nudge, expanded library view | PORT | Resize/restore test matrix |
| Resizable right panel | `RightPanel.svelte`, `ResizeHandle.svelte` | Now playing / queue / devices, close/reopen, persisted width | PORT | Resize/restore and view-switch tests |
| 72px player bar | `PlayerBar.svelte` | Three-zone native player bar, transport, seek, volume, advanced controls | PARTIAL PORT — real playback clocks, transport, seek, volume, shuffle/repeat, rating, spoken-word speed/chapters, device access and active sleep-timer access; video and remaining advanced controls remain | Pixel + playback interaction tests |
| Lyrics takeover | `LyricsTakeover.svelte` | Native full-width view preserving underlying state | PORT | Open/close/route/scroll restoration tests |
| Theater mode | `TheaterMode.svelte` | Native theater surface | PORT | Playback/video test |
| Miniplayer | `MiniPlayer.svelte` | Separate native window and lifecycle | PORT | Multi-window taskbar/DPI test |
| Window restore/foreground | recovered instance behavior + Win32 | Stable AUMID, heartbeat lease, second-launch permission/handoff, stale recovery, restore + foreground | FOUNDATION — source integrated; focused MSVC checks PASS | Real Windows scripted/manual test |
| Tray / close policy | old shell + native Win32 reference | Preserve settings-driven close/minimize/tray behavior | FOUNDATION — native tray, playback/menu synchronization, restore/Quit, close-to-tray preference; host + focused MSVC checks PASS | Real Windows tray tests |
| SMTC / media keys | `src-native/src/media.rs` | Preserve metadata and transport integration | FOUNDATION — native owner thread and recovered `MediaControls` wiring; host + focused MSVC checks PASS | Real Windows SMTC/media-key tests |
| DPI / resize | recovered layout + Win32 behavior | Stable per-monitor DPI, custom frame, minimum-size behavior, persisted normal frame | FOUNDATION — PMv2 startup, frameless controls, monitor-safe persistence; host + focused MSVC checks PASS | Real multi-monitor Windows test |

## 2. Navigation and main screens

| Route / screen | Recovered source | Required native parity | Status |
|---|---|---|---|
| Home | `routes/+page.svelte` | Chips, shortcuts, dynamic shelves, sign-in state, podcasts, audiobooks, cache/live updates | PARTIAL PORT — real smart shortcuts/music shelves, recovered podcast/audiobook chip shelves, cached artwork, loading/offline/retry and `home-changed`; sign-in and full shelf/continuation coverage remain |
| Your Library | `lib/shell/LibrarySidebar.svelte`, library routes | Real saved/local items, filters, expanded grid, ordering and actions | PARTIAL PORT — real saved/local sidebar rows plus dedicated recovered Playlists/Artists/Albums grids with cached artwork, stale-filter/folder guards, refresh/empty/error states, normal entity navigation, recovered-order Recents plus A–Z/Z–A sorting, and nested folder all/root/exact views. Native create/rename/safe-delete and playlist move-to-folder/root call the recovered APIs; drag/custom ordering, broader context actions and resizable width remain |
| Search / Browse | `routes/search/+page.svelte` | Live query, suggestions, categorized overview, filters, corrections, lyrics blend, continuations | PARTIAL PORT — 280ms debounced recovered history/completion typeahead with mixed song/entity quick results and accepted-query guards, categorized overview, correction/fallback text, late lyrics-match blending with id deduplication, full songs/artists/albums/playlists pages with append continuations, merged podcast-show search, and real Moods & Genres/category grids; Browse-grid continuations remain |
| Albums | `routes/album/[id]/+page.svelte` | Header, actions, discs/tracks, metadata, recommendations, menus | PARTIAL PORT — real header/tracks/description/related shelf, contextual playback, save/remove, collection download and track continuation; discs and menus remain |
| Artists | `routes/artist/[id]/+page.svelte` | Hero, top tracks, discography, related, follow/action workflows | PARTIAL PORT — real artist header/top songs/first carousel, contextual playback and follow/unfollow; complete sections and menus remain |
| Discography | artist/discography routes | Filters, releases, continuation | PORT |
| Playlists | `routes/playlist/[id]/+page.svelte` | Header, ownership, editing, sorting, rows, recommendations, collaboration/privacy | PARTIAL PORT — real Playlist/Liked/daily-mix header + rows, contextual playback, collection download and visible continuation append; Library creates account/local playlists in the selected folder and moves ordinary playlists across nested folders/root. Owned playlists edit title/description, delete with confirmation, remove tracks, and move tracks up/down through recovered APIs. Track sorting, recommendations, privacy/collaboration and add-to-playlist remain |
| Podcasts / shows | show routes and podcast components | Show page, episode list, follow, filters, resume/progress | PARTIAL PORT — recovered Home/Browse shelves, categories, show metadata, playable/progress-decorated episode rows, follow/unfollow, collection download, continuation append, live progress refresh, and dedicated episode details with full plain-text show notes, actions and chapters; filters and rich-text note links/timestamps remain |
| Episodes | episode routes | Details, chapters, speed, resume, save/download | PARTIAL PORT — real episode `SongItem` playback/resume, progress rows, 0.75×–3× speed, save/remove, played/unplayed, individual/show download, and native recovered-source chapter panel with seek; dedicated details/show notes and rich chapter links/art remain |
| Audiobooks | audiobook routes/components | Browse, saved books, chapters, progress, resume | PARTIAL PORT — recovered Home/Browse/genre shelves, book metadata, cached covers, chapter progress/played actions/downloads, recovered resume chapter, spoken-word speed, book save/remove and collection download; dedicated chapter details remain |
| Charts | charts routes | Chart categories and playable lists | PORT |
| Genres / moods | genre routes | Browse tiles, entity pages, continuation | PARTIAL PORT — recovered mood sections, `get_browse_grid` cards and cached artwork are native; continuation remains |
| History | history route | Recently played and actions | PARTIAL PORT — recovered account history date groups, playable rows and signed-out/empty/error/refresh states are native; per-row menus/actions and local/account merged history remain |
| Local files | local-files route/components | Folder management, scan, list, metadata, playback | PARTIAL PORT — native Windows folder picker, recovered watched-folder add/remove and scan, native list and `SongItem` playback; richer metadata/artwork/import states remain |
| Content feed / What's New | feed/smart components | Bell state, release feed, mark-seen behavior | PORT |
| Radio | radio routes | Radio source, generated queue, refresh/continuation | PORT |
| Mixes | mix routes | Mix pages and generated playback source | PORT |
| New releases | release routes | Shelves/list and continuation | PORT |
| Made for You | smart routes/components | Personalized surfaces and recommendation explanations | PORT |
| Settings | `routes/settings/+page.svelte` | All existing sections, controls, account/proxy/playback/local files/about | PARTIAL PORT — recovered get/set APIs for quality, Autoplay, normalization, crossfade, video/history, podcast SponsorBlock/country, write-only Podcast Index key/secret replacement/clearing, auto/direct proxy and close-to-tray, plus native local files/downloads/audio-device panels. Account state, opaque-selector YouTube identity switching, saved-Google-account switching/removal, required identity selection, and guarded sign-out/cancel call recovered APIs without exposing secrets; the isolated new-account cookie-capture host, manual proxy and advanced sections remain |
| Stats | stats routes | Existing stats cards/charts/history | PARTIAL PORT — recovered listening totals, plays/songs/artists/episodes, streaks, top songs/artists/albums, four time windows, cached art, playback/navigation and guarded history clear are native; day/hour charts, comparison detail and calendar remain |

## 3. Reusable interaction surfaces

| Surface | Recovered source | Native requirement | Status |
|---|---|---|---|
| Cards / shelves / shortcut tiles | `ui/src/lib/kit/` | Same spacing, typography, hover/press, play affordances | PARTIAL PORT — core-backed native models/navigation plus on-disk recovered-thumbnail caching and native image rendering; full variants/actions remain |
| Track tables / rows | kit + entity pages | Columns, responsive hiding, multi-select, context actions, drag/drop | PARTIAL PORT — real rows and exact-index playback; owned playlist rows also expose recovered remove and up/down movement. Columns, selection, menus and drag/drop remain |
| Menus / tooltips | `kit/menus`, `Tooltip`, `IconButton` | Native popup positioning, keyboard navigation, dismissal | FOUNDATION primitives; PORT coverage |
| Dialogs | playlist/share/import/channel/tempo dialogs | Native modality, focus trapping, validation, undo/toasts | PORT |
| Playlist editor | playlist components | Create, edit details, reorder/add/remove, folder workflows | PARTIAL PORT — native account/local creation with description and selected-folder placement plus owned-playlist title/description editing, guarded deletion, row removal and up/down reorder call recovered APIs. Nested folder creation/rename/safe-delete and playlist folder/root moves are native; add-to-playlist, drag reorder, privacy and collaboration remain |
| Queue | `shell/panels/QueueView.svelte` | Now/next, reorder, remove, source behavior | PARTIAL PORT — live grouped snapshot/events, row play/remove/up-down reorder, manual clear, source, previous context and Autoplay; drag interaction/recent/enhance remain |
| Now playing panel | `NowPlayingView.svelte`, nowplaying components | Cover/video, credits, lyrics preview, chapters, artist/context cards | PARTIAL PORT — live cached artwork, title/artist/source/rating/clocks, playback controls, lyrics access, spoken-word speed, seekable chapters, and recovered 5–60-minute/end-of-item sleep timer with countdown/cancel/event sync; video/credits/artist cards remain |
| Devices | `DevicesView.svelte`, devices state | Device status and active-device sync | PARTIAL PORT — recovered mpv enumeration, selected/active state, system-default mode, immediate switch, page/right-panel views and hot-plug refresh; real-Windows runtime acceptance remains |
| Lyrics | lyrics components | Synced/unsynced, scroll, provider states, takeover | PARTIAL PORT — recovered cached/provider lyrics, synchronized highlighting, plain text, translation/romanization, attribution/status and click-to-seek; takeover/provider selection/editing remain |
| Downloads | downloads components | State, progress, offline behavior, filters | PARTIAL PORT — recovered collections/totals/statuses, live active-transfer percentage, Offline Mode, retry/remove/remove-all, entity collection adds, quality, Windows folder migration, metered access and listened-track auto-cache/limit controls. Per-collection detail now shows all durable queued/downloading/downloaded/failed rows, compacted core failure text, attempt counts, filters, downloaded playback, individual retry, and membership removal that preserves shared files; richer confirmations and aggregate error UX remain |
| Equalizer | equalizer components | Presets/bands/enabled state, backend wiring | PARTIAL PORT — recovered live EQ state, enable/bypass, full preset cycling, automatic preamp and six persisted ±1 dB native band controls apply directly to mpv; drag sliders/response graph and real-Windows audio acceptance remain |
| Smart shuffle / recommendations | smart components | Mode cycle, injected recommendations, explanation | PORT |
| Sign in / account | `ChannelPicker.svelte`, `settings/profileMenu.ts`, settings/sign-in components | Existing account workflow and state | PARTIAL PORT — recovered account snapshot/auth-event refresh, cached profile and choice artwork, display-only YouTube identity/saved-account rows, opaque-selector identity switching, saved-Google-account switching/removal, required multi-channel selection, and guarded removal/sign-out/cancel are native. Cookies and delegated IDs remain in recovered Rust state. A platform-owned isolated cookie-capable webview host for adding a new account remains, plus real-Windows runtime acceptance |
| Share / import | dialogs | Existing link/import workflows | PORT |
| Keyboard shortcuts | shortcut registry/sheet | Full command set and discoverability | PORT |
| Drag and drop | dnd modules | Library ordering/folders, queue, playlist drops, file import | PORT |
| Context menus | menu definitions | Entity/track actions based on ownership/state | PORT |
| Toasts / undo / confirmations | kit hosts | Native notifications and reversible actions | PORT |

## 4. Core, playback, and network

| Capability | Source | Native requirement | Status |
|---|---|---|---|
| Existing Rust data/core | `crates/core`, `crates/innertube`, sibling crates | Reuse, do not replace with mock/demo backend | PARTIAL PORT — direct boot plus Home/Library/Search/Browse/entity/podcast/audiobook/settings/queue models; remaining APIs/workflows still to expose |
| QuickJS/V8 requirements | recovered core/orchestrator | Preserve token/cipher/runtime behavior | FOUNDATION integrated and host-check PASS; runtime acceptance pending |
| libmpv playback | recovered backend + native media reference | Track start, seek, pause, volume, repeat/shuffle, error recovery | PARTIAL PORT — single/context/queue-index playback, seek/volume, shuffle/repeat, Autoplay, queue mutation, and recovered sleep-timer fade/pause/end-of-current behavior are wired; full runtime/error/advanced acceptance pending |
| Podcasts/audiobooks progress | recovered modules | Resume, speed/chapters, saved state | PARTIAL PORT — recovered progress decorates native rows and refreshes from events, audiobook Play resumes at the recovered chapter, episode speed/save/played/download actions are wired, dedicated episode details expose full plain-text show notes, and recovered chapter sources render with cached artwork, validated external links and play-at-offset/seek behavior; rich-text show-note interaction remains |
| Local playback | local-file backend | Metadata, seek, artwork, errors | PARTIAL PORT — recovered scan/model and exact `SongItem` playback are wired; artwork, richer metadata and error UX remain |
| Normal Windows routing | Rust HTTP/core | Follow OS routes including external Hiddify/V2Ray/Windscribe TUN | DESIGN PRESERVED; WIN TEST |
| Automatic/manual proxy | `src-tauri/src/windows_proxy.rs`, settings | Preserve separate proxy modes; no embedded VPN | PARTIAL PORT — discovery integrated before shared HTTP assembly and native settings switch auto/direct; manual endpoint editor and WIN TEST remain |
| Installer/runtime payload | historical installer scripts | Native payload, dependencies, uninstall/upgrade | DEFER until parity is substantial |

## 5. Visual tokens locked from recovered UI

- App background `#050506`; base panel `#0b0b0d`; highlighted panel `#151518`; menu `#1a1a1e`.
- Ztunes signal red `#ff1838`; hover `#ff3550`; press `#db0d2a`; accent text `#ff5167`.
- Text: white, subdued `#b3b3b3`, meta `#cdcdcd`, dim `#7c7c7c`.
- Shell: 64px top bar, 8px outer gutters/gaps, 72px player, rounded panels, subtle white borders/shadows.
- Typography: recovered UI uses Figtree with native system-font fallback where redistribution/runtime font loading is not yet wired.
- Product identity: use the recovered Ztunes mark/assets under `ui/static/brand/`, not the magenta mock icon visible in older illustrative screenshots.

## 6. Phase gates

1. **Shell gate:** exact native shell, resizing, navigation model, popup primitives, player layout.
2. **Browse gate:** Home, search, albums, artists, playlists with real core data.
3. **Long-tail gate:** podcasts, audiobooks, local files, downloads, settings, stats, smart surfaces.
4. **Workflow gate:** dialogs, menus, drag/drop, playlist editing, lyrics, queue/devices, miniplayer/theater.
5. **Windows gate:** lifecycle/taskbar/single-instance/tray/SMTC/DPI/routing/playback tests on real Windows.
6. **Packaging gate:** only after the matrix is substantially complete and Windows failures are resolved.

No installer should be presented as an accepted Ztunes native release before gates 1–5 pass.