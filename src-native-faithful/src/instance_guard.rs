//! Windows single-instance recovery lease.
//!
//! The legacy single-instance layer can only ask an existing process to show itself. If
//! that process still owns the OS name but its renderer/event loop is hung, every later launch is
//! handed to the dead instance. This small lease runs *before* Tauri and records a renderer pulse.
//! A fresh launcher waits briefly for the incumbent to acknowledge a wake-up. If it cannot, and
//! the recorded executable is this exact executable, the stale process is terminated before the
//! native startup path is registered.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const LEASE_NAME: &str = "instance-lease-v1";
const WAKE_NAME: &str = "instance-wake-v1";
const STALE_AFTER: Duration = Duration::from_secs(12);
const WAKE_WAIT: Duration = Duration::from_secs(4);
const TERM_WAIT: Duration = Duration::from_secs(5);

static HEARTBEAT_MS: AtomicU64 = AtomicU64::new(0);
static WAKE_REQUESTED: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Lease {
    pid: u32,
    written_ms: u64,
    heartbeat_ms: u64,
    exe: PathBuf,
}

impl Lease {
    fn render(&self) -> String {
        format!(
            "version=1\npid={}\nwritten_ms={}\nheartbeat_ms={}\nexe={}\n",
            self.pid,
            self.written_ms,
            self.heartbeat_ms,
            self.exe.display()
        )
    }

    fn parse(text: &str) -> Option<Self> {
        let mut version = None;
        let mut pid = None;
        let mut written_ms = None;
        let mut heartbeat_ms = None;
        let mut exe = None;
        for line in text.lines() {
            let (key, value) = line.split_once('=')?;
            match key {
                "version" if version.is_none() => version = Some(value),
                "pid" if pid.is_none() => pid = value.parse::<u32>().ok(),
                "written_ms" if written_ms.is_none() => written_ms = value.parse::<u64>().ok(),
                "heartbeat_ms" if heartbeat_ms.is_none() => {
                    heartbeat_ms = value.parse::<u64>().ok()
                }
                "exe" if exe.is_none() && !value.is_empty() => exe = Some(PathBuf::from(value)),
                _ => return None,
            }
        }
        if version != Some("1") {
            return None;
        }
        Some(Self { pid: pid?, written_ms: written_ms?, heartbeat_ms: heartbeat_ms?, exe: exe? })
    }

    fn freshest_ms(&self) -> u64 {
        self.written_ms.max(self.heartbeat_ms)
    }
}

pub struct InstanceLease {
    dir: PathBuf,
    owned: bool,
}

