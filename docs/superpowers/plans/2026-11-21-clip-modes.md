# Clip Modes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a three-way clip mode (`local-only`, `both`, `twitch-only`) that controls whether hotkeys use a rolling buffer, save an MP4, and/or create an official Twitch clip.

**Architecture:** A serialized `ClipMode` enum in the pure `config` module is the single source of truth. Buffer startup and channel sync treat `twitch-only` as "no channels wanted", so ffmpeg/streamlink never launch. The clip command branches on pure mode predicates, and the settings UI exposes the choice with mode-specific hints.

**Tech Stack:** Tauri 2 (Rust), React + TypeScript + Vite, serde, cargo test.

**Spec:** `docs/superpowers/specs/2026-11-21-clip-modes.md`

## Global Constraints

- Keep all Tauri/runtime types out of pure modules; runtime code stays behind `#[cfg(not(test))]`.
- Existing config JSON must migrate: `create_twitch_clip: true` → `both`, `false`/absent → `local-only`.
- Local clips keep the `{channel}_{date}_{time}.mp4` name and the `10..=120s` hotkey length validation.
- Official clips require user-supplied Client ID + OAuth `clips:edit`; failure must never invalidate a local MP4 in `both` mode.
- All spawned processes must go through `crate::process::command` so Windows hides console windows.
- Preserve the current UI identity; reuse existing `.segmented` and `.setting-row` styles.
- Verification commands: `cargo test -- --nocapture` in `src-tauri`, `npm run build`, `npm run tauri build` in the repo root.

## Review Focus

- Switching to `twitch-only` while channels are live must stop ffmpeg/streamlink and clear buffer state — test `wanted_channels` returns empty for `twitch-only` and unchanged otherwise.
- An old config with `create_twitch_clip: true` must keep creating official clips — test migration maps it to `both`, not `local-only`.
- A `twitch-only` hotkey with no active channel must give a channel-selection error, not "no active buffer" — test the mode predicate plus the exact error message in the command branch.
- `twitch-only` must not emit `clip-saved` or a local-save notification — test that the local-save predicate is false for `twitch-only` and true for the other modes.
- Twitch controls clip length in `twitch-only`; the UI must not advertise hotkey seconds as honored — test the settings hint text renders only for `twitch-only`, plus visual verification in the browser preview.

---

### Task 1: Config model and legacy migration

**Files:**
- Modify: `src-tauri/src/config.rs` (struct, `Default`, `load`, `needs_buffer_restart`, tests)
- Test: `src-tauri/src/config.rs` `mod tests`

**Interfaces:**
- Consumes: existing `AppConfig`, `AppError::InvalidConfig`.
- Produces: `pub enum ClipMode { LocalOnly, Both, TwitchOnly }` (Copy, Eq, `#[serde(rename_all = "kebab-case")]`, default `LocalOnly`); `AppConfig::clip_mode: ClipMode`; `pub fn uses_local_buffer(mode: ClipMode) -> bool`; `pub fn creates_official_clip(mode: ClipMode) -> bool`.
  - `uses_local_buffer`: true for `LocalOnly` and `Both`, false for `TwitchOnly`.
  - `creates_official_clip`: true for `Both` and `TwitchOnly`, false for `LocalOnly`.

- [ ] **Step 1: Write the failing tests**

In `config.rs` tests, add:
```rust
#[test] fn default_clip_mode_is_local_only()
#[test] fn legacy_create_twitch_clip_true_migrates_to_both()
#[test] fn legacy_create_twitch_clip_false_migrates_to_local_only()
#[test] fn saved_config_uses_clip_mode_without_legacy_flag()
#[test] fn clip_mode_restart_buffers_only_when_buffering_changes()
#[test] fn mode_predicates_describe_local_and_official_saves()
```
Migration tests write a JSON file with `create_twitch_clip` set and no `clip_mode`, call `AppConfig::load`, and assert the resulting `clip_mode`. The restart test asserts `needs_buffer_restart` is true for `LocalOnly`→`TwitchOnly` and `TwitchOnly`→`Both`, and false for `LocalOnly`→`Both`. The predicate test asserts the truth table from the Interfaces block.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test clip_mode -- --nocapture` in `src-tauri`
Expected: FAIL to compile (missing `ClipMode`, `clip_mode`, and predicates) — this is the red state.

- [ ] **Step 3: Implement the enum, field, migration, and predicates in `config.rs`**

- Define `ClipMode` with `#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]`, `#[serde(rename_all = "kebab-case")]`, `#[default] LocalOnly`.
- Replace `pub create_twitch_clip: bool` with `#[serde(default)] pub clip_mode: ClipMode`; set `clip_mode: ClipMode::LocalOnly` in `Default`.
- In `load`, parse the file into `serde_json::Value` as well as `AppConfig`; when the `clip_mode` key is absent, set `config.clip_mode` from the legacy boolean (`true` → `Both`, otherwise `LocalOnly`). Keep `validate()` unchanged.
- Add `uses_local_buffer` and `creates_official_clip` as free functions next to `needs_buffer_restart`.
- Extend `needs_buffer_restart` with `(old.clip_mode == ClipMode::TwitchOnly) != (new.clip_mode == ClipMode::TwitchOnly)`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -- --nocapture` in `src-tauri`
Expected: all tests PASS, including the new ones and the 40 existing tests.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/config.rs
git commit -m "feat: add clip mode config with legacy migration"
```

