#[path = "../../src/native_frame.rs"]
mod native_frame;
#[path = "../../src/native_windows.rs"]
mod native_windows;

fn main() {
    let _restore: fn(&slint::Window) = native_frame::restore;
    let _save: fn(&slint::Window) = native_frame::save_if_changed;
    native_windows::set_per_monitor_dpi_awareness();
    native_windows::set_app_user_model_id();
    let _ = native_windows::current_process_window_handle();
    let _ = native_windows::restore_current_process_window();
    let _ = native_windows::frame_intersects_monitor(0, 0, 1280, 720);
}
