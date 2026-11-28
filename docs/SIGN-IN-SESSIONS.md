# Sign-in sessions: security and storage

Ztunes uses a visible Google/YouTube Music sign-in and keeps authentication material in the Rust
host. The renderer receives display fields and opaque selectors only; it cannot read cookies.

## App-owned storage

The active Tauri identifier is `app.ztunes.desktop`. On Windows, Tauri resolves the app data under
`%APPDATA%\app.ztunes.desktop\`; the core database is `encore.sqlite`. First-run migration can move
compatible data from the inherited Spotless/Encore identifiers, but the old directory is never the
active Ztunes location after a successful migration.

### `accounts` table

One row is retained for each Google account the user explicitly adds.

| Column | Contents |
|---|---|
| `id` | Opaque account key derived from the long-lived session identity. |
| `session_cookie` | YouTube-domain `Cookie` header captured by the visible sign-in flow. This is a credential and never crosses the Tauri command boundary. |
| `data_sync_id` | Server-issued delegated identity for the selected YouTube channel. |
| `selected_identity_json` | Canonical channel identity: name, handle, email, thumbnail, channel ID and delegated ID. |
| `account_json` | Display-only account snapshot consumed by the UI. |
| `visitor_data` | Login-bound visitor data for this account. |
| `added_at` | Unix seconds used for stable account ordering. |

The currently active account is projected into private settings (`active_account`,
`session_cookie`, `selected_identity_json`, `data_sync_id`, `account_json`, `visitor_data` and
`account_selection_pending`) so startup and channel switching remain atomic. These keys are absent
from the `get_settings` UI whitelist.

## Ztunes sign-in webview

`src-tauri/src/session.rs` creates a persistent WebView2 profile on Windows. The first sign-in is
visible and cancellable. Once Google has handed YouTube a usable session, Ztunes copies only the
YouTube-domain cookies into Rust, validates them with `account_menu`, saves the account, and closes
the window. The webview's persistent Google session makes later reauthentication usually a
one-click confirmation rather than another password entry.

The WebView2 profile is app-owned and stored under Ztunes's local WebView2 data. It is not Chrome's
profile. **Add account** clears only Google/YouTube cookies from this app-owned webview before
opening Google's `AddSession` page; saved Ztunes account rows are untouched.

## Chrome-assisted account choice (Windows)

The Home sign-in card offers **Use Chrome account**. This is an account hint, not a cookie import:

1. Nothing is read until the user presses the button.
2. `src-tauri/src/browser_session.rs` reads Chrome's non-secret `Local State` profile index only.
3. The UI shows profile label, account email when present, and which profile Chrome used last.
4. The user chooses a profile.
5. The selected email is URL-encoded as a hint to Google's visible Ztunes sign-in window. Google
   still asks the user to confirm; Ztunes never receives a Chrome cookie or password.

Ztunes deliberately never opens Chrome's `Cookies`, `Login Data`, history, bookmarks, or extension
data. It never calls DPAPI to decrypt browser secrets and never silently chooses a profile.

### Why direct Chrome session copying is not implemented

Chrome has protected Windows cookies with App-Bound Encryption since Chrome 127: the privileged
service verifies the requesting application, so another application cannot legitimately decrypt
Chrome's cookie data. Google describes software attempting to bypass this boundary as behavior
that should be detectable as credential theft:
<https://security.googleblog.com/2024/07/improving-security-of-chrome-cookies-on.html>

Current Chrome sessions can also use Device Bound Session Credentials, which bind refreshed
sessions to hardware-backed keys held by Chrome. Copying a cookie is therefore both unsafe and
increasingly unreliable. Ztunes will not weaken Chrome, inject into it, request elevation, or ship a
cookie-export extension merely to remove one confirmation screen.

The safe low-friction result is: select the familiar Chrome account name, confirm with Google once
in Ztunes, and let the app-owned persistent session handle future refreshes.

## Session lifecycle

- **Sign in** (`login_webview`): visible ServiceLogin → YouTube handoff → YouTube cookie capture →
  validation → account upsert → `auth-changed`.
- **Chrome-assisted sign in** (`chrome_profiles`, then `login_webview` with `account_hint`): explicit
  profile choice and email prefill; otherwise identical to sign in.
- **Session freshness:** authenticated responses rotate short-lived cookies. The transport merges
  `Set-Cookie` updates and persists the refreshed jar. If YouTube rejects it, `refresh_session`
  re-mints from the app-owned login webview only when it still represents the same active account.
- **Add account:** clears the app-owned Google webview session, opens Google's AddSession screen,
  then saves the newly confirmed account.
- **Switch account:** validates the selected saved session before changing the active projections.
- **Sign out:** returns to guest mode while leaving saved accounts available for one-click return.
- **Remove account:** deletes that account's saved session; removing the active one returns to
  guest mode.
- **Channel switch:** chooses a YouTube channel within the active Google account.

## Renderer boundary

Raw cookies, visitor data, delegated IDs and private account settings remain in Rust/SQLite. The UI
sees only account display fields, profile labels returned after consent, and opaque selection keys.
Diagnostics redact cookie names, authorization headers, tokens and signed media URLs before any
text can be copied into an issue.
