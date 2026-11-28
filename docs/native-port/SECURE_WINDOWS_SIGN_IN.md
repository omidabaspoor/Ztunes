# Secure native Windows sign-in host

## Status

Design for the remaining new-account integration in `src-native-faithful`. It is not an implemented or accepted sign-in path yet. Existing saved-account and YouTube-identity switching already run through recovered core APIs; this document covers only acquiring a fresh Google/YouTube session.

## Non-negotiable boundary

The main Ztunes UI stays native Slint. Google sign-in is a separate, temporary, platform-owned Win32 window hosting WebView2 because `crates/core/src/login.rs` requires a real cookie-capable browser jar. It is an authentication surface, not an application-rendering surface.

- Never add a password field, cookie text box, JavaScript cookie bridge, or Slint property containing session material.
- Never expose `SAPISID`, `SID`, `__Secure-*`, delegated channel IDs, visitor data, or a complete cookie header to Slint, logs, telemetry, clipboard, command-line arguments, or error strings.
- Read cookies through WebView2's `ICoreWebView2CookieManager`, including HttpOnly cookies, on the owning STA/UI thread.
- Construct the YouTube `Cookie` header in Rust and pass it directly to `encore_core::login::capture` / `AppState::sign_in`.
- Keep display metadata and opaque selectors as the only account values crossing into Slint.
- Do not weaken the recovered account transaction, rollback, saved-account validation, or required-channel-selection behavior.

## Recovered behavior to preserve

The authoritative behavior is in:

- `crates/core/src/login.rs`
- `crates/core/src/state.rs`
- `src-tauri/src/session.rs`

The Windows host must retain these details rather than inventing a second login protocol:

1. Start with Google's YouTube Music `ServiceLogin` URL. Use `AddSession` after the user explicitly chooses to add another account.
2. Continue through YouTube's own `www.youtube.com/signin?action_handle_signin=true...` hand-off before landing at `music.youtube.com`.
3. Poll the jar every second and nudge the poll after page navigation/load events. A page-load event alone is not sufficient.
4. Keep validating while YouTube is settling. Respect the recovered five-minute timeout, validation gap, convergence floor, retry ceiling, and provisional `SESSION_NOT_AUTHENTICATED` handling.
5. If Google is signed in but YouTube Music has no `SAPISID`, navigate through the YouTube hand-off once. Repeat it only when core capture requests recovery, throttled by the recovered eight-second gap.
6. Let `AppState::sign_in` save the Google account and emit `auth-changed`. If the account has several YouTube identities, close the auth window and let the existing native required-selection surface finish the transaction.
7. A manual window close returns `None` from jar reads so core capture emits `login-cancelled`.

## Win32/WebView2 architecture

### Window ownership

- Create a dedicated overlapped Win32 window titled `Sign in to YouTube Music · Ztunes` at approximately 480 × 680 logical pixels.
- Parent/own it to the realized Slint HWND, center it over the normal main-window frame, omit a separate taskbar button, and keep it above its owner without making it globally topmost.
- Disable minimize, devtools, default context menus, downloads, browser extensions, and new-window escape. External non-Google navigation is cancelled and offered to the registered Windows browser only after explicit user action.
- Resize the WebView2 controller from `WM_SIZE`; close the controller and signal cancellation from `WM_CLOSE`/`WM_DESTROY`.
- Creation and every WebView2 COM call stay on the Slint/Win32 STA thread. Background core tasks communicate through `slint::invoke_from_event_loop` plus Tokio one-shot channels; COM interfaces are not moved to the core runtime.

### Persistent isolated profile

Use `CreateCoreWebView2EnvironmentWithOptions` with a dedicated profile directory below `%LOCALAPPDATA%/Ztunes/WebView2/Account`. The profile is separate from recovered SQLite account storage and from any future embedded browser feature.

Persistence is intentional: WebView2 retains Google's long-lived session so stale short-lived YouTube cookies can later be re-minted without asking for a password. For explicit **Add account**, clear Google and YouTube cookies from this WebView2 profile before opening `AddSession`; do not touch recovered SQLite account rows.

Use WebView2's default Edge user agent on Windows. Overriding it while client hints still identify Edge/Windows creates an inconsistent fingerprint and can trigger Google's insecure-browser rejection.

### Cookie extraction

For each read request:

