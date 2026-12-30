use crate::commands::perform_clip;
use crate::config::{registration_plan, HotkeyConfig};
use crate::error::AppError;
use crate::events::{emit, AppEvent};
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Register every enabled hotkey. A single hotkey that cannot be registered
/// (duplicate binding, key owned by another app, ...) is reported as a warning
/// instead of aborting the rest: one bad entry must never take the app down.
pub fn register_all(app: &AppHandle, hotkeys: &[HotkeyConfig]) -> Result<Vec<String>, AppError> {
    app.global_shortcut()
        .unregister_all()
        .map_err(|error| AppError::Other(format!("Could not clear hotkeys: {error}")))?;

    let plan = registration_plan(hotkeys);
    let mut warnings = plan.warnings;

    for hotkey in plan.hotkeys {
        let binding = hotkey.binding.clone();
        let seconds = hotkey.seconds;

        let result =
            app.global_shortcut()
                .on_shortcut(binding.as_str(), move |app, _shortcut, event| {
                    if event.state != ShortcutState::Pressed {
                        return;
                    }
                    if let Err(error) = perform_clip(app, None, seconds) {
                        emit(app, AppEvent::Error(error.to_string()));
                    }
                });

        if let Err(error) = result {
            warnings.push(format!("Could not register hotkey '{binding}': {error}"));
        }
    }

    Ok(warnings)
}
