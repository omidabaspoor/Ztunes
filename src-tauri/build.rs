fn main() {
    // Last.fm API credentials live in a gitignored `lastfm.keys` next to this file (the repo is
    // public — they must never be tracked). Format: `LIMUSIC_LASTFM_API_KEY=…` and
    // `LIMUSIC_LASTFM_API_SECRET=…`, one per line. Exported as compile-time env for `option_env!`
    // in lastfm.rs; missing file just means the scrobbler reports "not configured".
    println!("cargo:rerun-if-changed=lastfm.keys");
    if let Ok(keys) = std::fs::read_to_string("lastfm.keys") {
        for line in keys.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let (k, v) = (k.trim(), v.trim());
                if k == "LIMUSIC_LASTFM_API_KEY" || k == "LIMUSIC_LASTFM_API_SECRET" {
                    println!("cargo:rustc-env={k}={v}");
                }
            }
        }
    }
    // tauri-build watches tauri.conf.json but not the icons it embeds, so editing a PNG here
    // leaves `generate_context!` emitting the old `default_window_icon` (window, tray, taskbar).
    println!("cargo:rerun-if-changed=icons");

    // libmpv2-sys asks the MSVC linker for `mpv.lib`. Keep the checked-in import library next to
    // its matching DLL and make both native Windows builds and cargo-xwin builds find it without a
    // machine-specific LIB/RUSTFLAGS setting.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let runtime = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap())
            .join("windows-runtime");
        println!("cargo:rustc-link-search=native={}", runtime.display());
        println!("cargo:rerun-if-changed=windows-runtime/mpv.lib");
    }

    tauri_build::build()
}
