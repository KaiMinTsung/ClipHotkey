use crate::config::{check_dependencies, AppConfig, DependencyStatus};
use crate::error::AppError;
use crate::events::{emit, AppEvent};
use crate::{hotkeys, AppState};
use std::collections::HashMap;
use tauri::{AppHandle, Manager, State};

use crate::events::ChannelStatus;
use crate::clip::ClipMeta;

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

#[tauri::command]
pub fn update_config(
    config: AppConfig,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), AppError> {
    let mut config = config;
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

    hotkeys::register_all(&app, &config.hotkeys)?;
    Ok(())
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
