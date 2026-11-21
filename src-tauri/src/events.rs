use crate::clip::ClipMeta;
use serde::Serialize;
use tauri::{AppHandle, Emitter};

pub use crate::buffer::{ChannelStatus, ChannelStatusState};

pub const EVENT_NAME: &str = "cliphotkey://event";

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
    #[serde(rename = "info")]
    Info(String),
    #[serde(rename = "open-settings")]
    OpenSettings,
    #[serde(rename = "twitch-login")]
    TwitchLogin(TwitchLoginResult),
}

#[derive(Debug, Clone, Serialize)]
pub struct TwitchLoginResult {
    pub success: bool,
    pub message: String,
}

pub fn emit(app: &AppHandle, event: AppEvent) {
    let _ = app.emit(EVENT_NAME, event);
}
