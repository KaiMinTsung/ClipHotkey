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

fn clips_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("clips.json")
}

fn read_clips(app_data_dir: &Path) -> Result<Vec<ClipMeta>, AppError> {
    let path = clips_path(app_data_dir);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let contents = fs::read_to_string(&path)?;
    serde_json::from_str(&contents).map_err(|error| {
        AppError::Other(format!("Could not read clip metadata: {error}"))
    })
}

fn write_clips(app_data_dir: &Path, clips: &[ClipMeta]) -> Result<(), AppError> {
    let contents = serde_json::to_string_pretty(clips)
        .map_err(|error| AppError::Other(format!("Could not save clip metadata: {error}")))?;
    fs::write(clips_path(app_data_dir), contents)?;
    Ok(())
}

/// All clip file actions are restricted to paths recorded in clips.json. This
/// keeps a crafted IPC call from renaming or deleting arbitrary files.
fn safe_stem(raw: &str) -> Result<String, AppError> {
    let stem: String = raw
        .trim()
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let stem = stem.trim().trim_matches('.').trim();
    if stem.is_empty() {
        return Err(AppError::InvalidConfig(
            "Clip name cannot be empty".to_string(),
        ));
    }
    let stem: String = stem.chars().take(120).collect();
    Ok(stem)
}

pub fn list_clips(app_data_dir: &Path) -> Result<Vec<ClipMeta>, AppError> {
    read_clips(app_data_dir)
}

pub fn rename_clip(
    app_data_dir: &Path,
    path: &Path,
    new_stem: &str,
) -> Result<ClipMeta, AppError> {
    let mut clips = read_clips(app_data_dir)?;
    let index = clips
        .iter()
        .position(|clip| clip.path == path)
        .ok_or_else(|| AppError::InvalidConfig("Clip is no longer in the library".to_string()))?;
    let stem = safe_stem(new_stem)?;

    let parent = path.parent().unwrap_or_else(|| Path::new(""));
    let extension = path.extension().and_then(|value| value.to_str()).unwrap_or("mp4");
    let new_path = parent.join(format!("{stem}.{extension}"));
    if new_path != path && new_path.exists() {
        return Err(AppError::InvalidConfig(
            "A clip with that name already exists".to_string(),
        ));
    }

    if new_path != path {
        fs::rename(path, &new_path)?;
    }

    let new_thumbnail = clips[index]
        .thumbnail
        .as_ref()
        .and_then(|thumbnail| {
            let extension = thumbnail
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or("jpg");
            thumbnail.parent().map(|parent| {
                let candidate = parent.join(format!("{stem}.{extension}"));
                if candidate != *thumbnail && candidate.exists() {
                    let _ = fs::remove_file(&candidate);
                }
                if fs::rename(thumbnail, &candidate).is_ok() {
                    candidate
                } else {
                    thumbnail.clone()
                }
            })
        });

    let mut clip = clips.remove(index);
    clip.path = new_path;
    if new_thumbnail.is_some() {
        clip.thumbnail = new_thumbnail;
    }
    clips.insert(0, clip.clone());
    write_clips(app_data_dir, &clips)?;
    Ok(clip)
}

pub fn delete_clip(app_data_dir: &Path, path: &Path) -> Result<(), AppError> {
    let mut clips = read_clips(app_data_dir)?;
    let index = clips
        .iter()
        .position(|clip| clip.path == path)
        .ok_or_else(|| AppError::InvalidConfig("Clip is no longer in the library".to_string()))?;
    let clip = clips.remove(index);

    if path.exists() {
        fs::remove_file(path)?;
    }
    if let Some(thumbnail) = &clip.thumbnail {
        if thumbnail.exists() {
            let _ = fs::remove_file(thumbnail);
        }
    }
    write_clips(app_data_dir, &clips)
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

    fn test_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cliphotkey_clip_test_{label}_{}_{}",
            std::process::id(),
            Local::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn seed_clip(dir: &Path) -> (PathBuf, PathBuf) {
        let output_dir = dir.join("clips");
        let thumb_dir = dir.join("thumbnails");
        fs::create_dir_all(&output_dir).unwrap();
        fs::create_dir_all(&thumb_dir).unwrap();

        let path = output_dir.join("channel_2026-01-01_12-00-00.mp4");
        let thumbnail = thumb_dir.join("channel_2026-01-01_12-00-00.jpg");
        fs::write(&path, b"video").unwrap();
        fs::write(&thumbnail, b"thumb").unwrap();

        let meta = ClipMeta {
            path: path.clone(),
            thumbnail: Some(thumbnail.clone()),
            channel: "channel".to_string(),
            seconds: 30,
            created_at: Local::now(),
        };
        fs::write(
            dir.join("clips.json"),
            serde_json::to_string_pretty(&vec![meta]).unwrap(),
        )
        .unwrap();
        (path, thumbnail)
    }

    #[test]
    fn rename_keeps_extension_and_updates_clips_json() {
        let dir = test_dir("rename");
        let (path, thumbnail) = seed_clip(&dir);

        let renamed = rename_clip(&dir, &path, "favorite clip").unwrap();

        assert_eq!(renamed.path.file_name().unwrap(), "favorite clip.mp4");
        assert!(!path.exists());
        assert!(renamed.path.exists());
        assert_eq!(
            renamed.thumbnail.unwrap().file_name().unwrap(),
            "favorite clip.jpg"
        );
        assert!(!thumbnail.exists());

        let stored: Vec<ClipMeta> =
            serde_json::from_str(&fs::read_to_string(dir.join("clips.json")).unwrap()).unwrap();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].path, renamed.path);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn delete_removes_clip_thumbnail_and_metadata() {
        let dir = test_dir("delete");
        let (path, thumbnail) = seed_clip(&dir);

        delete_clip(&dir, &path).unwrap();

        assert!(!path.exists());
        assert!(!thumbnail.exists());
        let stored: Vec<ClipMeta> =
            serde_json::from_str(&fs::read_to_string(dir.join("clips.json")).unwrap()).unwrap();
        assert!(stored.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn rename_rejects_path_traversal_and_empty_names() {
        let dir = test_dir("sanitize");
        let (path, _) = seed_clip(&dir);

        let renamed = rename_clip(&dir, &path, "..\\..\\escape").unwrap();
        assert_eq!(renamed.path.parent().unwrap(), path.parent().unwrap());
        assert!(!renamed.path.file_name().unwrap().to_string_lossy().contains("..\\"));

        assert!(rename_clip(&dir, &renamed.path, "   ").is_err());
        assert!(rename_clip(&dir, &renamed.path, ".").is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unknown_clip_paths_cannot_be_renamed_or_deleted() {
        let dir = test_dir("unknown");
        let (path, _) = seed_clip(&dir);
        let stranger = dir.join("clips").join("stranger.mp4");
        fs::write(&stranger, b"video").unwrap();

        assert!(rename_clip(&dir, &stranger, "hijack").is_err());
        assert!(delete_clip(&dir, &stranger).is_err());
        assert!(stranger.exists());
        assert!(path.exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
