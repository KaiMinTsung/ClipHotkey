use crate::commands::perform_clip;
use crate::config::HotkeyConfig;
use crate::error::AppError;
use crate::events::{emit, AppEvent};
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub fn register_all(app: &AppHandle, hotkeys: &[HotkeyConfig]) -> Result<(), AppError> {
    app.global_shortcut()
        .unregister_all()
        .map_err(|error| AppError::Other(format!("Could not clear hotkeys: {error}")))?;

    for hotkey in hotkeys.iter().filter(|hotkey| hotkey.enabled) {
        let binding = hotkey.binding.clone();
        let seconds = hotkey.seconds;

        app.global_shortcut()
            .on_shortcut(binding.as_str(), move |app, _shortcut, event| {
                if event.state != ShortcutState::Pressed {
                    return;
                }
                if let Err(error) = perform_clip(app, None, seconds) {
                    emit(app, AppEvent::Error(error.to_string()));
                }
            })
            .map_err(|error| {
                AppError::Other(format!("Could not register hotkey '{binding}': {error}"))
            })?;
    }

    Ok(())
}
