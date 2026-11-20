use crate::clip::ClipMeta;
use crate::error::AppError;
use std::io::Cursor;
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

/// Short, locally generated confirmation tone; no external asset at runtime.
static CLIP_SOUND: &[u8] = include_bytes!("../../assets/clip-sound.wav");

pub fn notify_clip_saved(app: &AppHandle, clip: &ClipMeta) {
    app.notification()
        .builder()
        .title("Clip saved")
        .body(format!(
            "{} · {}s · {}",
            clip.channel,
            clip.seconds,
            clip.path.display()
        ))
        .show()
        .ok();
}

pub fn play_clip_sound() -> Result<(), AppError> {
    let mut handle = rodio::DeviceSinkBuilder::open_default_sink()
        .map_err(|error| AppError::Other(format!("No audio output: {error}")))?;
    handle.log_on_drop(false);
    let player = rodio::play(&handle.mixer(), Cursor::new(CLIP_SOUND))
        .map_err(|error| AppError::Other(format!("Could not play clip sound: {error}")))?;
    player.sleep_until_end();
    Ok(())
}

/// Feedback is best-effort: a missing audio device or notification permission
/// must never stop a clip from being saved.
pub fn on_clip_saved(app: &AppHandle, clip: &ClipMeta, notifications: bool, sound: bool) {
    if notifications {
        notify_clip_saved(app, clip);
    }
    if sound {
        let _ = play_clip_sound();
    }
}