impl InstanceLease {
    /// Recover a stale Windows process if needed, then acquire the lease for this process.
    pub fn acquire() -> Self {
        let dir = lease_dir();
        let _ = std::fs::create_dir_all(&dir);
        let lease_path = dir.join(LEASE_NAME);
        let wake_path = dir.join(WAKE_NAME);
        let current_exe = current_exe_normalized();

        if let Some(old) = read_lease(&lease_path) {
            if old.pid != std::process::id() && process_alive(old.pid) {
                let age = Duration::from_millis(now_ms().saturating_sub(old.freshest_ms()));
                // A responsive incumbent receives the request through the native wake path too; this file is an
                // independent liveness challenge for the renderer heartbeat. A very young lease
                // can still be constructing WebView2, so it may not be killed until it has missed
                // the full stale window even if the short challenge gets no answer.
                let challenge = now_ms();
                // This launcher is the foreground process. Grant the incumbent permission before
                // asking it to restore, otherwise Windows may only flash the taskbar button.
                allow_foreground(old.pid);
                let _ = atomic_write(&wake_path, &challenge.to_string());
                let deadline = std::time::Instant::now() + WAKE_WAIT;
                let mut responsive = false;
                while std::time::Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(100));
                    if !process_alive(old.pid) {
                        break;
                    }
                    if read_lease(&lease_path)
                        .is_some_and(|l| l.pid == old.pid && l.heartbeat_ms >= challenge)
                    {
                        responsive = true;
                        break;
                    }
                }
                if responsive || age < STALE_AFTER {
                    // Do not overwrite the incumbent's lease. The normal plugin will hand this
                    // launch off and exit. A startup still inside the grace window gets another
                    // launch to recover it rather than being killed while WebView2 initializes.
                    return Self { dir, owned: false };
                }

                let old_exe = process_exe(old.pid).or_else(|| Some(old.exe.clone()));
                if old_exe.as_deref().is_some_and(|p| same_executable(p, &current_exe)) {
                    eprintln!("Ztunes: recovering unresponsive instance {}", old.pid);
                    if !terminate_and_wait(old.pid, TERM_WAIT) {
                        // Preserve the old lease. Replacing it here would hide a process we failed
                        // to stop and make the next launch believe this short-lived process owns it.
                        return Self { dir, owned: false };
                    }
                } else {
                    // Never terminate an unrelated process after PID reuse or a tampered lease.
                    return Self { dir, owned: false };
                }
            }
        }

        let now = now_ms();
        HEARTBEAT_MS.store(now, Ordering::SeqCst);
        let lease =
            Lease { pid: std::process::id(), written_ms: now, heartbeat_ms: now, exe: current_exe };
        let owned = atomic_write(&lease_path, &lease.render()).is_ok();
        Self { dir, owned }
    }

    pub fn owned(&self) -> bool {
        self.owned
    }

    pub fn poll_wake_request(&self) -> bool {
        if !self.owned {
            return false;
        }
        let path = self.dir.join(WAKE_NAME);
        let requested = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .is_some_and(|stamp| stamp > HEARTBEAT_MS.load(Ordering::SeqCst));
        if requested {
            WAKE_REQUESTED.store(true, Ordering::SeqCst);
        }
        WAKE_REQUESTED.swap(false, Ordering::SeqCst)
    }

    pub fn heartbeat(&self) {
        if !self.owned {
            return;
        }
        let now = now_ms();
        HEARTBEAT_MS.store(now, Ordering::SeqCst);
        let lease = Lease {
            pid: std::process::id(),
            written_ms: now,
            heartbeat_ms: now,
            exe: current_exe_normalized(),
        };
        let _ = atomic_write(&self.dir.join(LEASE_NAME), &lease.render());
    }
}

impl Drop for InstanceLease {
    fn drop(&mut self) {
        if !self.owned {
            return;
        }
        let path = self.dir.join(LEASE_NAME);
        if read_lease(&path).is_some_and(|l| l.pid == std::process::id()) {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn lease_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Ztunes")
}

fn read_lease(path: &Path) -> Option<Lease> {
    Lease::parse(&std::fs::read_to_string(path).ok()?)
}

fn atomic_write(path: &Path, text: &str) -> std::io::Result<()> {
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&tmp, text)?;
    if let Err(first) = std::fs::rename(&tmp, path) {
        // Windows does not replace an existing destination with rename.
        let _ = std::fs::remove_file(path);
        std::fs::rename(&tmp, path).map_err(|_| first)?;
    }
    Ok(())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().min(u64::MAX as u128) as u64)
        .unwrap_or(0)
}

fn current_exe_normalized() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.canonicalize().ok().or(Some(p))).unwrap_or_default()
}

