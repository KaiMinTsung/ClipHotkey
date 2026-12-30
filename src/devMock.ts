import type {
  AppConfig,
  AppEventPayload,
  ChannelStatus,
  ClipMeta,
  HotkeyConfig,
} from "./types";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

/**
 * Development-only stand-in for Tauri IPC. It activates only in a plain
 * browser (Vite dev server opened outside the app window) so the webview UI
 * can be reviewed without a running backend. The real app injects
 * `window.__TAURI_INTERNALS__`, which makes this module inert; production
 * builds strip it via `import.meta.env.DEV`.
 */
const mockConfig: AppConfig = {
  channels: ["pixelpulse", "daylight_drift", "offbeat_live", "static_fm"],
  active_channel: "pixelpulse",
  hotkeys: [
    { id: "clip-1", binding: "F9", seconds: 30, enabled: true },
    { id: "clip-2", binding: "F10", seconds: 60, enabled: true },
    { id: "clip-3", binding: "Ctrl+Shift+C", seconds: 15, enabled: true },
  ],
  output_dir: "C:\\Users\\KaiMi\\Videos\\ClipHotkey",
  quality: "source",
  buffer_seconds: 120,
  theme: "dark",
  notifications: true,
  sound: true,
  clip_sound: null,
  sound_volume: 0.6,
  accent: "#f5c400",
  start_with_system: false,
  minimize_to_tray: true,
  clip_mode: "local-only",
  twitch_client_id: null,
  streamlink_path: "streamlink",
};

const mockStatuses: Record<string, ChannelStatus> = {
  pixelpulse: {
    channel: "pixelpulse",
    state: "buffering",
    buffered_seconds: 87,
    message: null,
  },
  daylight_drift: {
    channel: "daylight_drift",
    state: "reconnecting",
    buffered_seconds: 12,
    message: null,
  },
  offbeat_live: {
    channel: "offbeat_live",
    state: "offline",
    buffered_seconds: 0,
    message: null,
  },
  static_fm: {
    channel: "static_fm",
    state: "error",
    buffered_seconds: 4,
    message: "Streamlink exited with code 1.",
  },
};

const mockClips: ClipMeta[] = [
  {
    path: "C:\\Users\\KaiMi\\Videos\\ClipHotkey\\pixelpulse_2026-11-20_21-04-12.mp4",
    thumbnail: null,
    channel: "pixelpulse",
    seconds: 30,
    created_at: "2026-11-20T21:04:12",
  },
  {
    path: "C:\\Users\\KaiMi\\Videos\\ClipHotkey\\daylight_drift_2026-11-20_20-37-55.mp4",
    thumbnail: null,
    channel: "daylight_drift",
    seconds: 60,
    created_at: "2026-11-20T20:37:55",
  },
];

type Callback = (event: { event: string; payload: unknown }) => void;

function normalizeBinding(binding: string): string {
  return binding
    .split("+")
    .map((part) => part.trim().toLowerCase())
    .filter(Boolean)
    .sort()
    .join("+");
}

function conflictPairs(hotkeys: HotkeyConfig[]): [string, string][] {
  const enabled = hotkeys.filter((hotkey) => hotkey.enabled);
  const pairs: [string, string][] = [];
  for (let i = 0; i < enabled.length; i++) {
    for (let j = i + 1; j < enabled.length; j++) {
      if (
        normalizeBinding(enabled[i]!.binding) ===
        normalizeBinding(enabled[j]!.binding)
      ) {
        pairs.push([enabled[i]!.id, enabled[j]!.id]);
      }
    }
  }
  return pairs;
}

