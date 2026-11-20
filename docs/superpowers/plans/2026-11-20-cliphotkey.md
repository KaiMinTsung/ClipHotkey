# ClipHotkey Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a cross-platform desktop app that buffers live Twitch streams in a rolling on-disk segment buffer and saves the last N seconds to MP4 from global hotkeys.

**Architecture:** Tauri 2 app with a Rust backend that owns all long-lived work (streamlink URL resolution, ffmpeg segment buffering, global hotkeys, tray, notifications, Twitch OAuth) and a React/TypeScript frontend that only renders state and sends commands. State crosses the boundary as typed Tauri commands (frontend → Rust) and events (Rust → frontend). The buffer is a per-channel directory of 2-second MP4 segments pruned to the configured window; a clip is a fast concat + `-t N -c copy` remux of the newest segments.

**Tech Stack:** Tauri 2 (Rust 1.97), React 18 + TypeScript + Vite 5, `@tauri-apps/api` v2, `tauri-plugin-global-shortcut`, `tauri-plugin-notification`, `tauri-plugin-autostart`, `tauri-plugin-shell`, `tauri-plugin-single-instance`, `serde`/`serde_json`, `chrono`, `rodio`, external `streamlink` + `ffmpeg` binaries.

**Spec:** `docs/superpowers/specs/2026-11-20-cliphotkey.md`

## Global Constraints

- Windows is the primary target; code must not use Windows-only APIs in shared modules so macOS/Linux remain feasible.
- Clip filename format is exactly `{channel}_{date}_{time}.mp4` with date `YYYY-MM-DD` and time `HH-MM-SS`.
- Clip length range is 10–120 seconds; default 30. Buffer seconds default 120, and must always be ≥ longest enabled hotkey seconds + 15.
- Quality values are exactly `source`, `720p`, `480p`.
- Settings live in a single JSON file in the OS app-data directory; no other persistent state except clip thumbnails/metadata and the OAuth token cache.
- Never record a whole stream: only 2s segments inside the rolling window are kept.
- ffmpeg and streamlink are external dependencies; missing binaries must produce a clear, actionable error, never a panic.
- No Twitch API credentials required for monitoring or local clipping; OAuth is only for the optional official-clip toggle.

## Review Focus

- **No active/live channel when a hotkey fires** → typed `NoActiveBuffer` error and a visible toast; add test in Task 3 asserting `clip_last` returns `NoActiveBuffer` when active channel is offline.
- **Requested clip longer than retained buffer** → buffer retention always covers the longest enabled hotkey + 15s; add test in Task 2 asserting `prune_segments` keeps enough segments for the max hotkey duration.
- **ffmpeg or streamlink missing / bad path** → dependency check at startup and before clip; add test in Task 2 asserting `resolve_stream_url` returns `AppError::Dependency` with an install hint when the binary is absent.
- **Stream ends or network drops mid-buffer** → ffmpeg process restart with backoff and fresh URL, stale segments marked unusable; add test in Task 4 asserting the retry policy produces capped backoff and a `reconnecting` status.
- **Conflicting hotkey bindings** → duplicates detected before registration and shown in UI; add test in Task 5 asserting `find_conflicts` reports two identical bindings and ignores disabled ones.

---

### Task 1: Project scaffold, config model, and dependency preflight

**Files:**
- Create: `C:\ClipHotkey\package.json`, `index.html`, `vite.config.ts`, `tsconfig.json`, `src-tauri\Cargo.toml`, `src-tauri\build.rs`, `src-tauri\tauri.conf.json`, `src-tauri\capabilities\default.json`, `src-tauri\icons\*`
- Create: `src-tauri\src\config.rs`, `src-tauri\src\error.rs`
- Create: `src-tauri\src\config.rs` tests inline (`#[cfg(test)]`)
- Create: `src\main.tsx`, `src\App.tsx`, `src\styles.css`, `src\lib\types.ts`, `src\lib\tauri.ts`

**Interfaces:**
- Produces: `AppConfig`, `HotkeyConfig`, `Quality`, `Theme` (serde, `Clone`, `Debug`); `AppError` enum with variants `Dependency`, `NoActiveBuffer`, `StreamOffline`, `InvalidConfig`, `Io`, `Twitch`, `Other`; `AppConfig::load(path) -> Result<AppConfig, AppError>`, `AppConfig::save(&self, path)`, `AppConfig::default()`, `AppConfig::validate(&self) -> Result<(), AppError>`; `check_dependencies(&str) -> DependencyStatus`.
- Produces TS mirrors of the Rust types in `src\lib\types.ts`, and `invoke`/`listen` wrappers in `src\lib\tauri.ts`.

