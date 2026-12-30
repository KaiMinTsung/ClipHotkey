import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import type {
  AppConfig,
  AppEventPayload,
  ChannelStatus,
  ClipMeta,
  HotkeyConfig,
  TwitchLoginResult,
  TwitchStatus,
} from "../types";
import { useEvents } from "./useEvents";

export type ToastKind = "success" | "error" | "info";

export interface Toast {
  id: number;
  kind: ToastKind;
  title: string;
  detail?: string;
}

export interface AppStateApi {
  config: AppConfig | null;
  statuses: Record<string, ChannelStatus>;
  conflicts: string[];
  clips: ClipMeta[];
  toasts: Toast[];
  loading: boolean;
  loadError: string | null;
  settingsRequest: number;
  twitchStatus: TwitchStatus | null;
  twitchLoginResult: TwitchLoginResult | null;
  updateSettings: (mutate: (config: AppConfig) => AppConfig) => void;
  addChannel: (raw: string) => boolean;
  removeChannel: (channel: string) => void;
  setActiveChannel: (channel: string) => void;
  toggleTheme: () => void;
  clipNow: () => void;
  setHotkeyBinding: (id: string, binding: string) => void;
  setHotkeySeconds: (id: string, seconds: number) => void;
  setHotkeyEnabled: (id: string, enabled: boolean) => void;
  addHotkey: () => void;
  removeHotkey: (id: string) => void;
  renameClip: (path: string, name: string) => void;
  deleteClip: (path: string) => void;
  openClipsFolder: () => void;
  playClip: (path: string) => void;
  twitchLogin: (clientId: string) => void;
  twitchLogout: () => void;
  dismissToast: (id: number) => void;
}

