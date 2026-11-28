// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Runs before Tauri, the database and the webview so release builds never fail completely
    // silently. On Windows this also installs a native panic dialog and writes startup.log.
    app_lib::install_startup_diagnostics();
    app_lib::run();
}
