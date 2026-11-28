#[path = "../../src/instance_guard.rs"]
mod instance_guard;
#[path = "../../src/native_windows.rs"]
mod native_windows;

fn main() {
    native_windows::set_per_monitor_dpi_awareness();
    native_windows::set_app_user_model_id();
    let lease = instance_guard::InstanceLease::acquire();
    let _ = lease.owned();
    lease.heartbeat();
    let _ = lease.poll_wake_request();
    let _ = native_windows::current_process_window_handle();
    let _ = native_windows::frame_intersects_monitor(0, 0, 1280, 720);
    let _ = native_windows::restore_current_process_window();
}
