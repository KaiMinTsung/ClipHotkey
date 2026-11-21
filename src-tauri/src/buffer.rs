use chrono::{DateTime, Duration, Local};
use crate::config::{uses_local_buffer, AppConfig};
use serde::Serialize;
use std::path::PathBuf;
use std::time::Duration as StdDuration;

/// Serializable status shared by emitted events, commands and the UI. It lives
/// here, outside the Tauri-gated code, so reconnect/pause behaviour is testable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChannelStatusState {
    Offline,
    Connecting,
    Buffering,
    Reconnecting,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChannelStatus {
    pub channel: String,
    pub state: ChannelStatusState,
    pub buffered_seconds: u32,
    pub message: Option<String>,
}

/// Why the capture loop stopped polling an ffmpeg process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureOutcome {
    Running,
    Exited,
    Paused,
    Cancelled,
}

pub fn capture_outcome(cancelled: bool, paused: bool, child_running: bool) -> CaptureOutcome {
    if cancelled {
        CaptureOutcome::Cancelled
    } else if paused {
        CaptureOutcome::Paused
    } else if child_running {
        CaptureOutcome::Running
    } else {
        CaptureOutcome::Exited
    }
}

/// Timestamp used for buffer segment and saved clip filenames. `%M` is the
/// minute; `%m` would be the month and makes buffered time unparseable.
pub const TIMESTAMP_FORMAT: &str = "%Y-%m-%d_%H-%M-%S";

/// Status to publish when a capture attempt ends. A real ffmpeg exit means the
/// stream dropped; a pause or shutdown must not be reported as a stream drop.
pub fn status_after_capture_outcome(
    channel: &str,
    outcome: CaptureOutcome,
    buffered_seconds: Option<u32>,
) -> ChannelStatus {
    let (state, message) = match outcome {
        CaptureOutcome::Exited => (
            ChannelStatusState::Reconnecting,
            Some("Stream ended; reconnecting".to_string()),
        ),
        CaptureOutcome::Paused => (
            ChannelStatusState::Connecting,
            Some("Buffering paused".to_string()),
        ),
        CaptureOutcome::Cancelled | CaptureOutcome::Running => (ChannelStatusState::Offline, None),
    };
    ChannelStatus {
        channel: channel.to_string(),
        state,
        // Segments from a dead capture session must never be clipped.
        buffered_seconds: if outcome == CaptureOutcome::Exited {
            0
        } else {
            buffered_seconds.unwrap_or(0)
        },
        message,
    }
}

/// Only a live capture may be clipped. Offline, paused, reconnecting and error
/// states all fail with `NoActiveBuffer` instead of saving a stale clip.
pub fn can_clip(status: Option<&ChannelStatus>) -> bool {
    status
        .map(|status| status.state == ChannelStatusState::Buffering)
        .unwrap_or(false)
}

#[cfg(not(test))]
use chrono::{NaiveDateTime, TimeZone};
#[cfg(not(test))]
use std::path::Path;

#[cfg(not(test))]
use crate::clip::{save_clip, ClipMeta};
#[cfg(not(test))]
use crate::config::Quality;
#[cfg(not(test))]
use crate::error::AppError;
#[cfg(not(test))]
use crate::events::{emit, AppEvent};
#[cfg(not(test))]
use crate::stream::resolve_stream_url;
#[cfg(not(test))]
use std::collections::HashMap;
#[cfg(not(test))]
use std::process::{Child, Stdio};
#[cfg(not(test))]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(not(test))]
use std::sync::{Arc, Mutex};
#[cfg(not(test))]
use std::thread::{self, JoinHandle};
#[cfg(not(test))]
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone)]
pub struct Segment {
    pub path: PathBuf,
    pub start: DateTime<Local>,
}

pub struct RetryPolicy;

impl RetryPolicy {
    pub fn next_delay(attempt: u32) -> StdDuration {
        let seconds = 2_u64.pow(attempt.min(5)).min(30);
        StdDuration::from_secs(seconds)
    }
}

pub fn sanitize_channel(channel: &str) -> String {
    let cleaned: String = channel
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "channel".to_string()
    } else {
        cleaned
    }
}