export function installDevMock() {
  if (!import.meta.env.DEV || window.__TAURI_INTERNALS__) return;

  const callbacks = new Map<string, Callback>();
  const listeners = new Map<string, string>();
  let callbackId = 0;
  let config = mockConfig;
  let twitchStatus = {
    signed_in: false,
    expired: false,
    client_id: null as string | null,
  };

  const internals = {
    transformCallback: (callback: Callback) => {
      const id = `mock-cb-${callbackId++}`;
      callbacks.set(id, callback);
      return id;
    },
    unregisterCallback: (id: string) => {
      callbacks.delete(id);
    },
    convertFileSrc: (path: string) => path,
    invoke: (command: string, args: Record<string, unknown> = {}) => {
      switch (command) {
        case "get_config":
          return Promise.resolve(structuredClone(config));
        case "get_status":
          return Promise.resolve(structuredClone(mockStatuses));
        case "test_dependencies": {
          // Append ?missingdeps to preview the persistent setup banner.
          const missing = new URLSearchParams(location.search).has("missingdeps");
          return Promise.resolve({
            ffmpeg: !missing,
            streamlink: !missing,
            ffmpeg_path: "ffmpeg",
            streamlink_path: "streamlink",
            hints: missing
              ? [
                  "Install ffmpeg from https://ffmpeg.org/download.html and add it to your PATH, then restart ClipHotkey.",
                  "Install streamlink with 'pip install streamlink' (or your package manager) and restart ClipHotkey.",
                ]
              : [],
          });
        }
        case "update_config":
        case "update_settings":
          config = structuredClone(args.config as AppConfig);
          return Promise.resolve();
        case "list_hotkeys":
          return Promise.resolve(structuredClone(config.hotkeys));
        case "check_hotkey_conflicts":
          return Promise.resolve(conflictPairs(config.hotkeys));
        case "set_hotkey_binding": {
          const hotkey = config.hotkeys.find((item) => item.id === args.id);
          if (!hotkey) return Promise.reject(new Error("Unknown hotkey"));
          hotkey.binding = String(args.binding);
          return Promise.resolve();
        }
        case "set_hotkey_seconds": {
          const hotkey = config.hotkeys.find((item) => item.id === args.id);
          if (!hotkey) return Promise.reject(new Error("Unknown hotkey"));
          hotkey.seconds = Number(args.seconds);
          return Promise.resolve();
        }
        case "set_hotkey_enabled": {
          const hotkey = config.hotkeys.find((item) => item.id === args.id);
          if (!hotkey) return Promise.reject(new Error("Unknown hotkey"));
          hotkey.enabled = Boolean(args.enabled);
          return Promise.resolve();
        }
        case "add_hotkey": {
          const hotkey: HotkeyConfig = {
            id: `clip-${config.hotkeys.length + 1}`,
            binding: "F11",
            seconds: 30,
            enabled: true,
          };
          config.hotkeys.push(hotkey);
          return Promise.resolve(structuredClone(hotkey));
        }
        case "remove_hotkey":
          config.hotkeys = config.hotkeys.filter(
            (item) => item.id !== args.id,
          );
          return Promise.resolve();
        case "list_clips":
          return Promise.resolve(structuredClone(mockClips));
        case "rename_clip": {
          const clip = mockClips.find((item) => item.path === args.path);
          if (!clip) return Promise.reject(new Error("Clip not found"));
          const extension = clip.path.split(".").pop();
          const folder = clip.path.split(/[\\/]/).slice(0, -1).join("\\");
          clip.path = `${folder}\\${String(args.newStem)}.${extension}`;
          return Promise.resolve(structuredClone(clip));
        }
        case "delete_clip": {
          const index = mockClips.findIndex((item) => item.path === args.path);
          if (index < 0) return Promise.reject(new Error("Clip not found"));
          mockClips.splice(index, 1);
          return Promise.resolve();
        }
        case "open_clips_folder":
          return Promise.resolve();
        case "play_clip":
          return Promise.resolve();
        case "twitch_status":
          return Promise.resolve(structuredClone(twitchStatus));
        case "twitch_logout":
          twitchStatus = { signed_in: false, expired: false, client_id: config.twitch_client_id };
          return Promise.resolve();
        case "twitch_login": {
          const clientId = String(args.clientId ?? "").trim();
          if (!clientId) return Promise.reject(new Error("Enter a Client ID"));
          config = { ...config, twitch_client_id: clientId };
          twitchStatus = { signed_in: true, expired: false, client_id: clientId };
          const handlerId = listeners.get("cliphotkey://event");
          const handler = handlerId ? callbacks.get(handlerId) : undefined;
          const payload: AppEventPayload = {
            type: "twitch-login",
            payload: { success: true, message: "Signed in to Twitch (dev mock)." },
          };
          handler?.({ event: "cliphotkey://event", payload });
          return Promise.resolve();
        }
        case "plugin:event|listen": {
          const id = args.handler as string;
          listeners.set(args.event as string, id);
          return Promise.resolve(id);
        }
        case "plugin:event|unlisten":
          if (listeners.get(args.event as string) === args.id)
            listeners.delete(args.event as string);
          return Promise.resolve();
        case "trigger_clip": {
          const handlerId = listeners.get("cliphotkey://event");
          const handler = handlerId ? callbacks.get(handlerId) : undefined;
          if (config.clip_mode === "twitch-only") {
            const info: AppEventPayload = {
              type: "info",
              payload:
                "Official Twitch clip created: https://www.twitch.tv/mock/clip/DevMockClip (dev mock).",
            };
            handler?.({ event: "cliphotkey://event", payload: info });
            return Promise.resolve(null);
          }
          const payload: AppEventPayload = {
            type: "clip-saved",
            payload: {
              path: `${config.output_dir}\\mock_clip.mp4`,
              thumbnail: null,
              channel: String(args.channel ?? config.active_channel ?? "channel"),
              seconds: Number(args.seconds ?? 30),
              created_at: new Date().toISOString(),
            },
          };
          mockClips.unshift(payload.payload as ClipMeta);
          handler?.({ event: "cliphotkey://event", payload });
          return Promise.resolve(payload.payload);
        }
        default:
          return Promise.reject(new Error(`Unknown mock command: ${command}`));
      }
    },
  };

  (window as unknown as { __TAURI_INTERNALS__: typeof internals }).__TAURI_INTERNALS__ =
    internals;
  (window as unknown as { __TAURI_EVENT_PLUGIN_INTERNALS__: unknown }).__TAURI_EVENT_PLUGIN_INTERNALS__ =
    {
      unregisterListener: (event: string, id: string) => {
        if (listeners.get(event) === id) listeners.delete(event);
        callbacks.delete(id);
      },
    };
}
