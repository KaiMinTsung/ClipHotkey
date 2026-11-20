import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import type { AppConfig, AppEventPayload, ChannelStatus } from "../types";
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
  toasts: Toast[];
  loading: boolean;
  loadError: string | null;
  addChannel: (raw: string) => boolean;
  removeChannel: (channel: string) => void;
  setActiveChannel: (channel: string) => void;
  toggleTheme: () => void;
  clipNow: () => void;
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
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [loading, setLoading] = useState(true);
  const [loadError, setLoadError] = useState<string | null>(null);

  const configRef = useRef<AppConfig | null>(null);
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

  useEffect(() => {
    let cancelled = false;
    Promise.all([
      invoke<AppConfig>("get_config"),
      invoke<Record<string, ChannelStatus>>("get_status"),
    ])
      .then(([loadedConfig, loadedStatuses]) => {
        if (cancelled) return;
        configRef.current = loadedConfig;
        setConfig(loadedConfig);
        setStatuses(loadedStatuses);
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
          pushToast(
            "success",
            "Clip saved",
            `${event.payload.channel} · ${event.payload.seconds}s`,
          );
          break;
        case "error":
          pushToast("error", "ClipHotkey", event.payload);
          break;
      }
    },
    [pushToast],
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
    void applyConfig((config) => ({
      ...config,
      theme: config.theme === "dark" ? "light" : "dark",
    }));
  }, [applyConfig]);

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

  return {
    config,
    statuses,
    toasts,
    loading,
    loadError,
    addChannel,
    removeChannel,
    setActiveChannel,
    toggleTheme,
    clipNow,
    dismissToast,
  };
}
