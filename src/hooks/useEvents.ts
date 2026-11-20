import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useEffect } from "react";
import type { AppEventPayload } from "../types";

export const APP_EVENT = "cliphotkey://event";

/** Subscribe to the single tagged event channel emitted by the Rust backend. */
export function useEvents(onEvent: (event: AppEventPayload) => void) {
  useEffect(() => {
    let cancelled = false;
    let unlisten: UnlistenFn | undefined;

    listen<AppEventPayload>(APP_EVENT, (event) => {
      if (!cancelled) onEvent(event.payload);
    })
      .then((fn) => {
        if (cancelled) fn();
        else unlisten = fn;
      })
      .catch(() => {
        // Listening can fail before the webview is fully ready; the initial
        // get_config/get_status load still gives the UI correct state.
      });

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [onEvent]);
}
