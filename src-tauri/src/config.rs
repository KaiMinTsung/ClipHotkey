use crate::error::AppError;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub const MIN_CLIP_SECONDS: u32 = 10;
pub const MAX_CLIP_SECONDS: u32 = 120;
pub const BUFFER_MARGIN_SECONDS: u32 = 15;
pub const DEFAULT_BUFFER_SECONDS: u32 = 120;
pub const DEFAULT_ACCENT: &str = "#f5c400";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    Source,
    #[serde(rename = "720p")]
    P720,
    #[serde(rename = "480p")]
    P480,
}

/// What a hotkey saves when it fires. Serialized as kebab-case so the same
/// strings can be used by the settings UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ClipMode {
    #[default]
    LocalOnly,
    Both,
    TwitchOnly,
}

impl Quality {
    pub fn as_str(&self) -> &'static str {
        match self {
            Quality::Source => "source",
            Quality::P720 => "720p",
            Quality::P480 => "480p",
        }
    }

    /// streamlink uses `best` for the highest available variant.
    pub fn streamlink_quality(&self) -> &'static str {
        match self {
            Quality::Source => "best",
            Quality::P720 => "720p",
            Quality::P480 => "480p",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Dark,
    Light,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub id: String,
    pub binding: String,
    pub seconds: u32,
    pub enabled: bool,
}

impl HotkeyConfig {
    pub fn new(id: &str, binding: &str, seconds: u32) -> Self {
        Self {
            id: id.to_string(),
            binding: binding.to_string(),
            seconds,
            enabled: true,
        }
    }
}

/// Canonical comparison form for a Tauri shortcut string. Case and modifier
/// order do not change what key combination the user has to press.
pub fn normalize_binding(binding: &str) -> String {
    let mut parts: Vec<String> = binding
        .split('+')
        .map(|part| part.trim().to_lowercase())
        .filter(|part| !part.is_empty())
        .collect();
    parts.sort();
    parts.join("+")
}

const MODIFIER_PARTS: [&str; 10] = [
    "ctrl",
    "control",
    "alt",
    "option",
    "shift",
    "super",
    "cmd",
    "command",
    "commandorcontrol",
    "meta",
];

const STRONG_MODIFIER_PARTS: [&str; 9] = [
    "ctrl",
    "control",
    "alt",
    "option",
    "super",
    "meta",
    "cmd",
    "command",
    "commandorcontrol",
];

/// A global hotkey fires while any app has focus, so a bare printable key (or
/// Shift + key) would hijack normal typing everywhere on the desktop. Allow
/// function keys on their own and anything held with Ctrl/Alt/Super; reject
/// modifier-only chords and multi-key sequences.
pub fn binding_is_safe(binding: &str) -> bool {
    let parts: Vec<String> = binding
        .split('+')
        .map(|part| part.trim().to_lowercase())
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() {
        return false;
    }
    let has_strong_modifier = parts
        .iter()
        .any(|part| STRONG_MODIFIER_PARTS.contains(&part.as_str()));
    let keys: Vec<&String> = parts
        .iter()
        .filter(|part| !MODIFIER_PARTS.contains(&part.as_str()))
        .collect();
    if keys.len() != 1 {
        return false;
    }
    let key = keys[0].as_str();
    let is_function_key = key
        .strip_prefix('f')
        .is_some_and(|number| number.parse::<u8>().is_ok_and(|n| (1..=24).contains(&n)));
    has_strong_modifier || is_function_key
}

/// Hotkeys that should be handed to the OS, plus warnings for entries that
/// were dropped. Configs may legitimately contain duplicate bindings (the UI
/// warns about them), but the OS rejects registering the same key twice, so
/// only the first enabled hotkey for a binding is kept. Unsafe bindings are
/// never handed to the OS even if they reach this layer.
pub struct RegistrationPlan {
    pub hotkeys: Vec<HotkeyConfig>,
    pub warnings: Vec<String>,
}

