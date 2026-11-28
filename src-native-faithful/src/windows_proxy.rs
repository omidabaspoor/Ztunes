//! Native host: consent-based Chrome/Windows proxy discovery.
//!
//! Chrome on Windows normally follows either its enterprise proxy policy or the current user's
//! WinINET "Internet Settings" proxy. Reading those two documented registry locations lets Ztunes
//! use the same local HTTP/SOCKS endpoint without requiring a whole-system VPN tunnel. A proxy
//! supplied only by a Chrome extension is intentionally out of reach: extension state is private
//! browser data, so the Settings page asks the user to enter that endpoint manually instead.

use encore_core::db::Db;
use std::os::windows::process::CommandExt;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CHROME_POLICY_HKCU: &str = r"HKCU\Software\Policies\Google\Chrome";
const CHROME_POLICY_HKLM: &str = r"HKLM\Software\Policies\Google\Chrome";
const INTERNET_SETTINGS: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings";

/// Automatic mode on a fresh install, unless an older build already has a manual `proxy` value.
/// `LIMUSIC_PROXY` remains the highest-priority explicit override in `boot::resolve_proxy_with`.
pub fn detect(db: &Db) -> Option<String> {
    let old_manual = db.get_setting("proxy").is_some_and(|p| !p.trim().is_empty());
    let mode = db.get_setting("proxy_mode").unwrap_or_else(|| {
        if old_manual {
            "manual".into()
        } else {
            "auto".into()
        }
    });
    if mode != "auto" {
        return None;
    }

    let found = chrome_policy_proxy()
        .map(|p| (p, "Chrome policy"))
        .or_else(|| windows_proxy().map(|p| (p, "Windows/Chrome")));
    if let Some((proxy, source)) = found {
        let scheme = proxy.split_once("://").map_or("http", |(s, _)| s);
        tracing::info!(source, scheme, "using automatically detected browser proxy");
        Some(proxy)
    } else {
        tracing::info!("automatic browser proxy: none detected, using direct connection");
        None
    }
}

fn chrome_policy_proxy() -> Option<String> {
    for key in [CHROME_POLICY_HKCU, CHROME_POLICY_HKLM] {
        let mode = reg_value(key, "ProxyMode").unwrap_or_default();
        if mode.eq_ignore_ascii_case("direct") {
            return None;
        }
        if matches!(mode.to_ascii_lowercase().as_str(), "fixed_servers" | "system") {
            if let Some(proxy) = reg_value(key, "ProxyServer").and_then(|s| normalize(&s)) {
                return Some(proxy);
            }
        }
    }
    None
}

fn windows_proxy() -> Option<String> {
    let enabled = reg_value(INTERNET_SETTINGS, "ProxyEnable").unwrap_or_default();
    let enabled = enabled.trim().trim_start_matches("0x");
    if u32::from_str_radix(enabled, 16).ok().or_else(|| enabled.parse().ok()).unwrap_or(0) != 0 {
        if let Some(proxy) = reg_value(INTERNET_SETTINGS, "ProxyServer").and_then(|s| normalize(&s))
        {
            return Some(proxy);
        }
    }
    // Chrome's "Use system proxy settings" also honours an explicit PAC URL. Resolve it through
    // Windows' own WinHTTP PAC engine for a YouTube Music request; never download or execute the
    // script inside Ztunes itself.
    reg_value(INTERNET_SETTINGS, "AutoConfigURL").and_then(|url| pac_proxy(&url))
}

fn pac_proxy(pac_url: &str) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{GlobalFree, HGLOBAL};
    use windows::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpGetProxyForUrl, WinHttpOpen, WINHTTP_ACCESS_TYPE_NO_PROXY,
        WINHTTP_AUTOPROXY_CONFIG_URL, WINHTTP_AUTOPROXY_OPTIONS, WINHTTP_PROXY_INFO,
    };

    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let agent = wide("Ztunes proxy discovery");
    let target = wide("https://music.youtube.com/");
    let pac = wide(pac_url.trim());
    // SAFETY: WinHTTP receives live NUL-terminated buffers. Its returned strings are copied before
    // they are released with GlobalFree, and the session is closed on every result path.
    unsafe {
        let session = WinHttpOpen(
            PCWSTR(agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_NO_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return None;
        }
        let mut options = WINHTTP_AUTOPROXY_OPTIONS {
            dwFlags: WINHTTP_AUTOPROXY_CONFIG_URL,
            lpszAutoConfigUrl: PCWSTR(pac.as_ptr()),
            fAutoLogonIfChallenged: true.into(),
            ..Default::default()
        };
        let mut info = WINHTTP_PROXY_INFO::default();
        let result =
            WinHttpGetProxyForUrl(session, PCWSTR(target.as_ptr()), &mut options, &mut info);
        let _ = WinHttpCloseHandle(session);
        let proxy = if result.is_ok() && !info.lpszProxy.is_null() {
            info.lpszProxy.to_string().ok()
        } else {
            None
        };
        for p in [info.lpszProxy, info.lpszProxyBypass] {
            if !p.is_null() {
                let _ = GlobalFree(Some(HGLOBAL(p.0.cast())));
            }
        }
        proxy.and_then(|p| normalize(&p))
    }
}