pub fn clip_filename(channel: &str, now: DateTime<Local>) -> String {
    format!(
        "{}_{}.mp4",
        sanitize_channel(channel),
        now.format(TIMESTAMP_FORMAT)
    )
}

/// Channels whose capture should be running. Twitch-only mode does not use a
/// local buffer, so none of the configured channels are started.
pub fn wanted_channels(config: &AppConfig) -> Vec<String> {
    if uses_local_buffer(config.clip_mode) {
        config.channels.clone()
    } else {
        Vec::new()
    }
}

pub fn prune_segments(
    segments: &mut Vec<Segment>,
    keep_seconds: u32,
    now: DateTime<Local>,
) -> Vec<PathBuf> {
    let cutoff = now - Duration::seconds(keep_seconds as i64);
    let (kept, removed): (Vec<Segment>, Vec<Segment>) =
        segments.drain(..).partition(|segment| segment.start >= cutoff);
    *segments = kept;
    removed
        .into_iter()
        .map(|segment| {
            let _ = std::fs::remove_file(&segment.path);
            segment.path
        })
        .collect()
}

pub fn select_segments(segments: &[Segment], seconds: u32, now: DateTime<Local>) -> Vec<PathBuf> {
    if segments.is_empty() {
        return Vec::new();
    }

    let mut sorted: Vec<&Segment> = segments.iter().collect();
    sorted.sort_by_key(|segment| segment.start);

    let cutoff = now - Duration::seconds(seconds as i64);
    let mut selected: Vec<PathBuf> = sorted
        .iter()
        .filter(|segment| segment.start >= cutoff)
        .map(|segment| segment.path.clone())
        .collect();

    if selected.is_empty() {
        return selected;
    }

    if let Some(leading) = sorted.iter().rev().find(|segment| segment.start < cutoff) {
        selected.insert(0, leading.path.clone());
    }

    selected
}

#[cfg(not(test))]
fn scan_segments(dir: &Path) -> Vec<Segment> {
    let mut segments = Vec::new();
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return segments,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("mp4") {
            continue;
        }
        let stem = match path.file_stem().and_then(|name| name.to_str()) {
            Some(stem) => stem,
            None => continue,
        };
        if let Ok(naive) = NaiveDateTime::parse_from_str(stem, TIMESTAMP_FORMAT) {
            if let Some(start) = Local.from_local_datetime(&naive).single() {
                segments.push(Segment { path, start });
            }
        }
    }

    segments.sort_by_key(|segment| segment.start);
    segments
}

#[cfg(not(test))]
struct ChannelRuntime {
    cancel: Arc<AtomicBool>,
    child: Arc<Mutex<Option<Child>>>,
    _task: JoinHandle<()>,
}

#[cfg(not(test))]
pub struct BufferManager {
    app: AppHandle,
    app_data_dir: PathBuf,
    output_dir: PathBuf,
    quality: Quality,
    streamlink_path: String,
    buffer_seconds: u32,
    paused: Arc<AtomicBool>,
    channels: HashMap<String, ChannelRuntime>,
    statuses: Arc<Mutex<HashMap<String, ChannelStatus>>>,
}

