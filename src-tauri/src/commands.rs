use crate::config::{
    buffer_apply_plan, check_dependencies, creates_official_clip, find_conflicts,
    normalize_binding, official_clip_failure_message, should_play_official_clip_sound,
    uses_local_buffer, AppConfig, DependencyStatus, HotkeyConfig,
};
use crate::error::AppError;
use crate::events::{emit, AppEvent, TwitchLoginResult};
use crate::notifications;
use crate::twitch;
use crate::{hotkeys, AppState};
use std::collections::HashMap;
use std::fs;
use tauri::{AppHandle, Manager, State};

use crate::events::ChannelStatus;
use crate::clip::{self, ClipMeta};
use std::path::PathBuf;
use serde::Serialize;
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_shell::ShellExt;

/// Helix calls may take a few seconds, so they run off the hotkey thread and
/// report through events. In `both` mode the local MP4 is already on disk when
/// this runs, which changes the failure wording.
fn spawn_official_clip(
    app: &AppHandle,
    dir: PathBuf,
    client_id: Option<String>,
    channel: String,
    local_saved: bool,
    sound_enabled: bool,
    sound_file: Option<PathBuf>,
    sound_volume: f32,
) {
    let handle = app.clone();
    std::thread::spawn(move || {
        match twitch::TwitchToken::load(&dir) {
            Ok(Some(token))
                if !token.is_expired()
                    && client_id
                        .as_deref()
                        .map_or(true, |id| id == token.client_id) =>
            {
                match twitch::get_user_id(&channel, &token)
                    .and_then(|id| twitch::create_clip(&id, &token))
                {
                    Ok(url) => {
                        emit(
                            &handle,
                            AppEvent::Info(format!("Official Twitch clip created: {url}")),
                        );
                        if sound_enabled {
                            let _ = notifications::play_clip_sound(sound_file.as_deref(), sound_volume);
                        }
                    }
                    Err(error) => emit(
                        &handle,
                        AppEvent::Error(official_clip_failure_message(
                            local_saved,
                            &error.to_string(),
                        )),
                    ),
                }
            }
            Ok(_) => emit(
                &handle,
                AppEvent::Error(
                    "Official clip skipped: sign in to Twitch with the configured Client ID first."
                        .to_string(),
                ),
            ),
            Err(error) => emit(
                &handle,
                AppEvent::Error(format!("Official clip skipped: {error}")),
            ),
        }
    });
}