- [ ] **Step 1: Write failing config tests**

`src-tauri/src/config.rs` `#[cfg(test)]` module:
```rust
#[test] fn default_config_has_thirty_second_hotkey_and_120s_buffer() { ... }
#[test] fn config_json_round_trips() { ... }
#[test] fn invalid_clip_length_is_rejected() { /* 9 and 121 error, 10 and 120 ok */ }
#[test] fn buffer_is_expanded_to_cover_longest_hotkey() { /* 60s hotkey, buffer 30 -> 75 */ }
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd C:\ClipHotkey\src-tauri; cargo test config -- --nocapture`
Expected: compile failure (types do not exist).

- [ ] **Step 3: Scaffold Tauri 2 + React app**

Create the files listed above with `cargo init`/`npm create vite` equivalents, wire `tauri.conf.json` to `dist`, add plugins to `Cargo.toml` and `capabilities/default.json`, and add npm deps `react`, `react-dom`, `typescript`, `vite`, `@tauri-apps/api`, `@tauri-apps/cli`. Frontend is a placeholder shell with no styling yet.

- [ ] **Step 4: Implement config and error modules**

Define `AppError` with `thiserror`-style `Display` messages that are user-facing (e.g. `Dependency: "ffmpeg not found. Install it from https://ffmpeg.org and restart ClipHotkey."`). Implement `AppConfig` with serde defaults, `load`/`save` to `app_data_dir()/config.json`, and `validate` enforcing the Global Constraints. Generate default hotkeys: F9/30s, F10/60s, Ctrl+Shift+C/15s.

- [ ] **Step 5: Run tests to verify they pass**

Run: `cd C:\ClipHotkey\src-tauri; cargo test config -- --nocapture`
Expected: all 4 tests PASS.

- [ ] **Step 6: Verify scaffold builds**

Run: `cd C:\ClipHotkey; npm install; npm run build; cd src-tauri; cargo build`
Expected: `dist/` produced, Rust binary builds.

- [ ] **Step 7: Commit**

```bash
cd C:\ClipHotkey && git init && git add -A && git commit -m "feat: scaffold Tauri app with JSON config and dependency preflight"
```

---

### Task 2: Working core — stream buffer, one hotkey, save clip

**Files:**
- Create: `src-tauri\src\stream.rs`, `src-tauri\src\buffer.rs`, `src-tauri\src\clip.rs`, `src-tauri\src\hotkeys.rs`, `src-tauri\src\events.rs`, `src-tauri\src\commands.rs`, `src-tauri\src\lib.rs`, `src-tauri\src\main.rs`
- Test: inline tests in `buffer.rs` and `clip.rs`

**Interfaces:**
- Consumes: `AppConfig`, `AppError` from Task 1.
- Produces: `resolve_stream_url(channel: &str, quality: Quality, streamlink_path: &str) -> Result<String, AppError>`; `Segment { path: PathBuf, start: DateTime<Local> }`; `prune_segments(segments: &mut Vec<Segment>, keep_seconds: u32, now: DateTime<Local>) -> Vec<PathBuf>` (returns removed paths); `select_segments(segments: &[Segment], seconds: u32, now: DateTime<Local>) -> Vec<PathBuf>`; `clip_filename(channel: &str, now: DateTime<Local>) -> String`; `BufferManager::start_channel`, `stop_channel`, `pause_all`, `clip_last(channel, seconds) -> Result<ClipMeta, AppError>`; `AppEvent` enum emitted via `Emitter`; Tauri commands `get_config`, `update_config`, `trigger_clip`, `test_dependencies`, `get_status`.

- [ ] **Step 1: Write failing pure-function tests**

```rust
#[test] fn select_segments_returns_newest_segments_covering_requested_seconds() { ... }
#[test] fn prune_segments_keeps_longest_hotkey_plus_margin() { ... }
#[test] fn clip_filename_uses_channel_date_time_mp4() {
    assert_eq!(clip_filename("foo", fixed_now), "foo_2026-11-20_21-30-05.mp4");
}
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd C:\ClipHotkey\src-tauri; cargo test -- --nocapture`
Expected: FAIL, functions not defined.

- [ ] **Step 3: Implement `stream.rs`**

`streamlink --stream-url https://twitch.tv/<channel> <quality mapping>` captured from stdout; map exit code 4 / "no streams found" to `AppError::StreamOffline`, missing binary to `AppError::Dependency` with install hint. Quality mapping: `source -> best`, `720p -> 720p`, `480p -> 480p`.