1. Confirm the current top-level host is `google.com`, `youtube.com`, or a true subdomain. Reject suffix tricks such as `google.com.evil.example`.
2. Ask `ICoreWebView2CookieManager::GetCookies` for `https://www.youtube.com/` and `https://music.youtube.com/` on the STA thread.
3. Keep only cookies whose declared domain is `youtube.com` or a true subdomain.
4. Resolve duplicate names by preferring the most-specific domain, sort names deterministically, and build `name=value` pairs joined by `; `.
5. Return the header only through the Tokio one-shot response to the capture task. Drop it immediately after `AppState::sign_in`; never put it in a `BackendMessage`.

Cookie values must not be included in tracing spans. Diagnostics may contain only counts, stage names, host names from the strict allowlist, and sanitized HRESULT/error categories.

### Capture task

`Backend::begin_login` obtains the existing `Arc<AppState>` and asks the platform host to open on the UI thread. After WebView2 creation, spawn `encore_core::login::capture` on `encore_core::rt` with:

- `read_jar`: posts a cookie-manager request to the UI thread and resolves to `Some(header)`; resolves to `None` once the auth window/session generation no longer exists;
- `recover_handoff`: posts a throttled navigation to the recovered YouTube hand-off URL;
- `nudge`: a Tokio unbounded receiver signaled by navigation-starting and navigation-completed handlers;
- recovered `POLL` and `TIMEOUT` constants unchanged.

On `SignedIn`, `PickChannel`, or `Failed`, post closure of the auth window and focus restoration to the Slint event loop. Existing host events then refresh account/Home/Library/Settings models. On `Cancelled`, only restore focus; the window is already closing.

Use a monotonically increasing session generation. Every posted read/navigation/close operation must verify that generation so a late callback from a previous WebView2 controller cannot affect a newer sign-in.

## UI contract

Add only native actions and status:

- `Sign in with Google` while signed out and no saved account is active;
- `Add another Google account` while signed in or when saved accounts exist;
- `Cancel sign-in` while the platform host is open or channel selection is pending.

The button callback carries no credential data. The main page may show recovered `login-progress`, `login-error`, `login-cancelled`, `login-done`, and `account-selection-required` stages as plain status text. It must never show or accept a cookie.

Only one auth window/capture task may exist. A second request restores/focuses the existing window.

## Routing and proxy behavior

The sign-in browser must follow Windows system routing and therefore work with external TUN/VPN products. Automatic proxy mode uses the same effective Windows/PAC policy already discovered for the native app. Direct mode must launch the isolated WebView2 environment with an explicit no-proxy browser argument; a manual proxy editor remains out of scope until that setting is natively implemented.

Never embed VPN behavior or route Google credentials through an application-owned relay.

## Failure handling

User-visible failures are stage-specific and sanitized:

- WebView2 Runtime unavailable: explain that Microsoft Edge WebView2 Runtime is required and offer the official external installer page.
- Profile/environment/controller creation failed: close partial native resources and allow retry.
- Cookie read failed: keep polling for transient failures; fail after a bounded repeated-error threshold or the recovered timeout.
- Google signed in but YouTube did not activate: preserve the recovered convergence/retry wording.
- Main application/core shuts down: invalidate the generation, close the child window, and make pending reads return `None`.

A failure never mutates the prior active account unless recovered `AppState::sign_in` reaches its transactional commit. The core already restores prior transport/settings on validation failure; the host must not bypass it.

## Validation gates

### Host-independent tests

- strict Google/YouTube hostname matching;
- YouTube-domain filtering and most-specific duplicate resolution;
- deterministic header ordering without logging values;
- ServiceLogin/AddSession URLs continue through the exact YouTube hand-off to `https://music.youtube.com/`;
- generation rejects stale read, navigation, and close callbacks;
- one active auth session only;
- cancel maps to `read_jar -> None`.

### Focused Windows checks

- compile Win32/WebView2 APIs for `x86_64-pc-windows-msvc`;
- create/resize/close the owned auth window with no taskbar entry;
- include HttpOnly YouTube cookies in the native cookie-manager export;
- clear only the isolated profile's Google/YouTube cookies for Add account;
- block non-allowlisted in-window navigation and popup escape;
- preserve default Edge UA/client-hint consistency.

### Real-Windows acceptance

Test clean sign-in, two-step verification, phone prompt, existing-session sign-in, Add account, multi-channel required selection, cancellation at each stage, timeout, failed YouTube hand-off recovery, saved-account reactivation/removal, stale-session re-minting, system proxy/PAC, external TUN/VPN routing, 100/125/150/200% DPI, multi-monitor ownership/focus, Runtime missing, app shutdown during login, and relaunch persistence.

No sign-in implementation is complete until real credentials have been exercised on a disposable test account and logs have been inspected to prove that no cookie value or delegated identity escaped the recovered Rust boundary.
