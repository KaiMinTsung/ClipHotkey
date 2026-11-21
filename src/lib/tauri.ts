import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppConfig,
  AppEvent,
  ClipMeta,
  DependencyStatus,
  TwitchStatus,
} from "./types";

export const commands = {
  getConfig: () => invoke<AppConfig>("get_config"),
  updateConfig: (config: AppConfig) => invoke<void>("update_config", { config }),
  testDependencies: () => invoke<DependencyStatus>("test_dependencies"),
  triggerClip: (channel: string, seconds: number) =>
    invoke<ClipMeta | null>("trigger_clip", { channel, seconds }),
  getStatus: () => invoke<Record<string, unknown>>("get_status"),
  listClips: () => invoke<ClipMeta[]>("list_clips"),
  renameClip: (path: string, newName: string) =>
    invoke<ClipMeta>("rename_clip", { path, newName }),
  deleteClip: (path: string) => invoke<void>("delete_clip", { path }),
  openClipsFolder: () => invoke<void>("open_clips_folder"),
  playClip: (path: string) => invoke<void>("play_clip", { path }),
  pauseBuffering: (paused: boolean) => invoke<void>("pause_buffering", { paused }),
  twitchLogin: (clientId: string) => invoke<void>("twitch_login", { clientId }),
  twitchLogout: () => invoke<void>("twitch_logout"),
  twitchStatus: () => invoke<TwitchStatus>("twitch_status"),
  checkHotkeyConflicts: () => invoke<string[][]>("check_hotkey_conflicts"),
};

export function subscribe(handler: (event: AppEvent) => void): Promise<UnlistenFn> {
  return listen<AppEvent>("cliphotkey://event", (event) => handler(event.payload));
}
