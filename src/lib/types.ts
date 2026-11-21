export type Quality = "source" | "720p" | "480p";
export type Theme = "dark" | "light";
export type ClipMode = "local-only" | "both" | "twitch-only";

export interface HotkeyConfig {
  id: string;
  binding: string;
  seconds: number;
  enabled: boolean;
}

export interface AppConfig {
  channels: string[];
  active_channel: string | null;
  hotkeys: HotkeyConfig[];
  output_dir: string;
  quality: Quality;
  buffer_seconds: number;
  theme: Theme;
  notifications: boolean;
  sound: boolean;
  start_with_system: boolean;
  minimize_to_tray: boolean;
  clip_mode: ClipMode;
  twitch_client_id: string | null;
  streamlink_path: string;
}

export interface DependencyStatus {
  ffmpeg: boolean;
  streamlink: boolean;
  ffmpeg_path: string;
  streamlink_path: string;
}

export type ChannelStatusState =
  | "offline"
  | "connecting"
  | "buffering"
  | "reconnecting"
  | "error";

export interface ChannelStatus {
  channel: string;
  state: ChannelStatusState;
  buffered_seconds: number;
  message?: string;
}

export interface ClipMeta {
  path: string;
  thumbnail: string | null;
  channel: string;
  seconds: number;
  created_at: string;
}

export type AppEvent =
  | { type: "channel-status"; payload: ChannelStatus }
  | { type: "buffer-status"; payload: ChannelStatus }
  | { type: "clip-saved"; payload: ClipMeta }
  | { type: "error"; payload: string };

export interface TwitchStatus {
  logged_in: boolean;
  client_id_configured: boolean;
}