- [ ] **Step 4: Implement `buffer.rs`**

Spawn `ffmpeg -i <url> -c copy -f segment -segment_time 2 -segment_format mp4 -reset_timestamps 1 -strftime 1 <dir>/%Y-%m-%d_%H-%m-%S.mp4`, prune on each new segment and every 30s via `tokio::time::interval`, keep `max(buffer_seconds, longest_hotkey + 15)`, and emit `AppEvent::BufferStatus` on state changes. Do not re-encode while buffering.

- [ ] **Step 5: Implement `clip.rs`**

Write concat list of selected segments, run `ffmpeg -f concat -safe 0 -i list.txt -t <seconds> -c copy -movflags +faststart <output>`; generate a JPEG thumbnail from the first frame with a second ffmpeg call; append `ClipMeta` to `clips.json` in app-data; return `ClipMeta { path, thumbnail, channel, seconds, created_at }`.

- [ ] **Step 6: Implement hotkeys, events, commands, app wiring**

Register F9 (default) via `tauri-plugin-global-shortcut` in `setup` and forward to `trigger_clip(active_channel, seconds)`. Emit `AppEvent::Error` to frontend on any failure so a toast can render.

- [ ] **Step 7: Run tests and verify core manually**

Run: `cd C:\ClipHotkey\src-tauri; cargo test -- --nocapture`
Expected: all pure tests PASS.
Manual: `npm run tauri dev`, add a known-live channel, press F9, confirm an MP4 named `{channel}_{date}_{time}.mp4` appears and plays.

- [ ] **Step 8: Commit**

```bash
cd C:\ClipHotkey && git add -A && git commit -m "feat: rolling segment buffer with one global hotkey and local MP4 clipping"
```

---

### Task 3: Main UI — channel list, live/buffer status, active channel

**Files:**
- Create: `src\components\ChannelList.tsx`, `src\components\Toast.tsx`, `src\hooks\useAppState.ts`, `src\hooks\useEvents.ts`, `src\components\Icons.tsx`
- Modify: `src\App.tsx`, `src\styles.css`

**Interfaces:**
- Consumes: commands/events from Task 2.
- Produces: `useAppState()` hook returning `{ config, statuses, clips, toasts, ...actions }`; `ChannelList` with add/remove/select actions; typed `listen` for `AppEvent`.

- [ ] **Step 1: Implement event hooks and app state store**

Subscribe to `channel-status`, `buffer-status`, `clip-saved`, `error` events; maintain `statuses: Record<string, ChannelStatus>` and a toast queue with auto-dismiss.

- [ ] **Step 2: Build channel list UI**

Input + add button, one row per channel showing live/offline badge, buffered-seconds indicator, progress bar, active-channel radio, remove button, and per-channel error text.

- [ ] **Step 3: Build dark/light themed shell and toasts**

CSS variables under `[data-theme="dark"|"light"]`; main window header with app name and theme toggle; error/success toasts fixed bottom-right.

- [ ] **Step 4: Verify in dev mode**

Run: `npm run tauri dev`
Expected: adding a live channel shows `buffering` and increasing seconds; pressing F9 shows a success toast; no console errors.

- [ ] **Step 5: Commit**

```bash
cd C:\ClipHotkey && git add -A && git commit -m "feat: channel dashboard with live status, buffer indicator and toasts"
```

---

### Task 4: Reconnect, offline handling, pause buffering, and review-focus errors

**Files:**
- Modify: `src-tauri\src\buffer.rs`, `src-tauri\src\stream.rs`, `src-tauri\src\events.rs`, `src-tauri\src\commands.rs`

**Interfaces:**
- Consumes: `BufferManager` from Task 2.
- Produces: `RetryPolicy::next_delay(attempt: u32) -> Duration` capped at 30s; `ChannelStatus` variants `offline | connecting | buffering | reconnecting | error`; `NoActiveBuffer` error path exercised.

- [ ] **Step 1: Write failing retry/status tests**

```rust
#[test] fn retry_backoff_is_capped_at_30_seconds() { ... }
#[test] fn ffmpeg_exit_while_live_sets_reconnecting_status() { ... }
#[test] fn clip_last_with_offline_active_channel_returns_no_active_buffer() { ... }
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd C:\ClipHotkey\src-tauri; cargo test -- --nocapture`
Expected: FAIL.

- [ ] **Step 3: Implement restart loop and pause**