pub fn perform_clip(
    app: &AppHandle,
    channel: Option<String>,
    seconds: u32,
) -> Result<Option<ClipMeta>, AppError> {
    let state = app.state::<AppState>();
    let (
        mode,
        configured_client_id,
        notifications_enabled,
        sound_enabled,
        sound_file,
        sound_volume,
        active_channel,
    ) = state
        .config
        .lock()
        .map(|config| {
            (
                config.clip_mode,
                config.twitch_client_id.clone(),
                config.notifications,
                config.sound,
                config.clip_sound.clone(),
                config.sound_volume,
                config.active_channel.clone(),
            )
        })
        .map_err(|error| AppError::Other(format!("Settings are unavailable: {error}")))?;

    let channel = channel.or(active_channel).ok_or_else(|| {
        if uses_local_buffer(mode) {
            AppError::NoActiveBuffer
        } else {
            AppError::Other("Select an active channel first.".to_string())
        }
    })?;

    let saved = if uses_local_buffer(mode) {
        let meta = {
            let buffers = state.buffers.lock().map_err(|error| {
                AppError::Other(format!("Buffer manager is unavailable: {error}"))
            })?;
            buffers.clip_last(&channel, seconds)?
        };
        emit(app, AppEvent::ClipSaved(meta.clone()));
        notifications::on_clip_saved(
            app,
            &meta,
            notifications_enabled,
            sound_enabled,
            sound_file.as_deref(),
            sound_volume,
        );
        Some(meta)
    } else {
        None
    };

    if creates_official_clip(mode) {
        let local_saved = saved.is_some();
        spawn_official_clip(
            app,
            state.app_data_dir.clone(),
            configured_client_id,
            channel,
            local_saved,
            should_play_official_clip_sound(local_saved, sound_enabled),
            sound_file,
            sound_volume,
        );
    }

    Ok(saved)
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> Result<AppConfig, AppError> {
    let config = state
        .config
        .lock()
        .map_err(|error| AppError::Other(format!("Settings are unavailable: {error}")))?;
    Ok(config.clone())
}

/// Persist a config, apply it to buffers and re-register global shortcuts.
fn persist_and_apply(
    app: &AppHandle,
    mut config: AppConfig,
    state: &State<'_, AppState>,
) -> Result<(), AppError> {
    config.validate()?;
    let previous = current_config(state)?;
    let plan = buffer_apply_plan(&previous, &config);
    config.save(&state.config_path)?;

    {
        let mut current = state
            .config
            .lock()
            .map_err(|error| AppError::Other(format!("Settings are unavailable: {error}")))?;
        *current = config.clone();
    }

    {
        let mut buffers = state.buffers.lock().map_err(|error| {
            AppError::Other(format!("Buffer manager is unavailable: {error}"))
        })?;
        if plan.restart_all {
            buffers.stop_all();
        }
        // Always hand over the new output folder and capture settings: they
        // take effect for the next clip without interrupting live buffers.
        buffers.apply_config(&config);
        if plan.sync_channels {
            buffers.sync_channels(&config);
        }
    }

    match hotkeys::register_all(app, &config.hotkeys) {
        Ok(warnings) => {
            for warning in warnings {
                emit(app, AppEvent::Error(warning));
            }
        }
        Err(error) => {
            emit(
                app,
                AppEvent::Error(format!("Could not register hotkeys: {error}")),
            );
            return Err(error);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn update_config(
    config: AppConfig,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), AppError> {
    persist_and_apply(&app, config, &state)
}

/// Settings-page save path. Presentation and feedback changes persist without
/// tearing down live buffers; capture-affecting changes still re-apply.
#[tauri::command]
pub fn update_settings(
    config: AppConfig,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), AppError> {
    let mut config = config;
    config.validate()?;
    let previous = current_config(&state)?;
    let hotkeys_changed = previous.hotkeys != config.hotkeys;
    let plan = buffer_apply_plan(&previous, &config);

    config.save(&state.config_path)?;
    {
        let mut current = state
            .config
            .lock()
            .map_err(|error| AppError::Other(format!("Settings are unavailable: {error}")))?;
        *current = config.clone();
    }

    if config.start_with_system != previous.start_with_system {
        if config.start_with_system {
            app.autolaunch()
                .enable()
                .map_err(|error| AppError::Other(format!("Could not enable autostart: {error}")))?;
        } else {
            app.autolaunch()
                .disable()
                .map_err(|error| AppError::Other(format!("Could not disable autostart: {error}")))?;
        }
    }

    if plan.restart_all || plan.sync_channels || previous.output_dir != config.output_dir {
        let mut buffers = state.buffers.lock().map_err(|error| {
            AppError::Other(format!("Buffer manager is unavailable: {error}"))
        })?;
        if plan.restart_all {
            buffers.stop_all();
        }
        buffers.apply_config(&config);
        if plan.sync_channels {
            buffers.sync_channels(&config);
        }
    }

    if previous.output_dir != config.output_dir {
        // Keep the clip rail in step with the folder buffer clips now land in.
        crate::events::emit(
            &app,
            AppEvent::Info(format!("Clips now save to {}", config.output_dir.display())),
        );
    }

    if hotkeys_changed {
        match hotkeys::register_all(&app, &config.hotkeys) {
            Ok(warnings) => {
                for warning in warnings {
                    emit(&app, AppEvent::Error(warning));
                }
            }
            Err(error) => {
                emit(
                    &app,
                    AppEvent::Error(format!("Could not register hotkeys: {error}")),
                );
                return Err(error);
            }
        }
    }
    Ok(())
}

fn current_config(state: &State<'_, AppState>) -> Result<AppConfig, AppError> {
    Ok(state
        .config
        .lock()
        .map_err(|error| AppError::Other(format!("Settings are unavailable: {error}")))?
        .clone())
}

#[tauri::command]
pub fn list_hotkeys(state: State<'_, AppState>) -> Result<Vec<HotkeyConfig>, AppError> {
    Ok(current_config(&state)?.hotkeys)
}

#[tauri::command]
pub fn check_hotkey_conflicts(
    state: State<'_, AppState>,
) -> Result<Vec<(String, String)>, AppError> {
    Ok(find_conflicts(&current_config(&state)?.hotkeys))
}

#[tauri::command]
pub fn set_hotkey_binding(
    id: String,
    binding: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), AppError> {
    let mut config = current_config(&state)?;
    let hotkey = config
        .hotkeys
        .iter_mut()
        .find(|hotkey| hotkey.id == id)
        .ok_or_else(|| AppError::InvalidConfig(format!("Unknown hotkey '{id}'")))?;
    let normalized = normalize_binding(&binding);
    if normalized.is_empty() {
        return Err(AppError::InvalidConfig(
            "A hotkey binding cannot be empty".to_string(),
        ));
    }
    hotkey.binding = binding.trim().to_string();
    persist_and_apply(&app, config, &state)
}

#[tauri::command]
pub fn set_hotkey_seconds(
    id: String,
    seconds: u32,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), AppError> {
    let mut config = current_config(&state)?;
    let hotkey = config
        .hotkeys
        .iter_mut()
        .find(|hotkey| hotkey.id == id)
        .ok_or_else(|| AppError::InvalidConfig(format!("Unknown hotkey '{id}'")))?;
    hotkey.seconds = seconds;
    persist_and_apply(&app, config, &state)
}

#[tauri::command]
pub fn set_hotkey_enabled(
    id: String,
    enabled: bool,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), AppError> {
    let mut config = current_config(&state)?;
    let hotkey = config
        .hotkeys
        .iter_mut()
        .find(|hotkey| hotkey.id == id)
        .ok_or_else(|| AppError::InvalidConfig(format!("Unknown hotkey '{id}'")))?;
    hotkey.enabled = enabled;
    persist_and_apply(&app, config, &state)
}

#[tauri::command]
pub fn add_hotkey(
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<HotkeyConfig, AppError> {
    let mut config = current_config(&state)?;
    let used: Vec<String> = config
        .hotkeys
        .iter()
        .map(|hotkey| normalize_binding(&hotkey.binding))
        .collect();
    let binding = ["F11", "F12", "F8", "F7", "F6", "F5", "Ctrl+Alt+K", "Ctrl+Alt+J"]
        .iter()
        .map(|candidate| *candidate)
        .find(|candidate| !used.contains(&normalize_binding(candidate)))
        .ok_or_else(|| AppError::Other("No unused hotkey binding is available".to_string()))?;

    let mut index = 1;
    while config
        .hotkeys
        .iter()
        .any(|hotkey| hotkey.id == format!("clip-{index}"))
    {
        index += 1;
    }
    let id = format!("clip-{index}");
    let hotkey = HotkeyConfig::new(&id, binding, 30);
    config.hotkeys.push(hotkey.clone());
    persist_and_apply(&app, config, &state)?;
    Ok(hotkey)
}

#[tauri::command]
pub fn remove_hotkey(
    id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), AppError> {
    let mut config = current_config(&state)?;
    if config.hotkeys.len() <= 1 {
        return Err(AppError::InvalidConfig(
            "At least one hotkey is required".to_string(),
        ));
    }
    let before = config.hotkeys.len();
    config.hotkeys.retain(|hotkey| hotkey.id != id);
    if config.hotkeys.len() == before {
        return Err(AppError::InvalidConfig(format!("Unknown hotkey '{id}'")));
    }
    persist_and_apply(&app, config, &state)
}

#[tauri::command]
pub fn trigger_clip(
    channel: Option<String>,
    seconds: u32,
    app: AppHandle,
) -> Result<Option<ClipMeta>, AppError> {
    perform_clip(&app, channel, seconds)
}

#[tauri::command]
pub fn test_dependencies(state: State<'_, AppState>) -> DependencyStatus {
    let streamlink_path = state
        .config
        .lock()
        .map(|config| config.streamlink_path.clone())
        .unwrap_or_else(|_| "streamlink".to_string());
    check_dependencies(&streamlink_path)
}

#[tauri::command]
pub fn get_status(state: State<'_, AppState>) -> HashMap<String, ChannelStatus> {
    state
        .buffers
        .lock()
        .map(|buffers| buffers.statuses())
        .unwrap_or_default()
}

#[tauri::command]
pub fn pause_buffering(paused: bool, state: State<'_, AppState>) -> Result<(), AppError> {
    let mut buffers = state.buffers.lock().map_err(|error| {
        AppError::Other(format!("Buffer manager is unavailable: {error}"))
    })?;
    buffers.pause_all(paused);
    Ok(())
}

#[tauri::command]
pub fn list_clips(state: State<'_, AppState>) -> Result<Vec<ClipMeta>, AppError> {
    clip::list_clips(&state.app_data_dir)
}

#[tauri::command]
pub fn rename_clip(
    path: PathBuf,
    new_stem: String,
    state: State<'_, AppState>,
) -> Result<ClipMeta, AppError> {
    clip::rename_clip(&state.app_data_dir, &path, &new_stem)
}

#[tauri::command]
pub fn delete_clip(path: PathBuf, state: State<'_, AppState>) -> Result<(), AppError> {
    clip::delete_clip(&state.app_data_dir, &path)
}

pub fn open_clips_folder_command(app: &AppHandle) -> Result<(), AppError> {
    let folder = app
        .state::<AppState>()
        .config
        .lock()
        .map_err(|error| AppError::Other(format!("Settings are unavailable: {error}")))?
        .output_dir
        .clone();
    fs::create_dir_all(&folder)?;
    #[allow(deprecated)]
    app.shell()
        .open(folder.to_string_lossy().to_string(), None)
        .map_err(|error| AppError::Other(format!("Could not open clips folder: {error}")))
}

#[tauri::command]
pub fn open_clips_folder(app: AppHandle) -> Result<(), AppError> {
    open_clips_folder_command(&app)
}

/// Preview the chosen confirmation sound (or the bundled chime when `None`).
/// Playback blocks until the sound ends, so keep it off the UI thread.
#[tauri::command]
pub async fn preview_clip_sound(path: Option<PathBuf>, volume: f32) -> Result<(), AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        notifications::preview_clip_sound(path.as_deref(), volume)
    })
    .await
    .map_err(|error| AppError::Other(format!("Could not play clip sound: {error}")))?
}

#[tauri::command]
pub fn play_clip(path: PathBuf, state: State<'_, AppState>, app: AppHandle) -> Result<(), AppError> {
    // Only clips in the library may be handed to the OS shell.
    let known = clip::list_clips(&state.app_data_dir)?
        .into_iter()
        .any(|clip| clip.path == path);
    if !known {
        return Err(AppError::InvalidConfig(
            "Clip is no longer in the library".to_string(),
        ));
    }
    #[allow(deprecated)]
    app.shell()
        .open(path.to_string_lossy().to_string(), None)
        .map_err(|error| AppError::Other(format!("Could not play clip: {error}")))
}

/// Frontend-facing snapshot of the cached Twitch login.
#[derive(Debug, Serialize)]
pub struct TwitchStatus {
    pub signed_in: bool,
    pub expired: bool,
    pub client_id: Option<String>,
}

/// Start the implicit OAuth flow. The command returns immediately; the local
/// callback runs on a worker thread and reports the outcome through an event.
#[tauri::command]
pub fn twitch_login(
    client_id: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), AppError> {
    let client_id = client_id.trim().to_string();
    if client_id.is_empty() {
        return Err(AppError::InvalidConfig(
            "Enter your Twitch Client ID before signing in.".to_string(),
        ));
    }

    // Persist the Client ID without touching capture settings or buffers.
    {
        let mut config = current_config(&state)?;
        config.twitch_client_id = Some(client_id.clone());
        config.save(&state.config_path)?;
        let mut current = state
            .config
            .lock()
            .map_err(|error| AppError::Other(format!("Settings are unavailable: {error}")))?;
        *current = config;
    }

    let listener = twitch::bind_callback()?;
    let url = twitch::build_authorize_url(&client_id, twitch::REDIRECT_PORT);
    #[allow(deprecated)]
    app.shell()
        .open(url, None)
        .map_err(|error| AppError::Other(format!("Could not open the Twitch sign-in page: {error}")))?;

    let dir = state.app_data_dir.clone();
    let handle = app.clone();
    std::thread::spawn(move || {
        let result = twitch::wait_for_callback(listener, &dir, &client_id);
        let (success, message) = match result {
            Ok(()) => (true, "Signed in to Twitch. Official clips are enabled.".to_string()),
            Err(error) => (false, error.to_string()),
        };
        emit(
            &handle,
            AppEvent::TwitchLogin(TwitchLoginResult { success, message }),
        );
    });
    Ok(())
}

#[tauri::command]
pub fn twitch_logout(state: State<'_, AppState>) -> Result<(), AppError> {
    twitch::TwitchToken::clear(&state.app_data_dir)
}

#[tauri::command]
pub fn twitch_status(state: State<'_, AppState>) -> Result<TwitchStatus, AppError> {
    let client_id = state
        .config
        .lock()
        .map_err(|error| AppError::Other(format!("Settings are unavailable: {error}")))?
        .twitch_client_id
        .clone();
    let token = twitch::TwitchToken::load(&state.app_data_dir)?;
    let signed_in = token
        .as_ref()
        .is_some_and(|token| client_id.as_deref().map_or(true, |id| id == token.client_id));
    Ok(TwitchStatus {
        signed_in,
        expired: token.is_some_and(|token| token.is_expired()),
        client_id,
    })
}
