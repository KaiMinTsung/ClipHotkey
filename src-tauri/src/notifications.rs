use crate::clip::ClipMeta;
use crate::error::AppError;
use std::fs::File;
use std::io::{BufReader, Cursor};
use std::path::Path;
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

/// Plays a sound with the given volume (0.0 - 1.0).
/// Uses rodio's Player which supports volume control.
fn play_sound<P: AsRef<Path>>(path: P, volume: f32) -> Result<(), AppError> {
    let mut handle = rodio::DeviceSinkBuilder::open_default_sink()
        .map_err(|error| AppError::Other(format!("No audio output: {error}")))?;
    handle.log_on_drop(false);
    let mixer = handle.mixer();

    let file = File::open(path)
        .map_err(|error| AppError::Other(format!("Could not open sound file: {error}")))?;
    let reader = BufReader::new(file);

    let player = rodio::play(mixer, reader)
        .map_err(|error| AppError::Other(format!("Could not play sound: {error}")))?;

    player.set_volume(volume.clamp(0.0, 1.0));
    player.sleep_until_end();
    Ok(())
}

/// Plays the built-in clip sound with the given volume.
fn play_builtin(volume: f32) -> Result<(), AppError> {
    let mut handle = rodio::DeviceSinkBuilder::open_default_sink()
        .map_err(|error| AppError::Other(format!("No audio output: {error}")))?;
    handle.log_on_drop(false);
    let mixer = handle.mixer();

    let player = rodio::play(mixer, Cursor::new(CLIP_SOUND))
        .map_err(|error| AppError::Other(format!("Could not play clip sound: {error}")))?;

    player.set_volume(volume.clamp(0.0, 1.0));
    player.sleep_until_end();
    Ok(())
}

/// Plays the chosen sound, or the bundled chime when no custom file is set.
/// Unlike the best-effort clip feedback below, previews surface errors so a
/// corrupt or unsupported file does not silently fall back.
pub fn preview_clip_sound(path: Option<&Path>, volume: f32) -> Result<(), AppError> {
    let Some(path) = path else {
        return play_builtin(volume);
    };

    play_sound(path, volume)
}

/// Clip feedback must never fail just because a custom file was moved or a
/// codec is unsupported; fall back to the bundled chime in that case.
pub fn play_clip_sound(path: Option<&Path>, volume: f32) -> Result<(), AppError> {
    match preview_clip_sound(path, volume) {
        Ok(()) => Ok(()),
        Err(_) if path.is_some() => preview_clip_sound(None, volume),
        Err(error) => Err(error),
    }
}

/// Feedback is best-effort: a missing audio device or notification permission
/// must never stop a clip from being saved.
pub fn on_clip_saved(
    app: &AppHandle,
    clip: &ClipMeta,
    notifications: bool,
    sound: bool,
    sound_file: Option<&Path>,
    volume: f32,
) {
    if notifications {
        notify_clip_saved(app, clip);
    }
    if sound {
        // Playback blocks until the sound ends; never hold up the caller
        // (clip hotkeys and clip commands run on the main thread).
        let sound_file = sound_file.map(|path| path.to_path_buf());
        std::thread::spawn(move || {
            let _ = play_clip_sound(sound_file.as_deref(), volume);
        });
    }
}