On ffmpeg exit, mark segments from the dead session unusable, re-resolve URL, restart with backoff; tray/command `pause_all(true|false)` stops/starts ffmpeg without deleting segments.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cd C:\ClipHotkey\src-tauri; cargo test -- --nocapture`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
cd C:\ClipHotkey && git add -A && git commit -m "fix: reconnect on stream drop and handle offline clips gracefully"
```

---

### Task 5: Multiple rebindable hotkeys with conflict detection

**Files:**
- Create: `src\components\HotkeyEditor.tsx`, `src\components\KeyCaptureInput.tsx`
- Modify: `src-tauri\src\hotkeys.rs`, `src-tauri\src\commands.rs`, `src\App.tsx`

**Interfaces:**
- Consumes: `HotkeyConfig`, `find_conflicts`.
- Produces: `find_conflicts(hotkeys: &[HotkeyConfig]) -> Vec<(String, String)>`; commands `list_hotkeys`, `set_hotkey_binding`, `set_hotkey_seconds`, `add_hotkey`, `remove_hotkey`.

- [ ] **Step 1: Write failing conflict tests**

```rust
#[test] fn identical_bindings_are_reported() { ... }
#[test] fn disabled_hotkeys_do_not_conflict() { ... }
#[test] fn different_modifiers_do_not_conflict() { ... }
```

- [ ] **Step 2: Run tests to verify they fail** — `cargo test -- --nocapture`.

- [ ] **Step 3: Implement conflict detection and re-registration**

`find_conflicts` compares normalized binding strings of enabled hotkeys only. `set_hotkey_binding` unregisters all, re-registers enabled ones, and surfaces registration failures as `AppEvent::Error`.

- [ ] **Step 4: Build `KeyCaptureInput` and `HotkeyEditor`**

Capture keydown, normalize to Tauri shortcut syntax (`Ctrl+Shift+C`, `F9`), ignore pure modifiers, show "Press a key…" state, and render an inline conflict warning next to both offending rows.

- [ ] **Step 5: Run tests and verify rebinding**

Run: `cargo test -- --nocapture`; manual: rebind F9 to F11 in UI, press F11 while another window is focused, confirm clip saved.

- [ ] **Step 6: Commit**

```bash
cd C:\ClipHotkey && git add -A && git commit -m "feat: rebindable global hotkeys with conflict detection"
```

---

### Task 6: Recent clips gallery with thumbnails and file actions

**Files:**
- Create: `src\components\RecentClips.tsx`
- Modify: `src-tauri\src\clip.rs`, `src-tauri\src\commands.rs`, `src\App.tsx`, `src\styles.css`

**Interfaces:**
- Consumes: `ClipMeta`, `list_clips`, `clip-saved` event.
- Produces: commands `rename_clip(path, new_stem)`, `delete_clip(path)`, `open_clips_folder()`, `play_clip(path)`; `ClipMeta { path, thumbnail, channel, seconds, created_at, name }`.

- [ ] **Step 1: Implement metadata commands and tests**

```rust
#[test] fn rename_keeps_extension_and_updates_clips_json() { ... }
#[test] fn delete_removes_clip_thumbnail_and_metadata() { ... }
```

- [ ] **Step 2: Run tests to verify they fail** — `cargo test -- --nocapture`.

- [ ] **Step 3: Implement rename/delete/play/open-folder**

Use `tauri-plugin-shell` to open the MP4 in the default player and the output folder in Explorer/Finder; sanitize names and refuse path traversal.

- [ ] **Step 4: Build gallery UI**

Responsive grid of cards with thumbnail, channel, duration, timestamp; hover buttons for play, open folder, rename (inline input), delete (confirm). Empty state with instructions.

- [ ] **Step 5: Verify manually** — save two clips, rename one, play one, delete one, check folder and `clips.json` stay in sync.

- [ ] **Step 6: Commit**

```bash
cd C:\ClipHotkey && git add -A && git commit -m "feat: recent clips gallery with thumbnails and file actions"
```

---

### Task 7: Settings page, tray, notifications, sound, autostart

**Files:**
- Create: `src\components\SettingsPage.tsx`, `src-tauri\src\tray.rs`, `src-tauri\src\notifications.rs`
- Modify: `src-tauri\src\lib.rs`, `src-tauri\src\config.rs`, `src\App.tsx`, `src\styles.css`, `assets\clip-sound.wav`

