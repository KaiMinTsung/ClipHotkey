# Troubleshooting ClipHotkey

## "Setup needed" banner at startup

ClipHotkey could not find `ffmpeg`/`ffprobe` or `streamlink` on your `PATH`.

- Install ffmpeg from [ffmpeg.org](https://ffmpeg.org/download.html) and add its `bin` directory to `PATH`.
- Install streamlink with `pip install streamlink` (or `winget install streamlink`, `brew install streamlink`, etc.).
- Restart ClipHotkey after changing `PATH`. The banner lists the exact missing tool and install hint.

If a custom streamlink executable is configured, `streamlink_path` in `config.json` must point to it.

## A channel never leaves "Connecting" or shows "Offline"

- Confirm the channel is actually live on Twitch.
- Check that streamlink can resolve it from a terminal: `streamlink --stream-url https://twitch.tv/<channel> best`.
- A channel in `reconnecting` is retrying with capped backoff; a real stream drop clears stale segments so a new clip never mixes sessions.
- `error` state with a message means streamlink or ffmpeg exited unexpectedly — the message is shown on the channel row.

## Hotkey does nothing

- Make sure the channel is **active** and currently **buffering**. An offline or unset active channel shows "No active or live channel is being buffered".
- Another application may have grabbed the same combination. Try a different binding; ClipHotkey flags two enabled bindings that normalize to the same keys.
- Global shortcuts can be blocked by elevated (admin) applications. Run ClipHotkey with the same privilege level as the focused app.
- Check Settings → Global hotkeys that the binding is enabled and its clip length is between 10 and 120 seconds.

## Clip length or buffer errors

- Clip length must be 10–120s. The buffer is forced to at least the longest enabled hotkey duration + 15s, so the settings page will not accept a smaller buffer.
- If you reduce a hotkey duration, the buffer minimum drops with it but the current buffer value is left alone.

## No notification or no sound

- Check Settings → Feedback. Both flags are independent.
- Windows may suppress notifications from apps without a Start-menu shortcut; install the app or enable notifications in Windows Settings.
- The confirmation tone plays through the default audio device. A headless machine or muted output device is ignored — clipping itself still succeeds.

## Twitch sign-in fails

- The Client ID must belong to a Twitch application whose **OAuth Redirect URL** is exactly `http://localhost:3000`.
- Port 3000 must be free. Stop any other local server using it, then try again.
- The sign-in window opens in your browser; finish the login there. ClipHotkey waits up to five minutes for the callback.
- `access_denied` means the login was declined. Try again and approve the `clips:edit` scope.
- If the Client ID changes, sign out and sign in again: the cached token is tied to the Client ID that requested it.

## Official clip failed but the local MP4 saved

This is expected to be non-fatal. The warning toast includes the Helix error. Common causes:

- The token expired or was signed out. Sign in again from Settings.
- The channel went offline between the local save and the Helix request.
- The account lacks permission to clip that channel, or Twitch rate-limited the request.

The local MP4 is always returned first and is unaffected.

## Clips folder or file actions fail

- Verify the output folder in Settings → Clips & buffer. ClipHotkey creates it on startup.
- Rename uses a safe file stem: separators, control characters, empty names and `.`/`..` are rejected.
- Play and open-folder only accept paths recorded in `clips.json`. If you move clips manually, remove stale entries or rescan by restarting.

## Development / build issues

- `npm run tauri dev` fails to find WebView2 on Windows: install the WebView2 Runtime.
- `cargo test` crashes with `STATUS_ENTRYPOINT_NOT_FOUND`: do not add Tauri runtime types to `error.rs` or modules used by tests; runtime modules belong behind `#[cfg(not(test))]`.
- `npm run build` type errors after changing a command signature: update `src/types.ts` and the dev mock in `src/devMock.ts` together.
