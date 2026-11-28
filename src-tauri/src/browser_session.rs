//! Consent-based browser account assistance for Windows.
//!
//! Ztunes deliberately does **not** copy or decrypt Chrome's Cookies database. Modern Chrome binds
//! sensitive cookies to Chrome on Windows, and treating a music player's sign-in as a reason to
//! bypass that boundary would be indistinguishable from credential theft. Instead, after the user
//! explicitly asks to use Chrome, this module reads Chrome's non-secret profile index only. The UI
//! lets the user choose an account name, then passes that email as a hint to Google's visible
//! sign-in window. Google still owns the confirmation and Ztunes never receives a password.

use serde::Serialize;
#[cfg(any(target_os = "windows", test))]
use std::path::Path;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeProfile {
    /// Chrome's local profile key (for example `Default` or `Profile 2`), never a filesystem path.
    pub id: String,
    /// Human-readable profile name from Chrome's profile index.
    pub label: String,
    /// Google account name when Chrome chose to keep it in its non-secret profile metadata.
    pub email: Option<String>,
    /// Chrome's most recently used profile. It is offered first, never selected invisibly.
    pub last_used: bool,
}

/// Discover Chrome's profile labels after an explicit UI action. Missing Chrome, a locked file or
/// malformed metadata all mean "no profiles"; the ordinary Google sign-in remains available.
pub fn chrome_profiles() -> Vec<ChromeProfile> {
    #[cfg(target_os = "windows")]
    {
        let Some(local) = std::env::var_os("LOCALAPPDATA") else { return Vec::new() };
        let root = Path::new(&local).join("Google").join("Chrome").join("User Data");
        read_profile_index(&root.join("Local State"), Some(&root))
    }
    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

#[cfg(any(target_os = "windows", test))]
fn read_profile_index(local_state: &Path, profile_root: Option<&Path>) -> Vec<ChromeProfile> {
    let Ok(bytes) = std::fs::read(local_state) else { return Vec::new() };
    let Ok(doc) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return Vec::new();
    };
    let profile = &doc["profile"];
    let last_used = profile["last_used"].as_str().unwrap_or_default();
    let Some(cache) = profile["info_cache"].as_object() else { return Vec::new() };

    let mut found = cache
        .iter()
        .filter_map(|(id, item)| {
            // Profile ids come from Chrome, but keep the command boundary narrow and never return
            // arbitrary path-like data to the page.
            if id.is_empty() || id.len() > 80 || id.contains('/') || id.contains('\\') {
                return None;
            }
            if profile_root.is_some_and(|root| !root.join(id).is_dir()) {
                return None;
            }
            let text = |key: &str| {
                item[key].as_str().map(str::trim).filter(|s| !s.is_empty() && s.len() <= 254)
            };
            let email = text("user_name")
                .filter(|s| s.contains('@') && !s.chars().any(char::is_control))
                .map(str::to_owned);
            let label = text("name")
                .or_else(|| text("gaia_name"))
                .unwrap_or(id)
                .chars()
                .filter(|c| !c.is_control())
                .take(80)
                .collect::<String>();
            Some(ChromeProfile { id: id.clone(), label, email, last_used: id == last_used })
        })
        .collect::<Vec<_>>();

    found.sort_by(|a, b| b.last_used.cmp(&a.last_used).then_with(|| a.label.cmp(&b.label)));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn reads_only_profile_index_and_orders_last_used_first() {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ztunes-chrome-profile-test-{nonce}"));
        std::fs::create_dir_all(root.join("Default")).unwrap();
        std::fs::create_dir_all(root.join("Profile 2")).unwrap();
        let state = root.join("Local State");
        std::fs::write(
            &state,
            r#"{"profile":{"last_used":"Profile 2","info_cache":{"Default":{"name":"Personal","user_name":"one@example.com"},"Profile 2":{"name":"Music","user_name":"two@example.com"},"../escape":{"name":"No"}}}}"#,
        )
        .unwrap();

        let got = read_profile_index(&state, Some(&root));
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].id, "Profile 2");
        assert!(got[0].last_used);
        assert_eq!(got[0].email.as_deref(), Some("two@example.com"));
        assert_eq!(got[1].label, "Personal");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn missing_or_malformed_index_is_an_empty_fallback() {
        let missing = std::env::temp_dir().join("ztunes-no-such-local-state");
        assert!(read_profile_index(&missing, None).is_empty());
    }
}
