# ClipHotkey Spec

Desktop app that buffers monitored Twitch livestreams and saves the last N seconds
to MP4 when a global hotkey is pressed, even when the app is minimized or another
window has focus.

## Requirements

- Monitor one or several Twitch channels; buffer each channel while it is live.
- Global hotkeys, fully rebindable, each with its own clip length. Examples:
  F9 = last 30s, F10 = last 60s, Ctrl+Shift+C = last 15s.
  Hotkeys work while minimized / another app focused. Detect and warn on conflicts.
- Default clip length 30s, configurable 10–120s per hotkey.
- Save clips locally as MP4 to a user-chosen folder, named `{channel}_{date}_{time}.mp4`.
- Optional official Twitch clip via Helix "Create Clip" (OAuth login with `clips:edit`).
- Short sound + desktop notification when a clip is saved.
- Modern dark UI with light-theme option.
- Main window: channel list with live/offline + buffer status; recent clips gallery
  with thumbnails and play / open folder / rename / delete actions.
- Settings: hotkeys, clip length, output folder, quality (source/720p/480p),
  buffer size, notification + sound toggles, start with system, minimize to tray.
- System tray: pause buffering, open clips folder, quit.
- Settings stored in a JSON config file.
- Low CPU/RAM: rolling on-disk segment buffer, never record the whole stream.
- Cross-platform, Windows first; Linux/macOS if feasible.
- Graceful errors: stream offline, ffmpeg missing, network drop — clear messages.
- README: install, setup, build, usage.

## Decisions made during planning

- Active channel: hotkeys clip the channel selected as active in the UI. If it is
  offline or unset, show a clear error instead of clipping the wrong channel.
- Buffer size expressed in seconds (default 120), forced to be at least the
  longest enabled hotkey duration + 15s margin.
- Live detection uses streamlink URL resolution (no Twitch API credentials needed
  for monitoring); the resolved URL is reused by ffmpeg.
- Official Twitch clips are opt-in and require a user-supplied Twitch Client ID
  plus an OAuth implicit-flow login with `clips:edit`. The redirect URI
  `http://localhost:3000` must be registered on the Twitch application; a local
  listener caches the token (with any `expires_in` TTL) in the app-data directory
  so sign-in survives a restart. Helix calls run off the hotkey thread and only
  emit a warning: the local MP4 is always written first and never depends on
  Twitch being reachable.
- Clipping is segment-aligned: concat recent keyframe-aligned segments, then
  `ffmpeg -t N -c copy` for a fast, low-CPU cut. Overshoot is bounded by segment
  duration (2s) and documented.
