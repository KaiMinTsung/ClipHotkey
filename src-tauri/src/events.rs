use crate::clip::ClipMeta;
use serde::Serialize;
use tauri::{AppHandle, Emitter};

pub const EVENT_NAME: &str = "cliphotkey://event";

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

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "payload")]
pub enum AppEvent {
    #[serde(rename = "channel-status")]
    ChannelStatus(ChannelStatus),
    #[serde(rename = "buffer-status")]
    BufferStatus(ChannelStatus),
    #[serde(rename = "clip-saved")]
    ClipSaved(ClipMeta),
    #[serde(rename = "error")]
    Error(String),
}

pub fn emit(app: &AppHandle, event: AppEvent) {
    let _ = app.emit(EVENT_NAME, event);
}