fn normalized_for_compare(path: &Path) -> String {
    path.canonicalize()
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .replace('/', "\\")
        .trim_start_matches("\\\\?\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

fn same_executable(a: &Path, b: &Path) -> bool {
    !a.as_os_str().is_empty()
        && !b.as_os_str().is_empty()
        && normalized_for_compare(a) == normalized_for_compare(b)
}

#[cfg(not(target_os = "windows"))]
fn allow_foreground(_pid: u32) {}
#[cfg(target_os = "windows")]
fn allow_foreground(pid: u32) {
    use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;
    // SAFETY: the PID came from a live lease and Windows validates foreground eligibility.
    unsafe {
        let _ = AllowSetForegroundWindow(pid);
    }
}

#[cfg(not(target_os = "windows"))]
fn process_alive(_pid: u32) -> bool {
    false
}
#[cfg(not(target_os = "windows"))]
fn process_exe(_pid: u32) -> Option<PathBuf> {
    None
}
#[cfg(not(target_os = "windows"))]
fn terminate_and_wait(_pid: u32, _wait: Duration) -> bool {
    false
}

#[cfg(target_os = "windows")]
fn open_process(pid: u32, terminate: bool) -> Option<windows::Win32::Foundation::HANDLE> {
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
    };
    let rights = if terminate {
        PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | PROCESS_TERMINATE
    } else {
        PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE
    };
    // SAFETY: OpenProcess owns no borrowed pointer; the returned handle is closed by each caller.
    unsafe { OpenProcess(rights, false, pid).ok() }
}

#[cfg(target_os = "windows")]
fn process_alive(pid: u32) -> bool {
    use windows::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
    use windows::Win32::System::Threading::GetExitCodeProcess;
    let Some(handle) = open_process(pid, false) else { return false };
    let mut code = 0u32;
    // SAFETY: code is a valid out pointer and handle remains open for the call.
    let alive =
        unsafe { GetExitCodeProcess(handle, &mut code).is_ok() && code == STILL_ACTIVE.0 as u32 };
    unsafe {
        let _ = CloseHandle(handle);
    }
    alive
}

#[cfg(target_os = "windows")]
fn process_exe(pid: u32) -> Option<PathBuf> {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::QueryFullProcessImageNameW;
    let handle = open_process(pid, false)?;
    let mut buf = vec![0u16; 32768];
    let mut len = buf.len() as u32;
    // SAFETY: buf is writable for len UTF-16 units and the process handle remains open.
    let ok = unsafe {
        QueryFullProcessImageNameW(handle, Default::default(), PWSTR(buf.as_mut_ptr()), &mut len)
            .is_ok()
    };
    unsafe {
        let _ = CloseHandle(handle);
    }
    ok.then(|| PathBuf::from(String::from_utf16_lossy(&buf[..len as usize])))
}

#[cfg(target_os = "windows")]
fn terminate_and_wait(pid: u32, wait: Duration) -> bool {
    use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{TerminateProcess, WaitForSingleObject};
    let Some(handle) = open_process(pid, true) else { return false };
    // SAFETY: handle names the selected process and stays open through the wait.
    let stopped = unsafe {
        TerminateProcess(handle, 1).is_ok()
            && WaitForSingleObject(handle, wait.as_millis().min(u32::MAX as u128) as u32)
                == WAIT_OBJECT_0
    };
    unsafe {
        let _ = CloseHandle(handle);
    }
    stopped
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lease(age: u64) -> Lease {
        Lease {
            pid: 42,
            written_ms: age,
            heartbeat_ms: age + 1,
            exe: PathBuf::from(r"C:\Program Files\Ztunes\Ztunes.exe"),
        }
    }

    #[test]
    fn lease_round_trip_is_strict() {
        let value = lease(10);
        assert_eq!(Lease::parse(&value.render()), Some(value));
        assert!(Lease::parse("version=1\npid=42\nexe=x\n").is_none());
        assert!(Lease::parse("version=1\npid=42\npid=43\nwritten_ms=1\nheartbeat_ms=1\nexe=x\n")
            .is_none());
        assert!(Lease::parse("version=2\npid=42\nwritten_ms=1\nheartbeat_ms=1\nexe=x\n").is_none());
    }

    #[test]
    fn freshest_timestamp_prefers_renderer_pulse() {
        let mut value = lease(10);
        value.heartbeat_ms = 40;
        assert_eq!(value.freshest_ms(), 40);
    }

    #[test]
    fn executable_comparison_normalizes_case_and_separators() {
        assert!(same_executable(
            Path::new(r"C:\Program Files\Ztunes\ZTUNES.EXE"),
            Path::new("c:/program files/ztunes/ztunes.exe")
        ));
        assert!(!same_executable(Path::new("a.exe"), Path::new("b.exe")));
    }

    #[test]
    fn old_lease_age_uses_saturating_math() {
        let recent = lease(now_ms());
        assert!(Duration::from_millis(now_ms().saturating_sub(recent.freshest_ms())) < STALE_AFTER);
        let old = lease(1);
        assert!(Duration::from_millis(now_ms().saturating_sub(old.freshest_ms())) >= STALE_AFTER);
    }
}
