# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Primary users are multi-channel curators: they monitor several Twitch channels at once and need to see which channels are live and buffering, then save specific moments from the correct channel. A confirmed secondary situation is watching a stream while another window (for example a game) has focus; global hotkeys must still work while the app is minimized or unfocused.

## Product Purpose

ClipHotkey continuously buffers monitored Twitch livestreams and saves the last N seconds to local MP4 files when a global hotkey is pressed. Success means the right channel's recent seconds are captured reliably, without interrupting the user's current activity, and every saved clip is easy to find, play, rename, delete, and optionally publish as an official Twitch clip.

## Positioning

Local clipping works without Twitch API credentials: liveness and the HLS URL come from streamlink, and an on-disk rolling segment buffer keeps CPU/RAM low. Official Twitch clips are opt-in via the user's own Client ID and OAuth token with `clips:edit`.

## Operating Context

The product is a Tauri desktop application with a React webview UI. It runs in the background with a system tray, buffers while channels are live, and can save clips from global hotkeys when the main window is not focused. Users choose an output folder and quality; the app stores settings in JSON. Cross-platform support is intended, Windows first, with Linux/macOS where feasible.

## Capabilities and Constraints

- Monitor one or several Twitch channels; buffer each channel only while live.
- Multiple fully rebindable global hotkeys, each with its own 10–120 second clip length; default bindings F9/F10/Ctrl+Shift+C for 30/60/15 seconds.
- Hotkeys clip the UI-selected active channel; an offline or unset active channel produces a clear error instead of clipping another channel.
- Rolling two-second on-disk segments; buffer length defaults to 120 seconds and is forced to at least the longest enabled hotkey plus 15 seconds.
- Local MP4s are named `{channel}_{date}_{time}.mp4`; an optional Helix Create Clip flow requires user-supplied credentials.
- Notification and short sound on save; dark and light themes.
- Channel list shows live/offline/buffering/reconnecting/error state, buffered seconds, per-channel error text, and active-channel selection.
- Recent clips gallery shows thumbnails with play, open folder, rename, and delete actions.
- Settings cover hotkeys, clip length, output folder, quality (source/720p/480p), buffer size, notifications, sound, start with system, and minimize to tray.
- System tray offers pause buffering, open clips folder, and quit.
- Dependencies are ffmpeg and streamlink; missing dependencies and offline/network errors must produce clear, graceful messages.
- Open decisions: official Twitch clip creation and desktop autostart remain opt-in settings; Linux/macOS parity is best-effort rather than a release guarantee.

## Brand Commitments

Name: ClipHotkey. Voice: concise, practical, and reassuring; errors should say what happened and what to do next. No third-party brand marks or Twitch assets are supplied as product identity.

## Evidence on Hand

Confirmed by the product brief and planning decisions in `docs/superpowers/specs/2026-11-20-cliphotkey.md` and `docs/superpowers/plans/2026-11-20-cliphotkey.md`. No real channel data, thumbnails, testimonials, or analytics are available; the UI must use honest empty states rather than fabricated content.

## Product Principles

- Correct channel first: never clip a channel the user did not select.
- Glanceable status: live state, buffer coverage, and errors must be visible at a glance across multiple channels.
- Fast interruption-free capture: global hotkeys and on-disk segments make saving feel immediate without re-encoding the buffer.
- Local-first: core clipping works without accounts, API keys, or network services beyond the stream itself.
- Clear recovery: offline, reconnecting, missing tools, and failed saves explain the state and next action.

## Accessibility & Inclusion

No product-specific accessibility standard was specified. The UI should still use readable contrast in both themes, visible focus states, and text labels that do not rely on color alone to distinguish live/offline/error states.