---

### Task 2: Buffer lifecycle follows clip mode

**Files:**
- Modify: `src-tauri/src/buffer.rs` (pure helper, `sync_channels`, tests)

**Interfaces:**
- Consumes: `crate::config::{AppConfig, ClipMode}` and `uses_local_buffer`.
- Produces: `pub fn wanted_channels(config: &AppConfig) -> Vec<String>` — empty when `uses_local_buffer(config.clip_mode)` is false, otherwise `config.channels.clone()`. `BufferManager::sync_channels` must call it.

- [ ] **Step 1: Write the failing tests**

In `buffer.rs` tests, add:
```rust
#[test] fn twitch_only_mode_wants_no_buffered_channels()
#[test] fn local_modes_want_every_configured_channel()
```
Use `AppConfig::default()` with channels pushed and assert exact vectors.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test wanted_channels -- --nocapture` in `src-tauri`
Expected: FAIL to compile (function missing).

- [ ] **Step 3: Implement `wanted_channels` and wire it into `sync_channels`**

Add the pure helper near `prune_segments`. In `sync_channels`, replace `let wanted: Vec<String> = config.channels.clone();` with `let wanted = wanted_channels(config);` so both startup (`lib.rs`) and settings save (`commands.rs`) stop all buffers when `twitch-only` is active. Do not change `stop_all`, `pause_all`, or `clip_last`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -- --nocapture` in `src-tauri`
Expected: all tests PASS.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/buffer.rs
git commit -m "feat: stop buffering when twitch-only clip mode is selected"
```

---

### Task 3: Mode-aware clipping command

**Files:**
- Modify: `src-tauri/src/commands.rs` (`perform_clip`, Helix helper)
- Modify: `src/lib/tauri.ts` (`triggerClip` return type)

**Interfaces:**
- Consumes: `uses_local_buffer`, `creates_official_clip`, `AppConfig::clip_mode`, `twitch::TwitchToken`, `twitch::get_user_id`, `twitch::create_clip`.
- Produces: `pub fn official_clip_failure_message(local_saved: bool, error: &str) -> String` in `config.rs` — returns `"Official clip failed (local clip saved): {error}"` when `local_saved`, else `"Official clip failed: {error}"`. `perform_clip(app: &AppHandle, channel: Option<String>, seconds: u32) -> Result<Option<ClipMeta>, AppError>` — `Some(meta)` when a local MP4 was saved, `None` in `twitch-only`. `triggerClip` in `src/lib/tauri.ts` returns `Promise<ClipMeta | null>`.

- [ ] **Step 1: Write the failing test**

Add to `config.rs` tests:
```rust
#[test] fn official_clip_failure_mentions_local_save_only_when_applicable()
```
Assert the two exact strings from the Interfaces block for `local_saved` true and false. This pins the message the command shows in `both` versus `twitch-only`.

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test official_clip_failure_mentions_local_save -- --nocapture` in `src-tauri`
Expected: FAIL to compile (function missing).

- [ ] **Step 3: Add the message helper and refactor `perform_clip`**

- Add `official_clip_failure_message` to `config.rs` next to the mode predicates, returning the exact strings from the Interfaces block.
- Read `clip_mode`, `twitch_client_id`, `notifications`, `sound`, and `active_channel` from config in one lock scope.
- Resolve the channel first; if absent, return `Err(AppError::Other("Select an active channel first.".to_string()))` in `twitch-only`, keeping `NoActiveBuffer` for buffering modes.
- If `uses_local_buffer(mode)`: keep the existing `buffers.clip_last`, `ClipSaved` emit, and notification block; set `saved = Some(meta.clone())`.
- If `!uses_local_buffer(mode)`: do not touch buffers and do not emit/notify a local save.
- Extract the existing Helix thread body into `fn spawn_official_clip(app: &AppHandle, dir: PathBuf, client_id: Option<String>, channel: String, local_saved: bool)`. Use `official_clip_failure_message(local_saved, &error.to_string())` for failures. Keep the success text `"Official Twitch clip created: {url}"` unchanged.
- Call `spawn_official_clip` only when `creates_official_clip(mode)`.
- Return `Ok(saved)`.
- Update `src/lib/tauri.ts` `triggerClip` to `invoke<ClipMeta | null>`.

