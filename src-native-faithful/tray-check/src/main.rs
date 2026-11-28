#[path = "../../src/native_tray.rs"]
mod native_tray;

fn main() {
    if let Ok(tray) = native_tray::NativeTray::new() {
        tray.sync(false, "Nothing playing", "");
        let _: Vec<native_tray::TrayAction> = tray.poll_actions();
    }
}
