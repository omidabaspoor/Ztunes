# Ztunes 1.1.0-alpha.7 — Windows native validation candidate

## Status

This is an **unsigned test candidate**, not a validated public release. It was cross-compiled and structurally inspected on Linux after alpha.6 failed native Windows acceptance. Do not call it fixed or publish it as the working replacement until the native checklist below passes on Windows.

## Candidate identity

- Installer: `Ztunes_1.1.0-alpha.7_x64-setup.exe`
- Installer size: 68,231,984 bytes
- Installer SHA-256: `e2c7744d1aa7cef96448a9ddaf3f8bb34199d3ebc5308b6a158a15fc0c1faf8a`
- Version embedded in the packaged executable: `1.1.0-alpha.7`
- Architecture: x86-64 Windows GUI (PE32+)
- Installer: x64 NSIS, unsigned

The NSIS payload was extracted and checked. It contains the alpha.7 executable, the real 121,789,952-byte `libmpv-2.dll`, Vulkan loader, and Visual C++ runtime DLLs. The application executable imports `libmpv-2.dll` and Windows WebView/runtime libraries as expected.

## Repair scope

- Windows WebView2 cookie reads and cookie clearing no longer synchronously wait on the WebView2 event thread. Login polling, post-auth reads, and add-account clearing run on blocking workers on Windows.
- The login command is asynchronous and awaits sign-in-window setup.
- The in-app sign-in status is non-modal: no backdrop, focus trap, or full-screen pointer capture can block navigation, Settings, or playback controls while authentication is pending.
- The account/profile Chrome artwork is a stable local multicolor SVG rather than a package icon that failed to render.
- The login state-machine cancellation expectation was updated to include its initial progress event, and all five focused login tests pass.

## Completed pre-native checks

- `cargo fmt --all -- --check`: passed.
- Windows MSVC cross-check, including test targets: passed.
- Focused login tests: 5 passed, 0 failed.
- Svelte diagnostics: 0 errors, 0 warnings.
- Frontend regression checks under Node 22: 46/46 passed.
- Production frontend build: passed.
- Windows x64 release cross-link: passed.
- Unsigned NSIS bundling: passed.
- Installer extraction, payload hash checks, PE architecture, version strings, and DLL imports: passed.

These checks do not validate WebView2, audio, SMTC, GPU, upgrade, or crash behavior on a real Windows installation.

## Required native Windows checklist

Test on the same Windows machine that exposed alpha.6 if possible.

1. **Installer and version**
   - Verify the SHA-256 above, then run the alpha.7 installer.
   - A SmartScreen warning is expected because the candidate is unsigned.
   - Confirm the installed app identifies itself as `1.1.0-alpha.7`, not alpha.6.
   - If alpha.6 is installed, install alpha.7 over it and confirm the library/settings survive.

2. **Interaction while login is pending**
   - Start Google/YouTube Music sign-in.
   - Before completing authentication, return to the main Ztunes window.
   - Open Settings, move among normal pages, and use any available player controls.
   - The sign-in status may remain visible, but it must not dim, trap, cover, or block the app.

3. **Login completion**
   - Finish authentication in the Google window.
   - Ztunes must detect the authenticated YouTube Music session, close/finish the sign-in flow, show the signed-in profile, and load account content.
   - It must not leave the app indefinitely signed out while the login window merely displays YouTube Music.

4. **Chrome/account artwork**
   - Check the welcome sign-in action and profile/account menu.
   - The Chrome logo must render as the normal multicolor Chrome mark, without a missing glyph or broken monochrome icon.

5. **Playback**
   - Play at least three different tracks.
   - Pause/resume, seek, skip next/previous, change volume, and let one track continue for at least two minutes.
   - Confirm audible output, advancing elapsed time, artwork/metadata, and no unexplained stop.

6. **Navigation and Settings**
   - Open Home, Search, Library/collection, playlists or albums, and every Settings section used previously.
   - Repeat while music is playing and immediately after login.
   - No page or control may become unresponsive.

7. **Stability**
   - Keep the app open and interactive for at least ten minutes after login, including repeated page changes and several playback operations.
   - Close and reopen it. Confirm the session persists, account content reloads, and playback still starts.
   - Test the tray and a second launch if those are part of the normal workflow.

## If anything fails

Do not publish or upload this as the working replacement. Record the exact step and local time, then collect:

- `%APPDATA%\app.ztunes.desktop\encore.log`
- `%APPDATA%\app.ztunes.desktop\encore.log.1` if present
- Event Viewer → Windows Logs → Application → the Error event at the failure time (export or copy its full details)
- A screenshot or short screen recording showing the frozen or incorrect state

Report whether the app was upgraded over an earlier build or installed cleanly, the Windows version, and whether the failure occurred before login, during login, after login, or during playback.
