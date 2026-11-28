//! Win32 lifecycle helpers used by the browser-free Slint window.

use windows::core::{BOOL, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{MonitorFromRect, MONITOR_DEFAULTTONULL};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Shell::{SetCurrentProcessExplicitAppUserModelID, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, EnumWindows, GetWindowThreadProcessId, IsWindowVisible, SetForegroundWindow,
    ShowWindowAsync, SW_RESTORE, SW_SHOWNORMAL,
};

/// Opt into per-monitor-v2 DPI before Slint creates the first native window.
pub fn set_per_monitor_dpi_awareness() {
    // SAFETY: the predefined process-awareness context is valid for this call. Windows may reject
    // it when a launcher manifest already fixed the process context; that state is already correct.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

/// Stable taskbar identity across direct launches, shortcuts, installer upgrades and restore.
pub fn set_app_user_model_id() {
    let id: Vec<u16> = "Ztunes.Desktop.Native".encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: `id` is NUL terminated and lives for the duration of the call.
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(PCWSTR(id.as_ptr()));
    }
}

/// Open a recovered chapter/show-notes link with the user's registered Windows handler.
#[allow(dead_code)]
pub fn open_external(value: &str) {
    let lower = value.trim().to_ascii_lowercase();
    if !lower.starts_with("https://")
        && !lower.starts_with("http://")
        && !lower.starts_with("mailto:")
    {
        return;
    }
    let verb: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    let target: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: both strings are NUL-terminated and stay alive through this synchronous Shell call.
    unsafe {
        let _ = ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

/// Return the first visible top-level Slint window owned by this process.
pub fn current_process_window_handle() -> Option<isize> {
    #[repr(C)]
    struct Search {
        pid: u32,
        found: HWND,
    }

    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
        let search = &mut *(data.0 as *mut Search);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == search.pid && IsWindowVisible(hwnd).as_bool() {
            search.found = hwnd;
            return false.into();
        }
        true.into()
    }

    let mut search = Search { pid: std::process::id(), found: HWND::default() };
    // SAFETY: the callback receives a valid pointer to `search` for this synchronous enumeration.
    unsafe {
        let _ = EnumWindows(Some(visit), LPARAM((&mut search as *mut Search) as isize));
    }
    (!search.found.0.is_null()).then_some(search.found.0 as isize)
}

/// Whether any Windows monitor intersects this physical-pixel frame.
pub fn frame_intersects_monitor(x: i32, y: i32, width: u32, height: u32) -> bool {
    let right = i64::from(x) + i64::from(width);
    let bottom = i64::from(y) + i64::from(height);
    let rect = RECT {
        left: x,
        top: y,
        right: right.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
        bottom: bottom.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
    };
    // SAFETY: `rect` is valid for the duration of this synchronous Win32 call.
    unsafe { !MonitorFromRect(&rect, MONITOR_DEFAULTTONULL).0.is_null() }
}

/// Restore and foreground the top-level Slint window owned by this process.
pub fn restore_current_process_window() -> bool {
    #[repr(C)]
    struct Search {
        pid: u32,
        found: HWND,
    }

    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> BOOL {
        let search = &mut *(data.0 as *mut Search);
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == search.pid {
            search.found = hwnd;
            return false.into();
        }
        true.into()
    }

    let mut search = Search { pid: std::process::id(), found: HWND::default() };
    // SAFETY: the callback receives a valid pointer to `search` for this synchronous enumeration.
    unsafe {
        let _ = EnumWindows(Some(visit), LPARAM((&mut search as *mut Search) as isize));
        if search.found.0.is_null() {
            return false;
        }
        let _ = ShowWindowAsync(search.found, SW_RESTORE);
        let _ = BringWindowToTop(search.found);
        SetForegroundWindow(search.found).as_bool()
    }
}