pub fn registration_plan(hotkeys: &[HotkeyConfig]) -> RegistrationPlan {
    let mut seen = HashSet::new();
    let mut plan = RegistrationPlan {
        hotkeys: Vec::new(),
        warnings: Vec::new(),
    };
    for hotkey in hotkeys.iter().filter(|hotkey| hotkey.enabled) {
        if !binding_is_safe(&hotkey.binding) {
            plan.warnings.push(format!(
                "Hotkey '{}' was not registered: use F1-F24 or combine the key with Ctrl, Alt, or Super.",
                hotkey.binding
            ));
            continue;
        }
        if !seen.insert(normalize_binding(&hotkey.binding)) {
            plan.warnings.push(format!(
                "Hotkey '{}' is already used by another hotkey, so it was not registered.",
                hotkey.binding
            ));
            continue;
        }
        plan.hotkeys.push(hotkey.clone());
    }
    plan
}

/// Pairs of enabled hotkey ids that would fire on the same key combination.
pub fn find_conflicts(hotkeys: &[HotkeyConfig]) -> Vec<(String, String)> {
    let enabled: Vec<&HotkeyConfig> = hotkeys.iter().filter(|hotkey| hotkey.enabled).collect();
    let mut conflicts = Vec::new();
    for (index, first) in enabled.iter().enumerate() {
        for second in enabled.iter().skip(index + 1) {
            if normalize_binding(&first.binding) == normalize_binding(&second.binding) {
                conflicts.push((first.id.clone(), second.id.clone()));
            }
        }
    }
    conflicts
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub channels: Vec<String>,
    pub active_channel: Option<String>,
    pub hotkeys: Vec<HotkeyConfig>,
    pub output_dir: PathBuf,
    pub quality: Quality,
    pub buffer_seconds: u32,
    pub theme: Theme,
    pub notifications: bool,
    pub sound: bool,
    /// Custom confirmation sound. `None` uses the bundled chime.
    #[serde(default)]
    pub clip_sound: Option<PathBuf>,
    /// Volume for the confirmation sound (0.0 - 1.0).
    #[serde(default = "default_sound_volume")]
    pub sound_volume: f32,
    #[serde(default = "default_accent")]
    pub accent: String,
    pub start_with_system: bool,
    pub minimize_to_tray: bool,
    #[serde(default)]
    pub clip_mode: ClipMode,
    pub twitch_client_id: Option<String>,
    pub streamlink_path: String,
}

fn default_accent() -> String {
    DEFAULT_ACCENT.to_string()
}

fn default_sound_volume() -> f32 {
    0.6
}

/// Keep hand-edited configs from breaking the accent tokens. Accepts
/// `#rgb`/`#rrggbb` (with or without the hash) and returns lowercase
/// `#rrggbb`; anything else falls back to the house violet.
pub fn normalize_accent(value: &str) -> Option<String> {
    let hex = value.trim().strip_prefix('#').unwrap_or(value.trim());
    if !matches!(hex.len(), 3 | 6) || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let expanded: String = if hex.len() == 3 {
        hex.chars().flat_map(|c| [c, c]).collect()
    } else {
        hex.to_string()
    };
    Some(format!("#{}", expanded.to_ascii_lowercase()))
}

impl Default for AppConfig {
    fn default() -> Self {
        let output_dir = dirs::video_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("ClipHotkey");

        Self {
            channels: Vec::new(),
            active_channel: None,
            hotkeys: vec![
                HotkeyConfig::new("clip-1", "F9", 30),
                HotkeyConfig::new("clip-2", "F10", 60),
                HotkeyConfig::new("clip-3", "Ctrl+Shift+C", 15),
            ],
            output_dir,
            quality: Quality::Source,
            buffer_seconds: DEFAULT_BUFFER_SECONDS,
            theme: Theme::Dark,
            notifications: true,
            sound: true,
            clip_sound: None,
            sound_volume: default_sound_volume(),
            accent: default_accent(),
            start_with_system: false,
            minimize_to_tray: true,
            clip_mode: ClipMode::LocalOnly,
            twitch_client_id: None,
            streamlink_path: "streamlink".to_string(),
        }
    }
}