function normalizeChannel(raw: string): string {
  let name = raw.trim();
  const twitchUrl = name.match(/twitch\.tv\/([^/?#\s]+)/i);
  if (twitchUrl) name = twitchUrl[1];
  return name.replace(/^@+/, "").split(/[/?#\s]/)[0]!.toLowerCase();
}

export function useAppState(): AppStateApi {
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [statuses, setStatuses] = useState<Record<string, ChannelStatus>>({});
  const [conflicts, setConflicts] = useState<string[]>([]);
  const [clips, setClips] = useState<ClipMeta[]>([]);
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [settingsRequest, setSettingsRequest] = useState(0);
  const [twitchStatus, setTwitchStatus] = useState<TwitchStatus | null>(null);
  const [twitchLoginResult, setTwitchLoginResult] = useState<TwitchLoginResult | null>(null);

  const configRef = useRef<AppConfig | null>(null);
  const hotkeyRequestId = useRef(0);
  const nextToastId = useRef(1);

  const pushToast = useCallback(
    (kind: ToastKind, title: string, detail?: string) => {
      const id = nextToastId.current++;
      setToasts((current) => [...current, { id, kind, title, detail }]);
      window.setTimeout(() => {
        setToasts((current) => current.filter((toast) => toast.id !== id));
      }, 5000);
    },
    [],
  );

  const dismissToast = useCallback((id: number) => {
    setToasts((current) => current.filter((toast) => toast.id !== id));
  }, []);

  const refreshTwitchStatus = useCallback(async () => {
    try {
      setTwitchStatus(await invoke<TwitchStatus>("twitch_status"));
    } catch {
      setTwitchStatus({ signed_in: false, expired: false, client_id: null });
    }
  }, []);

  useEffect(() => {
    let cancelled = false;
    Promise.all([
      invoke<AppConfig>("get_config"),
      invoke<Record<string, ChannelStatus>>("get_status"),
      invoke<ClipMeta[]>("list_clips"),
      invoke<TwitchStatus>("twitch_status").catch(
        (): TwitchStatus => ({ signed_in: false, expired: false, client_id: null }),
      ),
    ])
      .then(([loadedConfig, loadedStatuses, loadedClips, loadedTwitch]) => {
        if (cancelled) return;
        configRef.current = loadedConfig;
        setConfig(loadedConfig);
        setStatuses(loadedStatuses);
        setClips(loadedClips);
        setTwitchStatus(loadedTwitch);
      })
      .catch((error: unknown) => {
        if (!cancelled) setLoadError(String(error));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (!config) return;
    let cancelled = false;
    invoke<[string, string][]>("check_hotkey_conflicts")
      .then((pairs) => {
        if (!cancelled) setConflicts([...new Set(pairs.flat())]);
      })
      .catch(() => {
        if (!cancelled) setConflicts([]);
      });
    return () => {
      cancelled = true;
    };
  }, [config?.hotkeys]);

  const handleEvent = useCallback(
    (event: AppEventPayload) => {
      switch (event.type) {
        case "channel-status":
        case "buffer-status":
          setStatuses((current) => ({
            ...current,
            [event.payload.channel]: event.payload,
          }));
          break;
        case "clip-saved":
          setClips((current) => [event.payload, ...current]);
          pushToast(
            "success",
            "Clip saved",
            `${event.payload.channel} · ${event.payload.seconds}s`,
          );
          break;
        case "error":
          pushToast("error", "ClipHotkey", event.payload);
          break;
        case "info":
          pushToast("info", "ClipHotkey", event.payload);
          break;
        case "open-settings":
          setSettingsRequest((count) => count + 1);
          break;
        case "twitch-login":
          setTwitchLoginResult(event.payload);
          void refreshTwitchStatus();
          if (event.payload.success) {
            // The backend persisted the Client ID when sign-in started.
            void invoke<AppConfig>("get_config").then((fresh) => {
              configRef.current = fresh;
              setConfig(fresh);
            });
          }
          pushToast(
            event.payload.success ? "success" : "error",
            event.payload.success ? "Twitch connected" : "Twitch sign-in failed",
            event.payload.message,
          );
          break;
      }
    },
    [pushToast, refreshTwitchStatus],
  );

  useEvents(handleEvent);

  const applyConfig = useCallback(
    async (mutate: (current: AppConfig) => AppConfig) => {
      const current = configRef.current;
      if (!current) return;
      const next = mutate(current);
      configRef.current = next;
      setConfig(next);
      try {
        await invoke("update_config", { config: next });
      } catch (error: unknown) {
        configRef.current = current;
        setConfig(current);
        pushToast("error", "Could not save settings", String(error));
      }
    },
    [pushToast],
  );

  /// Persists settings through the narrow command so presentation/feedback
  /// changes do not tear down active ffmpeg buffers.
  const updateSettings = useCallback(
    (mutate: (current: AppConfig) => AppConfig) => {
      const current = configRef.current;
      if (!current) return;
      const next = mutate(current);
      configRef.current = next;
      setConfig(next);
      invoke("update_settings", { config: next }).catch((error: unknown) => {
        configRef.current = current;
        setConfig(current);
        pushToast("error", "Could not save settings", String(error));
      });
    },
    [pushToast],
  );

  const addChannel = useCallback(
    (raw: string): boolean => {
      const name = normalizeChannel(raw);
      const current = configRef.current;
      if (!name) {
        pushToast("error", "Enter a channel name", "e.g. twitch.tv/somechannel");
        return false;
      }
      if (!current) return false;
      if (current.channels.some((channel) => channel.toLowerCase() === name)) {
        pushToast("info", "Already monitoring", `${name} is in your channel list.`);
        return false;
      }
      void applyConfig((config) => ({
        ...config,
        channels: [...config.channels, name],
        active_channel: config.active_channel ?? name,
      }));
      return true;
    },
    [applyConfig, pushToast],
  );

  const removeChannel = useCallback(
    (channel: string) => {
      void applyConfig((config) => {
        const remaining = config.channels.filter((item) => item !== channel);
        const active =
          config.active_channel === channel
            ? (remaining[0] ?? null)
            : config.active_channel;
        return { ...config, channels: remaining, active_channel: active };
      });
      setStatuses((current) => {
        const next = { ...current };
        delete next[channel];
        return next;
      });
    },
    [applyConfig],
  );

  const setActiveChannel = useCallback(
    (channel: string) => {
      void applyConfig((config) => ({ ...config, active_channel: channel }));
    },
    [applyConfig],
  );

  const toggleTheme = useCallback(() => {
    updateSettings((config) => ({
      ...config,
      theme: config.theme === "dark" ? "light" : "dark",
    }));
  }, [updateSettings]);

  const clipNow = useCallback(() => {
    const current = configRef.current;
    if (!current?.active_channel) {
      pushToast(
        "error",
        "No active channel",
        "Select a live channel before clipping.",
      );
      return;
    }
    const seconds =
      current.hotkeys.find((hotkey) => hotkey.enabled)?.seconds ?? 30;
    invoke("trigger_clip", { channel: current.active_channel, seconds }).catch(
      (error: unknown) => {
        pushToast("error", "Could not save clip", String(error));
      },
    );
  }, [pushToast]);

  const mutateHotkeys = useCallback(
    async (
      mutate: (hotkeys: HotkeyConfig[]) => HotkeyConfig[],
      command: string,
      args: Record<string, unknown> = {},
    ) => {
      const current = configRef.current;
      if (!current) return;
      const requestId = ++hotkeyRequestId.current;
      const next = { ...current, hotkeys: mutate(current.hotkeys) };
      configRef.current = next;
      setConfig(next);
      try {
        await invoke(command, args);
        const fresh = await invoke<AppConfig>("get_config");
        if (requestId !== hotkeyRequestId.current) return;
        configRef.current = fresh;
        setConfig(fresh);
      } catch (error: unknown) {
        if (requestId !== hotkeyRequestId.current) return;
        configRef.current = current;
        setConfig(current);
        pushToast("error", "Could not update hotkeys", String(error));
      }
    },
    [pushToast],
  );

  const setHotkeyBinding = useCallback(
    (id: string, binding: string) => {
      void mutateHotkeys(
        (hotkeys) =>
          hotkeys.map((hotkey) =>
            hotkey.id === id ? { ...hotkey, binding } : hotkey,
          ),
        "set_hotkey_binding",
        { id, binding },
      );
    },
    [mutateHotkeys],
  );

  const setHotkeySeconds = useCallback(
    (id: string, seconds: number) => {
      void mutateHotkeys(
        (hotkeys) =>
          hotkeys.map((hotkey) =>
            hotkey.id === id ? { ...hotkey, seconds } : hotkey,
          ),
        "set_hotkey_seconds",
        { id, seconds },
      );
    },
    [mutateHotkeys],
  );

  const setHotkeyEnabled = useCallback(
    (id: string, enabled: boolean) => {
      void mutateHotkeys(
        (hotkeys) =>
          hotkeys.map((hotkey) =>
            hotkey.id === id ? { ...hotkey, enabled } : hotkey,
          ),
        "set_hotkey_enabled",
        { id, enabled },
      );
    },
    [mutateHotkeys],
  );

  const addHotkey = useCallback(() => {
    void mutateHotkeys((hotkeys) => hotkeys, "add_hotkey");
  }, [mutateHotkeys]);

  const removeHotkey = useCallback(
    (id: string) => {
      void mutateHotkeys(
        (hotkeys) => hotkeys.filter((hotkey) => hotkey.id !== id),
        "remove_hotkey",
        { id },
      );
    },
    [mutateHotkeys],
  );

  const renameClip = useCallback(
    (path: string, name: string) => {
      invoke<ClipMeta>("rename_clip", { path, newStem: name })
        .then((updated) =>
          setClips((current) =>
            current.map((clip) => (clip.path === path ? updated : clip)),
          ),
        )
        .catch((error: unknown) =>
          pushToast("error", "Could not rename clip", String(error)),
        );
    },
    [pushToast],
  );

  const deleteClip = useCallback(
    (path: string) => {
      invoke("delete_clip", { path })
        .then(() => setClips((current) => current.filter((clip) => clip.path !== path)))
        .catch((error: unknown) =>
          pushToast("error", "Could not delete clip", String(error)),
        );
    },
    [pushToast],
  );

  const openClipsFolder = useCallback(() => {
    invoke("open_clips_folder").catch((error: unknown) =>
      pushToast("error", "Could not open clips folder", String(error)),
    );
  }, [pushToast]);

  const playClip = useCallback(
    (path: string) => {
      invoke("play_clip", { path }).catch((error: unknown) =>
        pushToast("error", "Could not play clip", String(error)),
      );
    },
    [pushToast],
  );

  const twitchLogin = useCallback(
    (clientId: string) => {
      invoke("twitch_login", { clientId }).catch((error: unknown) => {
        const message = String(error);
        // Also end the waiting state in the login form when the command
        // fails before any callback thread starts.
        setTwitchLoginResult({ success: false, message });
        pushToast("error", "Could not start Twitch sign-in", message);
      });
    },
    [pushToast],
  );

  const twitchLogout = useCallback(() => {
    invoke("twitch_logout")
      .then(() => refreshTwitchStatus())
      .catch((error: unknown) =>
        pushToast("error", "Could not sign out of Twitch", String(error)),
      );
  }, [pushToast, refreshTwitchStatus]);

  return {
    config,
    statuses,
    conflicts,
    clips,
    toasts,
    loading,
    loadError,
    settingsRequest,
    twitchStatus,
    twitchLoginResult,
    updateSettings,
    addChannel,
    removeChannel,
    setActiveChannel,
    toggleTheme,
    clipNow,
    setHotkeyBinding,
    setHotkeySeconds,
    setHotkeyEnabled,
    addHotkey,
    removeHotkey,
    renameClip,
    deleteClip,
    openClipsFolder,
    playClip,
    twitchLogin,
    twitchLogout,
    dismissToast,
  };
}
