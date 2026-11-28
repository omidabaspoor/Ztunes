//! Turning a Google sign-in webview into a Ztunes sign-in (context/15 Path A).
//!
//! The platform opens the webview and knows how to read its cookie jar; this module watches that
//! jar until Google has handed it a YouTube session (a `SAPISID` cookie), then signs Ztunes in
//! with it through the same [`AppState::sign_in`] every other path uses.
//!
//! It polls on a timer instead of waiting for "music.youtube.com finished loading": Google can set
//! the cookies a while after that page loads, and YouTube Music navigates client-side, so no
//! further load event comes. Page loads only wake the poll early. A Mac that relied on the load
//! event alone sat on a logged-in YouTube Music page with Ztunes still signed out.

use std::future::Future;
use std::time::Duration;

use tokio::sync::mpsc::UnboundedReceiver;

use crate::host::HostExt;
use crate::state::{AppState, SignInOutcome};

/// How often the jar is read while the sign-in webview is open.
pub const POLL: Duration = Duration::from_secs(1);
/// How long a sign-in may take before it is given up. Long enough for a password, a 2-step code
/// and a slow phone prompt.
pub const TIMEOUT: Duration = Duration::from_secs(5 * 60);
/// A SAPISID can appear before YouTube has finished turning Google's session into a Music account.
/// Keep validating through that hand-off, but never hammer the account endpoint indefinitely.
const MAX_VALIDATION_ATTEMPTS: usize = 24;
/// Even a very fast series of cookie rotations gets this long to converge before the retry ceiling
/// may end it. The overall [`TIMEOUT`] remains the hard ceiling while no YouTube session appears.
const MIN_CONVERGENCE: Duration = Duration::from_secs(90);
/// Do not spend one account request per cookie-poll tick while YouTube is still settling.
const VALIDATION_GAP: Duration = Duration::from_secs(4);

/// `AppState::sign_in` uses this exact error only for an otherwise well-formed cookie jar whose
/// account header is not authenticated yet. In a browser hand-off that answer is provisional; a
/// pasted/static cookie still receives the same accurate error from the ordinary sign-in command.
pub const SESSION_NOT_AUTHENTICATED: &str = "That session didn't authenticate — sign in again.";

/// How a sign-in attempt ended. Everything except [`End::Cancelled`] means the platform should
/// now close the sign-in webview.
#[derive(Debug, PartialEq, Eq)]
pub enum End {
    /// Signed in; `login-done` was emitted (and `auth-changed`, by `sign_in`).
    SignedIn,
    /// The account has several channels; `account-selection-required` opens the picker.
    PickChannel,
    /// `login-error` was emitted with the reason.
    Failed,
    /// The user closed the sign-in webview; `login-cancelled` was emitted.
    Cancelled,
}

/// Watch the sign-in webview's jar and sign in once it holds a YouTube session.
///
/// `read_jar` returns the webview's youtube.com `Cookie` header (empty while there is none yet), or
/// `None` once the webview is gone. `nudge` is pinged on page loads so a check runs at once rather
/// than at the next tick.
pub async fn capture<F, Fut, R, RFut>(
    state: &AppState,
    mut read_jar: F,
    mut recover_handoff: R,
    nudge: &mut UnboundedReceiver<()>,
    poll: Duration,
    timeout: Duration,
) -> End
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Option<String>>,
    R: FnMut() -> RFut,
    RFut: Future<Output = ()>,
{
    let started = tokio::time::Instant::now();
    let deadline = started + timeout;
    // Short test polls keep convergence tests fast; the real one-second poll retains the 4s gap.
    let validation_gap = VALIDATION_GAP.min(poll.saturating_mul(3));
    let mut attempts = 0usize;
    let mut last_validation = None;
    let mut last_jar = String::new();
    let _ =
        state.host.emit("login-progress", serde_json::json!({ "stage": "google", "attempt": 0 }));

    loop {
        let Some(jar) = read_jar().await else {
            let _ = state.host.emit("login-cancelled", ());
            return End::Cancelled;
        };
        let now = tokio::time::Instant::now();
        if now >= deadline {
            let message = if attempts > 0 {
                "Google signed in, but YouTube Music did not finish activating the session. Try again."
            } else {
                "Sign-in timed out. Try again."
            };
            let _ = state.host.emit("login-error", message);
            return End::Failed;
        }

        let has_session = innertube::cookie_sapisid(&jar).is_some();
        let jar_changed = jar != last_jar;
        let gap_elapsed = last_validation.is_none_or(|at| now.duration_since(at) >= validation_gap);
        if has_session && (jar_changed || gap_elapsed) {
            attempts += 1;
            last_validation = Some(now);
            last_jar = jar.clone();
            let _ = state.host.emit(
                "login-progress",
                serde_json::json!({ "stage": "verifying", "attempt": attempts }),
            );
            tracing::info!(attempts, "sign-in webview has a YouTube session; validating");
            match state.sign_in(jar, None).await {
                Ok(SignInOutcome::Complete) => {
                    let _ = state.host.emit("login-done", ());
                    return End::SignedIn;
                }
                // The cookie is saved; the account stays unfinished until the picker in the main
                // window selects a channel.
                Ok(SignInOutcome::SelectionRequired) => return End::PickChannel,
                Err(e) if e == SESSION_NOT_AUTHENTICATED => {
                    tracing::info!(
                        attempts,
                        "YouTube session is still settling; continuing capture"
                    );
                    let _ = state.host.emit(
                        "login-progress",
                        serde_json::json!({ "stage": "settling", "attempt": attempts }),
                    );
                    // Ask the platform window to repeat YouTube's own Google → YouTube hand-off.
                    // It is throttled there; cookie polling and rotations continue either way.
                    recover_handoff().await;
                    if attempts >= MAX_VALIDATION_ATTEMPTS
                        && now.duration_since(started) >= MIN_CONVERGENCE
                    {
                        let _ = state.host.emit(
                            "login-error",
                            "Google signed in, but YouTube Music did not activate the session. Try again.",
                        );
                        return End::Failed;
                    }
                }
                Err(e) => {
                    tracing::warn!(error = %e, attempts, "sign-in validation failed");
                    let _ = state.host.emit("login-error", e);
                    return End::Failed;
                }
            }
        } else if !has_session {
            last_jar = jar;
        }

        tokio::select! {
            _ = tokio::time::sleep(poll) => {}
            Some(()) = nudge.recv() => {}
        }
    }
}

#[cfg(test)]
#[path = "login_tests.rs"]
mod tests;