impl AppConfig {
    pub fn load(path: &Path) -> Result<Self, AppError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let contents = std::fs::read_to_string(path)?;
        let mut value: serde_json::Value = serde_json::from_str(&contents)
            .map_err(|e| AppError::InvalidConfig(format!("config.json is malformed: {e}")))?;
        // Parse the mode separately: an unrecognized value (e.g. from a future
        // version or a hand-edited file) must not discard unrelated settings.
        let raw_mode = value
            .as_object_mut()
            .and_then(|fields| fields.remove("clip_mode"));
        let mut config: Self = serde_json::from_value(value.clone())
            .map_err(|e| AppError::InvalidConfig(format!("config.json is malformed: {e}")))?;
        config.clip_mode = raw_mode
            .as_ref()
            .and_then(|mode| serde_json::from_value::<ClipMode>(mode.clone()).ok())
            .unwrap_or_else(|| {
                // Configs written before clip modes existed only had the boolean.
                if value["create_twitch_clip"].as_bool().unwrap_or(false) {
                    ClipMode::Both
                } else {
                    ClipMode::LocalOnly
                }
            });
        // A stale or hand-edited unsafe binding must not discard unrelated
        // settings: drop it on load and let the user rebind in the UI.
        config.hotkeys.retain(|hotkey| binding_is_safe(&hotkey.binding));
        config.validate()?;
        Ok(config)
    }

    pub fn save(&self, path: &Path) -> Result<(), AppError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| AppError::Other(format!("Could not serialize settings: {e}")))?;
        std::fs::write(path, json)?;
        Ok(())
    }

    /// Validates the config and normalizes values that must satisfy a constraint.
    /// In particular, the buffer must always cover the longest enabled hotkey.
    pub fn validate(&mut self) -> Result<(), AppError> {
        for hotkey in &self.hotkeys {
            if !(MIN_CLIP_SECONDS..=MAX_CLIP_SECONDS).contains(&hotkey.seconds) {
                return Err(AppError::InvalidConfig(format!(
                    "Clip length {}s is out of range ({}-{}s)",
                    hotkey.seconds, MIN_CLIP_SECONDS, MAX_CLIP_SECONDS
                )));
            }
            if hotkey.binding.trim().is_empty() {
                return Err(AppError::InvalidConfig("A hotkey binding cannot be empty".into()));
            }
            if !binding_is_safe(&hotkey.binding) {
                return Err(AppError::InvalidConfig(format!(
                    "Hotkey '{}' is unsafe for a global shortcut. Use F1-F24 or combine the key with Ctrl, Alt, or Super.",
                    hotkey.binding
                )));
            }
        }

        let longest = self
            .hotkeys
            .iter()
            .filter(|h| h.enabled)
            .map(|h| h.seconds)
            .max()
            .unwrap_or(MIN_CLIP_SECONDS);
        let required = longest + BUFFER_MARGIN_SECONDS;
        if self.buffer_seconds < required {
            self.buffer_seconds = required;
        }

        self.accent = normalize_accent(&self.accent).unwrap_or_else(default_accent);
        if self
            .clip_sound
            .as_ref()
            .is_some_and(|path| path.as_os_str().is_empty())
        {
            self.clip_sound = None;
        }

        Ok(())
    }

    pub fn config_path(app_data_dir: &Path) -> PathBuf {
        app_data_dir.join("config.json")
    }
}

pub fn uses_local_buffer(mode: ClipMode) -> bool {
    matches!(mode, ClipMode::LocalOnly | ClipMode::Both)
}

pub fn creates_official_clip(mode: ClipMode) -> bool {
    matches!(mode, ClipMode::Both | ClipMode::TwitchOnly)
}

pub fn official_clip_failure_message(local_saved: bool, error: &str) -> String {
    if local_saved {
        format!("Official clip failed (local clip saved): {error}")
    } else {
        format!("Official clip failed: {error}")
    }
}

/// In `both` mode the local save has already played the confirmation sound, so
/// the official clip must stay silent to avoid a double chime.
pub fn should_play_official_clip_sound(local_saved: bool, sound_enabled: bool) -> bool {
    sound_enabled && !local_saved
}

