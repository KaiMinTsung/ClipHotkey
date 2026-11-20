use crate::buffer::clip_filename;
use crate::error::AppError;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipMeta {
    pub path: PathBuf,
    pub thumbnail: Option<PathBuf>,
    pub channel: String,
    pub seconds: u32,
    pub created_at: DateTime<Local>,
}

pub fn concat_line(path: &Path) -> String {
    let normalized = path
        .to_string_lossy()
        .replace('\\', "/")
        .replace('\'', "'\\''");
    format!("file '{normalized}'\n")
}

/// How much to seek into the concatenated buffer so `-t seconds` keeps the
/// newest part rather than the oldest part of the selected segments.
pub fn clip_start_offset(durations: &[f64], seconds: u32) -> f64 {
    let total: f64 = durations.iter().sum();
    (total - seconds as f64).max(0.0)
}

fn segment_duration(path: &Path) -> f64 {
    std::process::Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=nw=1:nk=1",
        ])
        .arg(path)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| {
            String::from_utf8_lossy(&output.stdout)
                .trim()
                .parse::<f64>()
                .ok()
        })
        .filter(|duration| duration.is_finite() && *duration > 0.0)
        // Buffering writes two-second segments; use that when ffprobe is absent.
        .unwrap_or(2.0)
}

fn run_ffmpeg(args: &[&str]) -> Result<(), AppError> {
    let status = std::process::Command::new("ffmpeg")
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .output()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                AppError::Dependency(
                    "ffmpeg was not found. Install it from https://ffmpeg.org and restart ClipHotkey."
                        .to_string(),
                )
            } else {
                AppError::Other(format!("Could not start ffmpeg: {error}"))
            }
        })?;

    if status.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&status.stderr);
        Err(AppError::Other(format!(
            "ffmpeg failed: {}",
            stderr.trim().lines().last().unwrap_or("unknown error")
        )))
    }
}

pub fn save_clip(
    segments: &[PathBuf],
    output_dir: &Path,
    channel: &str,
    seconds: u32,
    app_data_dir: &Path,
) -> Result<ClipMeta, AppError> {
    if segments.is_empty() {
        return Err(AppError::NoActiveBuffer);
    }

    fs::create_dir_all(output_dir)?;
    let now = Local::now();
    let filename = clip_filename(channel, now);
    let output_path = output_dir.join(&filename);

    let temp_dir = app_data_dir.join("temp");
    fs::create_dir_all(&temp_dir)?;
    let list_path = temp_dir.join(format!(
        "concat-{}-{}.txt",
        now.timestamp_nanos_opt().unwrap_or(0),
        std::process::id()
    ));
    let mut list_contents = String::new();
    for segment in segments {
        list_contents.push_str(&concat_line(segment));
    }
    fs::write(&list_path, list_contents)?;

    let list_arg = list_path.to_string_lossy().to_string();
    let output_arg = output_path.to_string_lossy().to_string();
    let seconds_arg = seconds.to_string();
    let durations: Vec<f64> = segments.iter().map(|segment| segment_duration(segment)).collect();
    let offset = clip_start_offset(&durations, seconds);
    let offset_arg = format!("{offset:.3}");

    let mut args = vec!["-hide_banner", "-loglevel", "error", "-y"];
    if offset > 0.0 {
        args.extend(["-ss", &offset_arg]);
    }
    args.extend([
        "-f",
        "concat",
        "-safe",
        "0",
        "-i",
        &list_arg,
        "-t",
        &seconds_arg,
        "-c",
        "copy",
        "-movflags",
        "+faststart",
        &output_arg,
    ]);
    let cut = run_ffmpeg(&args);
    let _ = fs::remove_file(&list_path);
    cut?;

    if !output_path.exists() || fs::metadata(&output_path)?.len() == 0 {
        return Err(AppError::Other("ffmpeg produced an empty clip".to_string()));
    }

    let thumbnail_dir = app_data_dir.join("thumbnails");
    fs::create_dir_all(&thumbnail_dir)?;
    let stem = output_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("clip");
    let thumbnail_path = thumbnail_dir.join(format!("{stem}.jpg"));
    let thumbnail_arg = thumbnail_path.to_string_lossy().to_string();
    let thumbnail = match run_ffmpeg(&[
        "-hide_banner",
        "-loglevel",
        "error",
        "-y",
        "-ss",
        "0.1",
        "-i",
        &output_arg,
        "-frames:v",
        "1",
        "-q:v",
        "3",
        &thumbnail_arg,
    ]) {
        Ok(()) if thumbnail_path.exists() => Some(thumbnail_path),
        _ => None,
    };

    let meta = ClipMeta {
        path: output_path,
        thumbnail,
        channel: channel.to_string(),
        seconds,
        created_at: now,
    };

    let clips_path = app_data_dir.join("clips.json");
    let mut clips: Vec<ClipMeta> = if clips_path.exists() {
        let contents = fs::read_to_string(&clips_path)?;
        serde_json::from_str(&contents).unwrap_or_default()
    } else {
        Vec::new()
    };
    clips.insert(0, meta.clone());
    fs::write(&clips_path, serde_json::to_string_pretty(&clips).map_err(|error| {
        AppError::Other(format!("Could not save clip metadata: {error}"))
    })?)?;

    Ok(meta)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn concat_list_escapes_single_quotes() {
        assert_eq!(
            concat_line(Path::new("C:/clips/it's.mp4")),
            "file 'C:/clips/it'\\''s.mp4'\n"
        );
    }

    #[test]
    fn clip_start_offset_keeps_the_newest_seconds() {
        assert_eq!(clip_start_offset(&[2.0, 2.0, 2.0, 2.0, 2.0, 2.0], 10), 2.0);
        assert_eq!(clip_start_offset(&[2.0, 2.0, 2.0], 10), 0.0);
    }
}
