export type ChannelState =
  | "offline"
  | "connecting"
  | "buffering"
  | "reconnecting"
  | "error";

export interface ChannelStatus {
  channel: string;
  state: ChannelState;
  buffered_seconds: number;
  message: string | null;
}

export interface HotkeyConfig {
  id: string;
  binding: string;
  seconds: number;
  enabled: boolean;
}

export type Quality = "source" | "720p" | "480p";
export type Theme = "dark" | "light";
export type ClipMode = "local-only" | "both" | "twitch-only";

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
  clip_sound: string | null;
  sound_volume: number;
  accent: string;
  start_with_system: boolean;
  minimize_to_tray: boolean;
  clip_mode: ClipMode;
  twitch_client_id: string | null;
  streamlink_path: string;
}

export interface ClipMeta {
  path: string;
  thumbnail: string | null;
  channel: string;
  seconds: number;
  created_at: string;
}

export function clipName(clip: ClipMeta): string {
  const file = clip.path.split(/[\\/]/).pop() ?? clip.path;
  return file.replace(/\.[^.]+$/, "");
}

export interface DependencyStatus {
  ffmpeg: boolean;
  streamlink: boolean;
  ffmpeg_path: string;
  streamlink_path: string;
  hints: string[];
}

export interface TwitchStatus {
  signed_in: boolean;
  expired: boolean;
  client_id: string | null;
}

export interface TwitchLoginResult {
  success: boolean;
  message: string;
}

export type AppEventPayload =
  | { type: "channel-status"; payload: ChannelStatus }
  | { type: "buffer-status"; payload: ChannelStatus }
  | { type: "clip-saved"; payload: ClipMeta }
  | { type: "error"; payload: string }
  | { type: "info"; payload: string }
  | { type: "open-settings"; payload: null }
  | { type: "twitch-login"; payload: TwitchLoginResult };
