use crate::config::{
    check_dependencies, find_conflicts, needs_buffer_restart, normalize_binding, AppConfig,
    DependencyStatus, HotkeyConfig,
};
use crate::error::AppError;
use crate::events::{emit, AppEvent};
use crate::notifications;
use crate::{hotkeys, AppState};
use std::collections::HashMap;
use std::fs;
use tauri::{AppHandle, Manager, State};

use crate::events::ChannelStatus;
use crate::clip::{self, ClipMeta};
use std::path::PathBuf;
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_shell::ShellExt;

pub fn perform_clip(
    app: &AppHandle,
    channel: Option<String>,
    seconds: u32,
) -> Result<ClipMeta, AppError> {
    let state = app.state::<AppState>();
    let channel = channel
        .or_else(|| {
            state
                .config
                .lock()
                .ok()
                .and_then(|config| config.active_channel.clone())
        })
        .ok_or(AppError::NoActiveBuffer)?;

    let meta = {
        let buffers = state.buffers.lock().map_err(|error| {
            AppError::Other(format!("Buffer manager is unavailable: {error}"))
        })?;
        buffers.clip_last(&channel, seconds)?
    };

    emit(app, AppEvent::ClipSaved(meta.clone()));

    let (notifications_enabled, sound_enabled) = state
        .config
        .lock()
        .map(|config| (config.notifications, config.sound))
        .unwrap_or((true, true));
    notifications::on_clip_saved(app, &meta, notifications_enabled, sound_enabled);
    Ok(meta)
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
        buffers.stop_all();
        buffers.apply_config(&config);
        buffers.sync_channels(&config);
    }

    if let Err(error) = hotkeys::register_all(app, &config.hotkeys) {
        emit(
            app,
            AppEvent::Error(format!("Could not register hotkeys: {error}")),
        );
        return Err(error);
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
    let restart_buffers = needs_buffer_restart(&previous, &config);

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

    if restart_buffers {
        let mut buffers = state.buffers.lock().map_err(|error| {
            AppError::Other(format!("Buffer manager is unavailable: {error}"))
        })?;
        buffers.stop_all();
        buffers.apply_config(&config);
        buffers.sync_channels(&config);
    }

    if hotkeys_changed {
        if let Err(error) = hotkeys::register_all(&app, &config.hotkeys) {
            emit(
                &app,
                AppEvent::Error(format!("Could not register hotkeys: {error}")),
            );
            return Err(error);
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
) -> Result<ClipMeta, AppError> {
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