- [ ] **Step 4: Run tests and build to verify**

Run: `cargo test -- --nocapture` in `src-tauri`, then `npm run build` in the repo root
Expected: all tests PASS and TypeScript compiles cleanly.

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/commands.rs src-tauri/src/config.rs src/lib/tauri.ts
git commit -m "feat: make hotkeys mode-aware for local and official clips"
```

---

### Task 4: Settings and dashboard UI

**Files:**
- Modify: `src/types.ts`, `src/lib/types.ts`, `src/devMock.ts`
- Modify: `src/components/SettingsPage.tsx`, `src/components/TwitchLogin.tsx`, `src/components/ChannelList.tsx`
- Modify: `src/App.tsx`, `src/styles.css`

**Interfaces:**
- Consumes: `ClipMode` from Task 1 and `AppConfig::clip_mode`.
- Produces: `export type ClipMode = "local-only" | "both" | "twitch-only"` in `src/types.ts`; `AppConfig.clip_mode: ClipMode` replaces `create_twitch_clip`. `ChannelList` gains `clipMode?: ClipMode`.

- [ ] **Step 1: Add the type change**

Replace `create_twitch_clip: boolean` with `clip_mode: ClipMode` in `src/types.ts` and `src/lib/types.ts`; add the `ClipMode` union. Set `clip_mode: "local-only"` in `src/devMock.ts`.

- [ ] **Step 2: Add the mode selector in `SettingsPage.tsx`**

In the "Clips & buffer" panel, add a `fieldset` with legend "Clip mode" and three radio inputs using the existing `.segmented` styling and values `local-only`, `both`, `twitch-only`. Labels: "Local only", "Both", "Twitch only". Beneath it render a `.setting-hint` picked by mode:
  - `local-only`: "Saves a local MP4 from a rolling buffer."
  - `both`: "Saves a local MP4 and creates an official Twitch clip."
  - `twitch-only`: "Creates an official Twitch clip only. Twitch chooses the clip length; no local MP4 is saved."

When `clip_mode === "twitch-only"`, hide the quality, output folder, and buffer size rows. Use `onUpdate((current) => ({ ...current, clip_mode: value }))`.

- [ ] **Step 3: Update `TwitchLogin.tsx`**

Remove the "Create an official clip with every save" checkbox block. Replace it with a `.setting-hint`: "Choose Clip mode in Clips & buffer to enable official clips."

- [ ] **Step 4: Update `ChannelList.tsx` and `App.tsx`**

In `ChannelList`, when `clipMode === "twitch-only"`: render a `state-chip chip-twitch` labeled "Twitch only", omit the buffer meter, and use the message "Official clips only — no local buffer." instead of the connecting fallback. Adjust the empty state copy to "Add a Twitch channel above to clip with hotkeys."

In `App.tsx`: compute `isTwitchOnly`; show dep chip "Twitch only" with title "Official clips need Twitch sign-in" and suppress the setup banner when `isTwitchOnly`. Footer summary becomes "Twitch clips · no local buffer" and the output path is omitted. Pass `clipMode={config.clip_mode}` to `ChannelList`.

- [ ] **Step 5: Style the new states**

In `styles.css`, add `.chip-twitch` (accent-tinted chip) and a small `.clip-mode-hint` rule. Reuse existing tokens; do not restyle the rest of the UI.

- [ ] **Step 6: Verify build and rendered states**

Run: `npm run build` in the repo root.
Then load `http://127.0.0.1:1420/` in the browser preview inside a 1120×740 iframe and check all three modes: the mode selector, hidden/visible buffer rows, the Twitch-only chip and missing meter, the dep chip, and the footer. Confirm no horizontal overflow and no console errors.

- [ ] **Step 7: Commit**

```bash
git add src docs/superpowers
git commit -m "feat: add clip mode selector to settings and dashboard"
```

---

## Final verification (after all tasks)

Run: `cargo test -- --nocapture` (in `src-tauri`), `npm run build`, `npm run tauri build`, then relaunch the release app and confirm each mode clips as described in the spec's table. Both installers must rebuild successfully.