/// How a config change should be applied to running capture sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferApplyPlan {
    /// Tear down every capture and start wanted channels again because a
    /// capture setting (quality, buffer depth, streamlink path, local mode)
    /// changed.
    pub restart_all: bool,
    /// Reconcile running channels with the configured list (`restart_all`
    /// implies this).
    pub sync_channels: bool,
}

/// Settings that only affect presentation, feedback, the clip target, the
/// channel list, or the output folder must not tear down live ffmpeg capture
/// sessions when they are saved.
pub fn buffer_apply_plan(old: &AppConfig, new: &AppConfig) -> BufferApplyPlan {
    let restart_all = old.quality != new.quality
        || old.buffer_seconds != new.buffer_seconds
        || old.streamlink_path != new.streamlink_path
        || (old.clip_mode == ClipMode::TwitchOnly) != (new.clip_mode == ClipMode::TwitchOnly);
    BufferApplyPlan {
        restart_all,
        sync_channels: restart_all || old.channels != new.channels,
    }
}

pub fn needs_buffer_restart(old: &AppConfig, new: &AppConfig) -> bool {
    buffer_apply_plan(old, new).restart_all
}

#[derive(Debug, Clone, Serialize)]
pub struct DependencyStatus {
    pub ffmpeg: bool,
    pub streamlink: bool,
    pub ffmpeg_path: String,
    pub streamlink_path: String,
    /// Human-readable install steps for every tool that is missing.
    pub hints: Vec<String>,
}

