//! Persist the native window's last normal frame and maximized state.

use std::path::PathBuf;
use std::sync::Mutex;

use slint::{PhysicalPosition, PhysicalSize, Window};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SavedFrame {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    maximized: bool,
}

static LAST: Mutex<Option<SavedFrame>> = Mutex::new(None);

pub fn restore(window: &Window) {
    let Some(frame) = load() else {
        return;
    };
    *LAST.lock().unwrap_or_else(|error| error.into_inner()) = Some(frame);
    window.set_size(PhysicalSize::new(frame.width.max(1000), frame.height.max(700)));
    if crate::native_windows::frame_intersects_monitor(frame.x, frame.y, frame.width, frame.height)
    {
        window.set_position(PhysicalPosition::new(frame.x, frame.y));
    }
    window.set_maximized(frame.maximized);
}

pub fn save_if_changed(window: &Window) {
    if window.is_minimized() {
        return;
    }
    let maximized = window.is_maximized();
    let previous = *LAST.lock().unwrap_or_else(|error| error.into_inner());
    let next = if maximized {
        let Some(previous) = previous else {
            return;
        };
        SavedFrame { maximized: true, ..previous }
    } else {
        let size = window.size();
        if size.width < 1000 || size.height < 700 {
            return;
        }
        let position = window.position();
        SavedFrame {
            x: position.x,
            y: position.y,
            width: size.width,
            height: size.height,
            maximized: false,
        }
    };
    if previous == Some(next) {
        return;
    }
    *LAST.lock().unwrap_or_else(|error| error.into_inner()) = Some(next);
    let value = serde_json::json!({
        "x": next.x,
        "y": next.y,
        "width": next.width,
        "height": next.height,
        "maximized": next.maximized,
    });
    let path = path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(bytes) = serde_json::to_vec_pretty(&value) {
        let temporary = path.with_extension("tmp");
        if std::fs::write(&temporary, bytes).is_ok() {
            if std::fs::rename(&temporary, &path).is_err() {
                let _ = std::fs::remove_file(&path);
                let _ = std::fs::rename(&temporary, &path);
            }
        }
    }
}

fn load() -> Option<SavedFrame> {
    let value: serde_json::Value = serde_json::from_slice(&std::fs::read(path()).ok()?).ok()?;
    let frame = SavedFrame {
        x: value.get("x")?.as_i64()?.try_into().ok()?,
        y: value.get("y")?.as_i64()?.try_into().ok()?,
        width: value.get("width")?.as_u64()?.try_into().ok()?,
        height: value.get("height")?.as_u64()?.try_into().ok()?,
        maximized: value.get("maximized").and_then(|value| value.as_bool()).unwrap_or(false),
    };
    (frame.width >= 1000 && frame.height >= 700).then_some(frame)
}

fn path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Ztunes")
        .join("window-state.json")
}