**Interfaces:**
- Consumes: `AppConfig`, `AppEvent::ClipSaved`.
- Produces: tray menu with `Pause/Resume buffering`, `Open clips folder`, `Settings`, `Quit`; `notify_clip_saved`, `play_clip_sound`; autostart toggle via `tauri-plugin-autostart`.

- [ ] **Step 1: Verify config-driven defaults test**

```rust
#[test] fn updating_config_persists_settings_and_keeps_buffer_valid() { ... }
```

- [ ] **Step 2: Run test to verify it fails** — `cargo test -- --nocapture`.

- [ ] **Step 3: Implement tray, notifications, sound, autostart**

Tray icon with quick actions; minimize-to-tray intercepts close; notification + `rodio` WAV playback on `clip-saved`; autostart enabled/disabled from config.

- [ ] **Step 4: Build settings page**

Sections: hotkeys (embed `HotkeyEditor`), clip length, output folder picker, quality select, buffer seconds with computed minimum, notification/sound toggles, start with system, minimize to tray, theme. Save on change with validation errors inline.

- [ ] **Step 5: Run tests and verify** — `cargo test -- --nocapture`; manual: toggle light theme, change folder, verify tray pause stops buffering, notification + sound fire on clip.

- [ ] **Step 6: Commit**

```bash
cd C:\ClipHotkey && git add -A && git commit -m "feat: settings page, tray actions, notifications, sound and autostart"
```

---

### Task 8: Twitch OAuth login and optional official clips

**Files:**
- Create: `src-tauri\src\twitch.rs`, `src\components\TwitchLogin.tsx`
- Modify: `src-tauri\src\config.rs`, `src-tauri\src\clip.rs`, `src-tauri\src\commands.rs`, `src\components\SettingsPage.tsx`, `docs\superpowers\specs\2026-11-20-cliphotkey.md`

**Interfaces:**
- Consumes: `ClipMeta`, `AppConfig`.
- Produces: `build_authorize_url(client_id, port) -> String`, `parse_implicit_token(fragment: &str) -> Result<String, AppError>`, `create_clip(broadcaster_id, token, client_id) -> Result<String, AppError>`, commands `twitch_login`, `twitch_logout`, `twitch_status`.

- [ ] **Step 1: Write failing URL/token tests**

```rust
#[test] fn authorize_url_contains_clips_edit_scope_and_local_redirect() { ... }
#[test] fn implicit_fragment_token_is_parsed_and_errors_are_typed() { ... }
```

- [ ] **Step 2: Run tests to verify they fail** — `cargo test -- --nocapture`.

- [ ] **Step 3: Implement OAuth flow and Helix Create Clip**

Local callback server on port 3000, `response_type=token&scope=clips:edit`, token cached in app-data with expiry; `POST https://api.twitch.tv/helix/clips?broadcaster_id=...` using `Client-ID` + Bearer token. Local clip always succeeds even if official clip creation fails; official failure emits a warning toast.

- [ ] **Step 4: Build login UI**

Settings section with Client ID field, Login/Logout button, logged-in state, and instructions to register `http://localhost:3000` as redirect URI. Toggle `create_twitch_clip` only enabled when logged in.

- [ ] **Step 5: Run tests and verify** — `cargo test -- --nocapture`; manual with a real Twitch app registration if credentials are available; otherwise verify the error path shows a clear message.

- [ ] **Step 6: Commit**

```bash
cd C:\ClipHotkey && git add -A && git commit -m "feat: optional Twitch OAuth login and Helix Create Clip"
```

---

### Task 9: Error polish, docs, and final verification

**Files:**
- Modify: `README.md` (create), `src-tauri\src\error.rs`, `src\components\Toast.tsx`
- Create: `docs\TROUBLESHOOTING.md`

**Interfaces:**
- Consumes: all prior tasks.

- [ ] **Step 1: Add missing-dependency startup check**

On launch, run `test_dependencies` and show a persistent banner with install steps for ffmpeg and streamlink instead of failing silently.

- [ ] **Step 2: Write README**

Cover install, Twitch setup (none for local clips; Client ID + redirect URI for official clips), building (`npm install`, `npm run tauri build`), development, config file location, hotkey examples, buffer behavior, quality settings, and troubleshooting.

- [ ] **Step 3: Full verification**

Run: `cd C:\ClipHotkey; npm run build; cd src-tauri; cargo test; cargo build; npm run tauri build`
Expected: frontend build, all Rust tests pass, release installer produced in `src-tauri\target\release\bundle`.

- [ ] **Step 4: Commit**

```bash
cd C:\ClipHotkey && git add -A && git commit -m "docs: README and final error-handling polish"
```