#[cfg(not(test))]
impl BufferManager {
    pub fn new(app: AppHandle, app_data_dir: PathBuf, config: &AppConfig) -> Self {
        Self {
            app,
            app_data_dir,
            output_dir: config.output_dir.clone(),
            quality: config.quality,
            streamlink_path: config.streamlink_path.clone(),
            buffer_seconds: config.buffer_seconds,
            paused: Arc::new(AtomicBool::new(false)),
            channels: HashMap::new(),
            statuses: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn apply_config(&mut self, config: &AppConfig) {
        self.output_dir = config.output_dir.clone();
        self.quality = config.quality;
        self.streamlink_path = config.streamlink_path.clone();
        self.buffer_seconds = config.buffer_seconds;
    }

    pub fn record_status(&self, status: ChannelStatus) {
        if let Ok(mut statuses) = self.statuses.lock() {
            statuses.insert(status.channel.clone(), status);
        }
    }

    pub fn statuses(&self) -> HashMap<String, ChannelStatus> {
        self.statuses
            .lock()
            .map(|statuses| statuses.clone())
            .unwrap_or_default()
    }

    fn set_status(&self, channel: &str, status: ChannelStatus) {
        if let Ok(mut statuses) = self.statuses.lock() {
            statuses.insert(channel.to_string(), status.clone());
        }
        emit(&self.app, AppEvent::BufferStatus(status));
    }

    fn status(&self, channel: &str) -> Option<ChannelStatus> {
        self.statuses
            .lock()
            .ok()
            .and_then(|statuses| statuses.get(channel).cloned())
    }

    pub fn sync_channels(&mut self, config: &AppConfig) {
        let wanted = wanted_channels(config);
        let existing: Vec<String> = self.channels.keys().cloned().collect();
        for channel in existing {
            if !wanted.contains(&channel) {
                self.stop_channel(&channel);
            }
        }
        for channel in wanted {
            if !self.channels.contains_key(&channel) {
                self.start_channel(&channel);
            }
        }
    }

    pub fn start_channel(&mut self, channel: &str) {
        if self.channels.contains_key(channel) {
            return;
        }

        let segment_dir = self
            .app_data_dir
            .join("buffers")
            .join(sanitize_channel(channel));
        let _ = std::fs::remove_dir_all(&segment_dir);
        if let Err(error) = std::fs::create_dir_all(&segment_dir) {
            self.set_status(
                channel,
                ChannelStatus {
                    channel: channel.to_string(),
                    state: ChannelStatusState::Error,
                    buffered_seconds: 0,
                    message: Some(format!("Could not create buffer folder: {error}")),
                },
            );
            return;
        }

        let cancel = Arc::new(AtomicBool::new(false));
        let child: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
        let paused = self.paused.clone();
        let app = self.app.clone();
        let thread_channel = channel.to_string();
        let quality = self.quality;
        let streamlink_path = self.streamlink_path.clone();
        let keep_seconds = self.buffer_seconds;
        let app_data_dir = self.app_data_dir.clone();
        let thread_cancel = cancel.clone();
        let thread_child = child.clone();

        let task = thread::spawn(move || {
            buffer_loop(
                app,
                app_data_dir,
                thread_channel,
                segment_dir,
                quality,
                streamlink_path,
                keep_seconds,
                paused,
                thread_cancel,
                thread_child,
            );
        });

        self.channels.insert(
            channel.to_string(),
            ChannelRuntime {
                cancel,
                child,
                _task: task,
            },
        );
        self.set_status(
            channel,
            ChannelStatus {
                channel: channel.to_string(),
                state: ChannelStatusState::Connecting,
                buffered_seconds: 0,
                message: None,
            },
        );
    }

    pub fn stop_channel(&mut self, channel: &str) {
        if let Some(runtime) = self.channels.remove(channel) {
            runtime.cancel.store(true, Ordering::Relaxed);
            if let Ok(mut guard) = runtime.child.lock() {
                if let Some(child) = guard.as_mut() {
                    let _ = child.kill();
                }
            }
        }
        let status = ChannelStatus {
            channel: channel.to_string(),
            state: ChannelStatusState::Offline,
            buffered_seconds: 0,
            message: None,
        };
        if let Ok(mut statuses) = self.statuses.lock() {
            statuses.insert(channel.to_string(), status.clone());
        }
        emit(&self.app, AppEvent::ChannelStatus(status));
    }

    pub fn stop_all(&mut self) {
        let channels: Vec<String> = self.channels.keys().cloned().collect();
        for channel in channels {
            self.stop_channel(&channel);
        }
    }

    pub fn pause_all(&mut self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
        for runtime in self.channels.values() {
            if paused {
                if let Ok(mut guard) = runtime.child.lock() {
                    if let Some(child) = guard.as_mut() {
                        let _ = child.kill();
                    }
                }
            }
        }
        if let Ok(mut statuses) = self.statuses.lock() {
            for status in statuses.values_mut() {
                if paused {
                    if status.state != ChannelStatusState::Offline {
                        status.state = ChannelStatusState::Connecting;
                        status.message = Some("Buffering paused".to_string());
                    }
                } else if status.message.as_deref() == Some("Buffering paused") {
                    status.message = None;
                }
                emit(&self.app, AppEvent::BufferStatus(status.clone()));
            }
        }
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    pub fn clip_last(&self, channel: &str, seconds: u32) -> Result<ClipMeta, AppError> {
        if !can_clip(self.status(channel).as_ref()) {
            return Err(AppError::NoActiveBuffer);
        }

        let segment_dir = self
            .app_data_dir
            .join("buffers")
            .join(sanitize_channel(channel));
        let segments = scan_segments(&segment_dir);
        let selected = select_segments(&segments, seconds, Local::now());
        if selected.is_empty() {
            return Err(AppError::Other(
                "The buffer is empty. Wait a few seconds after the stream goes live.".to_string(),
            ));
        }

        save_clip(
            &selected,
            &self.output_dir,
            channel,
            seconds,
            &self.app_data_dir,
        )
    }
}

#[cfg(not(test))]
#[allow(clippy::too_many_arguments)]
fn buffer_loop(
    app: AppHandle,
    app_data_dir: PathBuf,
    channel: String,
    segment_dir: PathBuf,
    quality: Quality,
    streamlink_path: String,
    keep_seconds: u32,
    paused: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    child_handle: Arc<Mutex<Option<Child>>>,
) {
    let mut attempt = 0_u32;
    // A pause keeps the existing segments so the user can still clip the last
    // seconds; a fresh session or a real stream drop starts a clean buffer.
    let mut resuming_from_pause = false;

    while !cancel.load(Ordering::Relaxed) {
        if paused.load(Ordering::Relaxed) {
            thread::sleep(StdDuration::from_millis(500));
            continue;
        }

        publish_status(
            &app,
            &channel,
            ChannelStatusState::Connecting,
            0,
            None,
            &app_data_dir,
        );

        match resolve_stream_url(&channel, quality, &streamlink_path) {
            Ok(url) => {
                if !resuming_from_pause {
                    let _ = std::fs::remove_dir_all(&segment_dir);
                }
                resuming_from_pause = false;
                if std::fs::create_dir_all(&segment_dir).is_err() {
                    publish_status(
                        &app,
                        &channel,
                        ChannelStatusState::Error,
                        0,
                        Some("Could not create the buffer folder".to_string()),
                        &app_data_dir,
                    );
                    thread::sleep(RetryPolicy::next_delay(attempt));
                    attempt += 1;
                    continue;
                }

                let pattern = segment_dir.join(format!("{TIMESTAMP_FORMAT}.mp4"));
                let pattern = pattern.to_string_lossy().to_string();
                let mut child_command = crate::process::command("ffmpeg");
                child_command
                    .args([
                        "-hide_banner",
                        "-loglevel",
                        "error",
                        "-y",
                        "-i",
                        &url,
                        "-c",
                        "copy",
                        "-f",
                        "segment",
                        "-segment_time",
                        "2",
                        "-segment_format",
                        "mp4",
                        "-reset_timestamps",
                        "1",
                        "-strftime",
                        "1",
                        &pattern,
                    ])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());

                match child_command.spawn() {
                    Ok(child) => {
                        if let Ok(mut guard) = child_handle.lock() {
                            *guard = Some(child);
                        }
                        publish_status(
                            &app,
                            &channel,
                            ChannelStatusState::Buffering,
                            0,
                            None,
                            &app_data_dir,
                        );
                    }
                    Err(error) => {
                        publish_status(
                            &app,
                            &channel,
                            ChannelStatusState::Error,
                            0,
                            Some(format!(
                                "ffmpeg was not found. Install it from https://ffmpeg.org: {error}"
                            )),
                            &app_data_dir,
                        );
                        thread::sleep(StdDuration::from_secs(30));
                        continue;
                    }
                }

                let mut last_buffered = 0_u32;
                let exit_outcome = loop {
                    let running = child_handle
                        .lock()
                        .ok()
                        .and_then(|mut guard| {
                            guard
                                .as_mut()
                                .map(|child| child.try_wait().ok().flatten().is_none())
                        })
                        .unwrap_or(false);
                    let outcome = capture_outcome(
                        cancel.load(Ordering::Relaxed),
                        paused.load(Ordering::Relaxed),
                        running,
                    );
                    if outcome != CaptureOutcome::Running {
                        break outcome;
                    }

                    let mut segments = scan_segments(&segment_dir);
                    last_buffered = segments
                        .first()
                        .map(|segment| (Local::now() - segment.start).num_seconds().max(0) as u32)
                        .unwrap_or(0);
                    publish_status(
                        &app,
                        &channel,
                        ChannelStatusState::Buffering,
                        last_buffered,
                        None,
                        &app_data_dir,
                    );
                    let _ = prune_segments(&mut segments, keep_seconds, Local::now());

                    thread::sleep(StdDuration::from_secs(1));
                };

                if let Ok(mut guard) = child_handle.lock() {
                    if let Some(child) = guard.as_mut() {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                    *guard = None;
                }

                match exit_outcome {
                    CaptureOutcome::Exited => {
                        publish_status_struct(
                            &app,
                            status_after_capture_outcome(
                                &channel,
                                CaptureOutcome::Exited,
                                None,
                            ),
                        );
                        // Segments from the dead session are no longer usable.
                        let _ = std::fs::remove_dir_all(&segment_dir);
                        let _ = std::fs::create_dir_all(&segment_dir);
                        thread::sleep(RetryPolicy::next_delay(attempt));
                        attempt += 1;
                    }
                    CaptureOutcome::Paused => {
                        publish_status_struct(
                            &app,
                            status_after_capture_outcome(
                                &channel,
                                CaptureOutcome::Paused,
                                Some(last_buffered),
                            ),
                        );
                        resuming_from_pause = true;
                    }
                    CaptureOutcome::Cancelled => {
                        publish_status(
                            &app,
                            &channel,
                            ChannelStatusState::Offline,
                            0,
                            None,
                            &app_data_dir,
                        );
                        break;
                    }
                    CaptureOutcome::Running => unreachable!(),
                }
            }
            Err(AppError::StreamOffline(_)) => {
                publish_status(
                    &app,
                    &channel,
                    ChannelStatusState::Offline,
                    0,
                    Some("Channel is offline".to_string()),
                    &app_data_dir,
                );
                thread::sleep(StdDuration::from_secs(30));
            }
            Err(error) => {
                publish_status(
                    &app,
                    &channel,
                    ChannelStatusState::Error,
                    0,
                    Some(error.to_string()),
                    &app_data_dir,
                );
                thread::sleep(StdDuration::from_secs(30));
            }
        }
    }
}

#[cfg(not(test))]
fn publish_status(
    app: &AppHandle,
    channel: &str,
    state: ChannelStatusState,
    buffered_seconds: u32,
    message: Option<String>,
    _app_data_dir: &Path,
) {
    publish_status_struct(
        app,
        ChannelStatus {
            channel: channel.to_string(),
            state,
            buffered_seconds,
            message,
        },
    );
}

#[cfg(not(test))]
fn publish_status_struct(app: &AppHandle, status: ChannelStatus) {
    if let Some(app_state) = app.try_state::<crate::AppState>() {
        if let Ok(buffers) = app_state.buffers.lock() {
            buffers.record_status(status.clone());
        }
    }
    emit(app, AppEvent::BufferStatus(status));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ClipMode;
    use chrono::{Duration, Local, TimeZone};

    fn at(hour: u32, minute: u32, second: u32) -> DateTime<Local> {
        Local
            .with_ymd_and_hms(2026, 11, 20, hour, minute, second)
            .single()
            .unwrap()
    }

    fn segments(count: usize, max_age_seconds: i64, now: DateTime<Local>) -> Vec<Segment> {
        (0..count)
            .map(|i| Segment {
                path: PathBuf::from(format!("seg{i}.mp4")),
                start: now - Duration::seconds(max_age_seconds - 2 * i as i64),
            })
            .collect()
    }

    #[test]
    fn select_segments_returns_newest_segments_covering_requested_seconds() {
        let now = at(21, 30, 5);
        let all = segments(10, 20, now);

        let selected = select_segments(&all, 10, now);

        assert_eq!(selected.len(), 6);
        assert_eq!(selected[0], PathBuf::from("seg4.mp4"));
        assert_eq!(selected[5], PathBuf::from("seg9.mp4"));
    }

    #[test]
    fn prune_segments_keeps_longest_hotkey_plus_margin() {
        let now = at(21, 30, 5);
        let mut all = segments(50, 100, now);

        let removed = prune_segments(&mut all, 75, now);

        assert_eq!(removed.len(), 13);
        assert_eq!(all.len(), 37);
        assert_eq!(all[0].path, PathBuf::from("seg13.mp4"));
    }

    #[test]
    fn clip_filename_uses_channel_date_time_mp4() {
        let now = Local::now();
        let timestamp = now.format(TIMESTAMP_FORMAT);

        assert_eq!(clip_filename("foo", now), format!("foo_{timestamp}.mp4"));
        assert_eq!(
            clip_filename("Some/Channel", now),
            format!("some_channel_{timestamp}.mp4")
        );
    }

    #[test]
    fn filename_timestamp_uses_minutes_not_month() {
        let now = at(13, 18, 53);

        assert_eq!(
            clip_filename("foo", now),
            "foo_2026-11-20_13-18-53.mp4".to_string()
        );
    }

    #[test]
    fn segment_filenames_parse_with_minutes() {
        let name = at(13, 18, 50).format(TIMESTAMP_FORMAT).to_string();

        let parsed = chrono::NaiveDateTime::parse_from_str(&name, TIMESTAMP_FORMAT)
            .expect("segment names must be parseable by scan_segments");

        assert_eq!(parsed.format(TIMESTAMP_FORMAT).to_string(), name);
    }

    #[test]
    fn retry_backoff_is_capped_at_30_seconds() {
        assert_eq!(RetryPolicy::next_delay(0), StdDuration::from_secs(1));
        assert_eq!(RetryPolicy::next_delay(3), StdDuration::from_secs(8));
        assert_eq!(RetryPolicy::next_delay(99), StdDuration::from_secs(30));
    }

    #[test]
    fn ffmpeg_exit_while_live_sets_reconnecting_status() {
        let status = status_after_capture_outcome("foo", CaptureOutcome::Exited, Some(40));

        assert_eq!(status.channel, "foo");
        assert_eq!(status.state, ChannelStatusState::Reconnecting);
        assert_eq!(status.buffered_seconds, 0);
    }

    #[test]
    fn pause_is_not_reported_as_a_stream_drop() {
        let status = status_after_capture_outcome("foo", CaptureOutcome::Paused, Some(40));

        assert_eq!(status.state, ChannelStatusState::Connecting);
        assert_eq!(status.message.as_deref(), Some("Buffering paused"));
    }

    #[test]
    fn capture_outcome_prefers_cancel_then_pause() {
        assert_eq!(capture_outcome(true, true, true), CaptureOutcome::Cancelled);
        assert_eq!(capture_outcome(false, true, true), CaptureOutcome::Paused);
        assert_eq!(capture_outcome(false, false, true), CaptureOutcome::Running);
        assert_eq!(capture_outcome(false, false, false), CaptureOutcome::Exited);
    }

    #[test]
    fn clip_last_with_offline_active_channel_returns_no_active_buffer() {
        let offline = ChannelStatus {
            channel: "foo".to_string(),
            state: ChannelStatusState::Offline,
            buffered_seconds: 0,
            message: None,
        };
        assert!(!can_clip(None), "a missing status must not be clipped");
        assert!(
            !can_clip(Some(&offline)),
            "an offline channel must not be clipped"
        );

        let buffering = ChannelStatus {
            state: ChannelStatusState::Buffering,
            ..offline
        };
        assert!(can_clip(Some(&buffering)));
    }

    #[test]
    fn twitch_only_mode_wants_no_buffered_channels() {
        let mut config = AppConfig::default();
        config.channels = vec!["alpha".to_string(), "beta".to_string()];
        config.clip_mode = ClipMode::TwitchOnly;
        assert!(wanted_channels(&config).is_empty());
    }

    #[test]
    fn local_modes_want_every_configured_channel() {
        let mut config = AppConfig::default();
        config.channels = vec!["alpha".to_string(), "beta".to_string()];
        let expected = config.channels.clone();

        assert_eq!(wanted_channels(&config), expected);
        config.clip_mode = ClipMode::Both;
        assert_eq!(wanted_channels(&config), expected);
    }
}