fn executable_exists(command: &str) -> bool {
    crate::process::command(command)
        .args(crate::process::version_args(command))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn check_dependencies(streamlink_path: &str) -> DependencyStatus {
    let ffmpeg_path = "ffmpeg".to_string();
    let status = DependencyStatus {
        ffmpeg: executable_exists(&ffmpeg_path),
        streamlink: executable_exists(streamlink_path),
        ffmpeg_path,
        streamlink_path: streamlink_path.to_string(),
        hints: Vec::new(),
    };
    // Always recompute so the helper cannot drift from the boolean fields.
    let hints = dependency_hints(&status);
    DependencyStatus { hints, ..status }
}

/// Install guidance for missing tools, in the order the user should fix them.
pub fn dependency_hints(status: &DependencyStatus) -> Vec<String> {
    let mut hints = Vec::new();
    if !status.ffmpeg {
        hints.push(
            "Install ffmpeg from https://ffmpeg.org/download.html and add it to your PATH, then restart ClipHotkey."
                .to_string(),
        );
    }
    if !status.streamlink {
        hints.push(
            "Install streamlink with 'pip install streamlink' (or your package manager) and restart ClipHotkey."
                .to_string(),
        );
    }
    hints
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn default_config_has_thirty_second_hotkey_and_120s_buffer() {
        let config = AppConfig::default();
        assert_eq!(config.hotkeys.len(), 3);
        assert_eq!(config.hotkeys[0].binding, "F9");
        assert_eq!(config.hotkeys[0].seconds, 30);
        assert_eq!(config.hotkeys[1].binding, "F10");
        assert_eq!(config.hotkeys[2].binding, "Ctrl+Shift+C");
        assert_eq!(config.buffer_seconds, 120);
    }

    #[test]
    fn config_json_round_trips() {
        let mut config = AppConfig::default();
        config.channels.push("some_channel".to_string());
        config.output_dir = PathBuf::from("C:/clips");
        config.quality = Quality::P720;
        config.theme = Theme::Light;

        let json = serde_json::to_string(&config).unwrap();
        let restored: AppConfig = serde_json::from_str(&json).unwrap();

        assert_eq!(restored.channels, vec!["some_channel".to_string()]);
        assert_eq!(restored.output_dir, PathBuf::from("C:/clips"));
        assert!(matches!(restored.quality, Quality::P720));
        assert!(matches!(restored.theme, Theme::Light));
    }

    #[test]
    fn invalid_clip_length_is_rejected() {
        let mut config = AppConfig::default();
        config.hotkeys[0].seconds = 9;
        assert!(config.validate().is_err(), "9s must be rejected");
        config.hotkeys[0].seconds = 121;
        assert!(config.validate().is_err(), "121s must be rejected");
        config.hotkeys[0].seconds = 10;
        assert!(config.validate().is_ok(), "10s must be accepted");
        config.hotkeys[0].seconds = 120;
        assert!(config.validate().is_ok(), "120s must be accepted");
    }

    #[test]
    fn buffer_is_expanded_to_cover_longest_hotkey() {
        let mut config = AppConfig::default();
        config.buffer_seconds = 30;
        config.hotkeys[0].seconds = 60;
        config.hotkeys[1].enabled = false;
        config.hotkeys[2].enabled = false;

        config.validate().unwrap();

        assert_eq!(config.buffer_seconds, 75);
    }

    #[test]
    fn identical_bindings_are_reported() {
        let hotkeys = vec![
            HotkeyConfig::new("a", "F9", 30),
            HotkeyConfig::new("b", "F10", 60),
            HotkeyConfig::new("c", "F9", 15),
        ];

        assert_eq!(find_conflicts(&hotkeys), vec![("a".into(), "c".into())]);
    }

    #[test]
    fn disabled_hotkeys_do_not_conflict() {
        let mut hotkeys = vec![
            HotkeyConfig::new("a", "F9", 30),
            HotkeyConfig::new("b", "F9", 15),
        ];
        hotkeys[1].enabled = false;

        assert!(find_conflicts(&hotkeys).is_empty());
    }

    #[test]
    fn registration_plan_keeps_the_first_of_duplicate_bindings() {
        let hotkeys = vec![
            HotkeyConfig::new("a", "F12", 30),
            HotkeyConfig::new("b", "f12", 15),
            HotkeyConfig::new("c", "F9", 60),
        ];

        let plan = registration_plan(&hotkeys);

        assert_eq!(
            plan.hotkeys
                .iter()
                .map(|h| h.id.as_str())
                .collect::<Vec<_>>(),
            vec!["a", "c"]
        );
        assert_eq!(plan.warnings.len(), 1);
        assert!(plan.warnings[0].to_lowercase().contains("f12"));
    }

    #[test]
    fn registration_plan_skips_disabled_hotkeys_without_warnings() {
        let mut hotkeys = vec![
            HotkeyConfig::new("a", "F9", 30),
            HotkeyConfig::new("b", "F9", 15),
        ];
        hotkeys[1].enabled = false;

        let plan = registration_plan(&hotkeys);

        assert_eq!(plan.hotkeys.len(), 1);
        assert!(plan.warnings.is_empty());
    }

    #[test]
    fn missing_tools_produce_actionable_install_hints() {
        let status = DependencyStatus {
            ffmpeg: false,
            streamlink: false,
            ffmpeg_path: "ffmpeg".to_string(),
            streamlink_path: "streamlink".to_string(),
            hints: Vec::new(),
        };
        let hints = dependency_hints(&status);
        assert_eq!(hints.len(), 2);
        assert!(hints[0].contains("ffmpeg.org"));
        assert!(hints[1].contains("streamlink"));

        let ready = DependencyStatus {
            ffmpeg: true,
            streamlink: true,
            ..status
        };
        assert!(dependency_hints(&ready).is_empty());
    }

    #[test]
    fn different_modifiers_do_not_conflict() {
        let hotkeys = vec![
            HotkeyConfig::new("a", "Ctrl+Shift+C", 30),
            HotkeyConfig::new("b", "Ctrl+C", 15),
            HotkeyConfig::new("c", "F9", 60),
        ];

        assert!(find_conflicts(&hotkeys).is_empty());
    }

    #[test]
    fn updating_config_persists_settings_and_keeps_buffer_valid() {
        let dir = std::env::temp_dir().join(format!(
            "cliphotkey_cfg_test_{}_{}",
            std::process::id(),
            chrono::Local::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = AppConfig::config_path(&dir);

        let mut config = AppConfig::default();
        config.notifications = false;
        config.sound = false;
        config.minimize_to_tray = false;
        config.output_dir = dir.join("clips");
        config.hotkeys[0].seconds = 60;
        config.buffer_seconds = 10;
        config.validate().unwrap();
        assert_eq!(config.buffer_seconds, 75);
        config.save(&path).unwrap();

        let loaded = AppConfig::load(&path).unwrap();
        assert!(!loaded.notifications);
        assert!(!loaded.sound);
        assert!(!loaded.minimize_to_tray);
        assert_eq!(loaded.output_dir, dir.join("clips"));
        assert_eq!(loaded.buffer_seconds, 75);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn theme_only_settings_do_not_restart_buffers() {
        let old = AppConfig::default();
        let mut new = old.clone();
        new.theme = Theme::Light;
        new.notifications = false;
        new.sound = false;
        assert!(!needs_buffer_restart(&old, &new));
    }

    #[test]
    fn capture_setting_changes_restart_buffers() {
        let old = AppConfig::default();
        let mut new = old.clone();
        new.quality = Quality::P720;
        assert!(needs_buffer_restart(&old, &new));

        let mut new = old.clone();
        new.buffer_seconds = old.buffer_seconds + 30;
        assert!(needs_buffer_restart(&old, &new));
    }

    #[test]
    fn selecting_active_channel_or_changing_output_dir_keeps_buffers_running() {
        let old = AppConfig::default();
        let mut new = old.clone();
        new.active_channel = Some("someone".to_string());
        let plan = buffer_apply_plan(&old, &new);
        assert!(!plan.restart_all);
        assert!(!plan.sync_channels);

        let mut new = old.clone();
        new.output_dir = old.output_dir.join("other");
        let plan = buffer_apply_plan(&old, &new);
        assert!(!plan.restart_all);
        assert!(!plan.sync_channels);
    }

    #[test]
    fn channel_list_changes_sync_without_restarting_live_buffers() {
        let old = AppConfig::default();
        let mut new = old.clone();
        new.channels.push("someone".to_string());
        let plan = buffer_apply_plan(&old, &new);
        assert!(!plan.restart_all);
        assert!(plan.sync_channels);
    }

    #[test]
    fn single_key_global_hotkeys_are_rejected() {
        for safe in [
            "F9",
            "f24",
            "Ctrl+Shift+C",
            "Alt+Q",
            "Super+K",
            "Ctrl+Alt+K",
        ] {
            assert!(binding_is_safe(safe), "{safe} should be safe");
        }
        for unsafe_binding in [
            "",
            "K",
            "Shift+K",
            "Ctrl",
            "Ctrl+Shift",
            "Ctrl+Shift+K+J",
            "Space",
        ] {
            assert!(
                !binding_is_safe(unsafe_binding),
                "{unsafe_binding} should be unsafe"
            );
        }
    }

    #[test]
    fn validate_rejects_unsafe_hotkey_binding() {
        let mut config = AppConfig::default();
        config.hotkeys[0].binding = "K".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn loading_config_drops_unsafe_bindings_and_keeps_safe_ones() {
        let dir = temp_config_dir();
        let path = AppConfig::config_path(&dir);
        let mut config = AppConfig::default();
        config.hotkeys = vec![
            HotkeyConfig::new("unsafe", "K", 30),
            HotkeyConfig::new("safe", "Ctrl+Shift+C", 15),
        ];
        config.save(&path).unwrap();

        let loaded = AppConfig::load(&path).unwrap();
        assert_eq!(loaded.hotkeys.len(), 1);
        assert_eq!(loaded.hotkeys[0].id, "safe");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn official_clip_sound_is_silent_when_local_save_already_played() {
        assert!(!should_play_official_clip_sound(true, true));
        assert!(!should_play_official_clip_sound(true, false));
        assert!(should_play_official_clip_sound(false, true));
        assert!(!should_play_official_clip_sound(false, false));
    }

    #[test]
    fn binding_comparison_ignores_case_and_modifier_order() {
        let hotkeys = vec![
            HotkeyConfig::new("a", "Ctrl+Shift+C", 30),
            HotkeyConfig::new("b", "shift+ctrl+c", 15),
        ];

        assert_eq!(find_conflicts(&hotkeys), vec![("a".into(), "b".into())]);
    }

    fn temp_config_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cliphotkey_mode_test_{}_{}",
            std::process::id(),
            chrono::Local::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn default_clip_mode_is_local_only() {
        assert_eq!(AppConfig::default().clip_mode, ClipMode::LocalOnly);
    }

    #[test]
    fn legacy_create_twitch_clip_true_migrates_to_both() {
        let dir = temp_config_dir();
        let path = AppConfig::config_path(&dir);
        let json = serde_json::to_string(&AppConfig::default()).unwrap();
        let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
        value.as_object_mut().unwrap().remove("clip_mode");
        value["create_twitch_clip"] = serde_json::json!(true);
        std::fs::write(&path, value.to_string()).unwrap();

        assert_eq!(AppConfig::load(&path).unwrap().clip_mode, ClipMode::Both);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn legacy_create_twitch_clip_false_migrates_to_local_only() {
        let dir = temp_config_dir();
        let path = AppConfig::config_path(&dir);
        let json = serde_json::to_string(&AppConfig::default()).unwrap();
        let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
        value.as_object_mut().unwrap().remove("clip_mode");
        value["create_twitch_clip"] = serde_json::json!(false);
        std::fs::write(&path, value.to_string()).unwrap();

        assert_eq!(AppConfig::load(&path).unwrap().clip_mode, ClipMode::LocalOnly);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn saved_config_uses_clip_mode_without_legacy_flag() {
        let dir = temp_config_dir();
        let path = AppConfig::config_path(&dir);
        let mut config = AppConfig::default();
        config.clip_mode = ClipMode::Both;
        config.save(&path).unwrap();

        let value: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(value["clip_mode"], serde_json::json!("both"));
        assert!(value.get("create_twitch_clip").is_none());
        assert_eq!(AppConfig::load(&path).unwrap().clip_mode, ClipMode::Both);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn clip_mode_restart_buffers_only_when_buffering_changes() {
        let old = AppConfig::default();

        let mut twitch_only = old.clone();
        twitch_only.clip_mode = ClipMode::TwitchOnly;
        assert!(needs_buffer_restart(&old, &twitch_only));
        assert!(needs_buffer_restart(&twitch_only, &old));

        let mut both = old.clone();
        both.clip_mode = ClipMode::Both;
        assert!(!needs_buffer_restart(&old, &both));

        let mut twitch_to_both = twitch_only.clone();
        twitch_to_both.clip_mode = ClipMode::Both;
        assert!(needs_buffer_restart(&twitch_only, &twitch_to_both));
    }

    #[test]
    fn invalid_clip_mode_preserves_the_rest_of_the_config() {
        let dir = temp_config_dir();
        let path = AppConfig::config_path(&dir);
        let json = serde_json::to_string(&AppConfig::default()).unwrap();
        let mut value: serde_json::Value = serde_json::from_str(&json).unwrap();
        value["clip_mode"] = serde_json::json!("local_only");
        value["active_channel"] = serde_json::json!("kept_channel");
        std::fs::write(&path, value.to_string()).unwrap();

        let loaded = AppConfig::load(&path).unwrap();
        assert_eq!(loaded.clip_mode, ClipMode::LocalOnly);
        assert_eq!(loaded.active_channel.as_deref(), Some("kept_channel"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn mode_predicates_describe_local_and_official_saves() {
        assert!(uses_local_buffer(ClipMode::LocalOnly));
        assert!(uses_local_buffer(ClipMode::Both));
        assert!(!uses_local_buffer(ClipMode::TwitchOnly));

        assert!(!creates_official_clip(ClipMode::LocalOnly));
        assert!(creates_official_clip(ClipMode::Both));
        assert!(creates_official_clip(ClipMode::TwitchOnly));
    }

    #[test]
    fn official_clip_failure_mentions_local_save_only_when_applicable() {
        assert_eq!(
            official_clip_failure_message(true, "boom"),
            "Official clip failed (local clip saved): boom"
        );
        assert_eq!(
            official_clip_failure_message(false, "boom"),
            "Official clip failed: boom"
        );
    }
}
