use crate::config::Quality;
use crate::error::AppError;
use std::process::Command;

/// Resolve a Twitch stream's direct HLS URL with streamlink.
/// A successful resolution also means the channel is currently live.
pub fn resolve_stream_url(
    channel: &str,
    quality: Quality,
    streamlink_path: &str,
) -> Result<String, AppError> {
    let twitch_url = format!("https://www.twitch.tv/{channel}");
    let output = Command::new(streamlink_path)
        .args(["--stream-url", &twitch_url, quality.streamlink_quality()])
        .output()
        .map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                AppError::Dependency(
                    "streamlink was not found. Install it with `pip install streamlink` and restart ClipHotkey."
                        .to_string(),
                )
            } else {
                AppError::Other(format!("Could not start streamlink: {error}"))
            }
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let combined = format!("{stderr}\n{stdout}").to_lowercase();
        if combined.contains("no streams found") || combined.contains("is offline") {
            return Err(AppError::StreamOffline(channel.to_string()));
        }
        return Err(AppError::Other(format!(
            "streamlink could not resolve {channel}: {}",
            stderr.trim()
        )));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let url = stdout
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("http"))
        .ok_or_else(|| AppError::Other(format!("streamlink returned no URL for {channel}")))?;

    Ok(url.to_string())
}