fn reg_value(key: &str, value: &str) -> Option<String> {
    let output = Command::new("reg.exe")
        .args(["query", key, "/v", value])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    for line in text.lines() {
        for marker in ["REG_SZ", "REG_EXPAND_SZ", "REG_DWORD"] {
            if let Some((_, tail)) = line.split_once(marker) {
                let value = tail.trim();
                if !value.is_empty() {
                    return Some(value.to_owned());
                }
            }
        }
    }
    None
}

/// Chrome accepts `host:port`, one URI, or `http=…;https=…;socks=…`. Ztunes needs one endpoint
/// that can carry all requests, so prefer HTTPS' tunnel endpoint, then HTTP, then SOCKS.
fn normalize(raw: &str) -> Option<String> {
    let raw = raw.trim().trim_matches('"');
    if raw.is_empty() {
        return None;
    }
    if raw.contains(';') || (raw.contains('=') && !raw.contains("://")) {
        let mut http = None;
        let mut https = None;
        let mut socks = None;
        let mut first = None;
        for item in raw.split(';').map(str::trim) {
            if let Some((kind, address)) = item.split_once('=') {
                let address = address.trim();
                if address.is_empty() {
                    continue;
                }
                match kind.trim().to_ascii_lowercase().as_str() {
                    "https" => https = Some(format_endpoint(address, "http")),
                    "http" => http = Some(format_endpoint(address, "http")),
                    "socks" | "socks5" => socks = Some(format_endpoint(address, "socks5")),
                    _ => {}
                }
                continue;
            }
            // WinHTTP may return a PAC list such as `PROXY host:80; SOCKS host:1080; DIRECT`,
            // or just several fallback endpoints. Use its first usable recommendation.
            let (scheme, address) =
                item.split_once(' ').map_or(("http", item), |(kind, address)| {
                    let scheme = if kind.eq_ignore_ascii_case("SOCKS")
                        || kind.eq_ignore_ascii_case("SOCKS5")
                    {
                        "socks5"
                    } else {
                        "http"
                    };
                    (scheme, address)
                });
            if !item.eq_ignore_ascii_case("DIRECT") && first.is_none() {
                first = format_endpoint(address.trim(), scheme);
            }
        }
        return https.flatten().or_else(|| http.flatten()).or_else(|| socks.flatten()).or(first);
    }
    format_endpoint(raw, "http")
}

fn format_endpoint(address: &str, default_scheme: &str) -> Option<String> {
    let value = if address.contains("://") {
        address.to_owned()
    } else {
        format!("{default_scheme}://{address}")
    };
    let url = url::Url::parse(&value).ok()?;
    matches!(url.scheme(), "http" | "https" | "socks5")
        .then_some(())
        .filter(|_| url.host_str().is_some() && url.port().is_some())
        .map(|_| value)
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn reads_the_shapes_chrome_and_wininet_store() {
        assert_eq!(normalize("127.0.0.1:7890").as_deref(), Some("http://127.0.0.1:7890"));
        assert_eq!(
            normalize("socks5://127.0.0.1:1080").as_deref(),
            Some("socks5://127.0.0.1:1080")
        );
        assert_eq!(
            normalize("http=127.0.0.1:8080;https=127.0.0.1:8081;socks=127.0.0.1:1080").as_deref(),
            Some("http://127.0.0.1:8081")
        );
        assert_eq!(
            normalize("PROXY 127.0.0.1:7890; DIRECT").as_deref(),
            Some("http://127.0.0.1:7890")
        );
        assert_eq!(
            normalize("SOCKS 127.0.0.1:1080; DIRECT").as_deref(),
            Some("socks5://127.0.0.1:1080")
        );
        assert!(normalize("127.0.0.1").is_none());
    }
}
