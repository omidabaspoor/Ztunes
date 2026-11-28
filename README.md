# Ztunes

**Ztunes** is a Windows 10/11 desktop music player built with Tauri, Rust, SvelteKit, WebView2, SQLite, and libmpv.

It uses YouTube Music as its catalogue and playback source. Spotify support is for importing and matching playlists, liked tracks, albums, artists, and listening history to playable YouTube Music items; Ztunes does not stream audio from Spotify.

> Current status: **1.1.0-alpha.1 — foundation/recovery build.** This source is under active reconstruction and is not yet a signed public release.

## Product direction

- Windows 10/11 first
- Dark, minimal Ztunes interface with signal-red `#ff4b4b` branding
- Local SQLite library, playlists, likes, history, downloads, and settings
- YouTube Music playback with optional Google/YouTube sign-in
- Spotify import and matching without asking for a Spotify password
- Explicit migration from prior Spotless/Encore application data
- Signed NSIS and MSI distribution before public release

## Safety and compatibility

Ztunes uses its own application identity:

- Product and binary: `Ztunes`
- Bundle identifier: `app.ztunes.desktop`
- Primary deep-link scheme: `ztunes://`

On first launch, the app can migrate existing data from `app.spotless.desktop` or, as an older fallback, `app.encore.desktop`. New links use `ztunes://`; the `spotless://` and `encore://` schemes remain accepted as compatibility aliases.

The inherited updater has been removed. Update checks remain disabled until Ztunes has its own signed release feed. Device-sync UI is also disabled until an official Ztunes companion exists.

## Development

### Prerequisites

- Windows 10 or Windows 11 x64
- Rust stable with the MSVC toolchain
- Visual Studio Build Tools with Desktop development with C++
- Node.js 24 and Corepack/pnpm
- Microsoft Edge WebView2 Runtime
- x64 `libmpv-2.dll` plus an MSVC `mpv.lib` import library

See [`docs/BUILD-PLATFORMS.md`](docs/BUILD-PLATFORMS.md) for the complete Windows setup and packaging procedure.

### Validate the source

```powershell
corepack pnpm --dir ui install --frozen-lockfile
corepack pnpm --dir ui check
npx --yes node@24 ui/src/lib/run-checks.mjs
corepack pnpm --dir ui build
cargo check --workspace
cargo test -p ztunes-app --lib
```

### Run in development

After configuring the libmpv linker path and placing `libmpv-2.dll` in `src-tauri`:

```powershell
cargo tauri dev
```

### Build Windows installers

```powershell
cargo tauri build
```

The Windows override builds both NSIS and MSI packages. Do not distribute unsigned alpha packages as public releases.

## Recovered-source provenance

The supplied Ztunes Setup executable was traced to the open-source Spotless codebase:

- Spotless tag `v1.0.4-rc.5`
- Base commit `e1bdc7ec9d86841a3ff2a2b044abe3791466c013`
- Spotless itself is based on Limusic

The reconstructed source preserves GPL attribution and is being changed through explicit migration rather than destructive bulk renaming. See [`RECOVERY_NOTES_FA.md`](RECOVERY_NOTES_FA.md) for the recovery and validation record.

## Licence and attribution

Ztunes is free software under the [GNU General Public License v3.0 or later](LICENSE).

Ztunes is based on [Spotless](https://github.com/fjenn/spotless), which is based on [Limusic](https://github.com/SimoHypers/limusic). Their copyright notices, source availability, and GPL terms must remain with redistributed builds.

Ztunes is an independent application. It is not affiliated with or endorsed by YouTube, Google, or Spotify. It does not host or redistribute music.
