# ClipHotkey

A cross-platform desktop app that keeps a rolling buffer of live Twitch streams and saves the last 10–120 seconds to an MP4 with a global hotkey — even when ClipHotkey is minimized or another window has focus.

Local clips need **no Twitch account or API credentials**. Official Twitch clips are optional and require your own Twitch application.

## Features

- Monitor several channels at once; buffering starts only when a channel is live.
- Rebindable global hotkeys (defaults: `F9` = 30s, `F10` = 60s, `Ctrl+Shift+C` = 15s) with conflict warnings.
- Fast, segment-aligned MP4 clips saved as `{channel}_{date}_{time}.mp4`.
- Recent clips gallery with thumbnails, play, reveal folder, rename and delete.
- Dark/light theme, system notifications, short confirmation tone.
- Settings page and system tray (pause buffering, open clips folder, quit).
- Optional official Twitch clips through Helix Create Clip.

## Prerequisites

| Tool | Why | Notes |
| --- | --- | --- |
| [ffmpeg](https://ffmpeg.org/download.html) + ffprobe | Writes the rolling segments and remuxes clips | Must be on your `PATH` |
| [streamlink](https://streamlink.github.io/install.html) | Resolves the live HLS URL | `pip install streamlink`, or use your package manager |
| Node.js 20+ and Rust (stable) | Building from source | Windows also needs WebView2 (present on Windows 11 and most Windows 10 installs) |

ClipHotkey checks for both tools at startup and shows a persistent banner with install steps if either is missing.

## Install the binaries

Install `ffmpeg` and `streamlink` first, then download a release installer for your platform (when available) and run it. On first launch, add a channel in the dashboard and select it as active.

## Build from source

```powershell
cd C:\ClipHotkey
npm install
npm run tauri build
```

The installer and MSIX/DMG/AppImage outputs are written to `src-tauri/target/release/bundle`.

For development:

```powershell
npm install
npm run tauri dev
```

Plain `npm run dev` serves the React UI in a browser with a mock backend, which is useful for reviewing the interface without a running Rust process. It is disabled automatically inside Tauri and stripped from production builds.

## Use

1. Add one or more Twitch channels (a `twitch.tv/name` URL also works).
2. Click a channel to make it **active**. Hotkeys and **Clip now** always use the active channel; an offline or unset active channel produces a clear error rather than clipping a different stream.
3. Use a global hotkey to save the last N seconds. The buffer is expanded automatically to at least the longest enabled hotkey duration + 15 seconds.
4. Manage saved clips in **Recent clips**. Renaming and deleting apply only to clips recorded in the app's library.

### Settings

- **Appearance** — dark or light theme.
- **Clips & buffer** — output folder, stream quality (`source`, `720p`, `480p`) and buffer size (10–600s, minimum enforced by your hotkeys).
- **Feedback** — desktop notification and confirmation sound.
- **System** — start with the OS, minimize to the tray instead of quitting.
- **Global hotkeys** — rebind, enable/disable, set clip length, and see conflicts immediately.
- **Official Twitch clips** — see below.

Closing the window while **Minimize to tray** is enabled keeps buffering active. Use the tray menu to pause buffering, open the clips folder, open settings, or quit.

## Optional: official Twitch clips

Local MP4s work without any Twitch credentials. To also create an official clip on each save:

1. Create an application at [dev.twitch.tv/console/apps](https://dev.twitch.tv/console/apps).
2. Add `http://localhost:3000` as the application's **OAuth Redirect URL**.
3. In ClipHotkey → Settings → Official Twitch clips, paste the application's **Client ID** and click **Sign in with Twitch**.
4. Complete the browser login. ClipHotkey listens on port 3000, caches the token (with `clips:edit`) in its app-data folder, and enables the **Create an official clip with every save** toggle.

Helix calls run in the background and are best-effort: the local MP4 is written first, and a Twitch failure shows a warning toast without losing the local clip. Sign out from the same settings section to clear the cached token.

## Files and configuration

Settings and clip metadata live in the OS app-data directory:

- Windows: `%APPDATA%\com.cliphotkey.app\`
- macOS: `~/Library/Application Support/com.cliphotkey.app/`
- Linux: `~/.config/com.cliphotkey.app/`

`config.json` holds channels, active channel, hotkeys, output folder, quality, buffer length, theme, notification/sound flags, startup/tray preferences and the optional Twitch Client ID. `clips.json` indexes the clip gallery; thumbnails and `twitch_token.json` are stored alongside it. Paths can be edited by hand while the app is closed.

## Troubleshooting

See [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) for missing tools, offline channels, hotkey conflicts, OAuth redirect errors and more.

## Development notes

- Backend: Tauri 2 / Rust. Frontend: React 19 / TypeScript / Vite.
- The buffer is a per-channel directory of 2-second MP4 segments pruned to the configured window; a clip is a concat plus `ffmpeg -t N -c copy` remux. Expect up to one segment (about 2s) of overshoot.
- Pure logic is unit-tested with `cargo test`; runtime Tauri modules are behind `#[cfg(not(test))]` to avoid WebView2 loader issues in test binaries.

## License

Personal / evaluation use. No Twitch credentials are bundled with this application.
