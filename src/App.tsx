import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import ChannelList from "./components/ChannelList";
import { FilmIcon, MoonIcon, SunIcon } from "./components/Icons";
import HotkeyEditor from "./components/HotkeyEditor";
import RecentClips from "./components/RecentClips";
import ToastStack from "./components/Toast";
import { useAppState } from "./hooks/useAppState";
import type { DependencyStatus } from "./types";

export default function App() {
  const {
    config,
    statuses,
    conflicts,
    clips,
    toasts,
    loading,
    loadError,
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
    dismissToast,
  } = useAppState();

  const [dependencies, setDependencies] = useState<DependencyStatus | null>(null);

  useEffect(() => {
    invoke<DependencyStatus>("test_dependencies")
      .then(setDependencies)
      .catch(() => setDependencies(null));
  }, []);

  useEffect(() => {
    document.documentElement.dataset.theme = config?.theme ?? "dark";
  }, [config?.theme]);

  const dependenciesReady = Boolean(
    dependencies?.ffmpeg && dependencies.streamlink,
  );
  const dependencyMessage = dependencies
    ? [
        dependencies.ffmpeg ? null : "ffmpeg is missing",
        dependencies.streamlink ? null : "streamlink is missing",
      ]
        .filter(Boolean)
        .join(", ")
    : "Checking tools…";

  return (
    <div className="app-shell">
      <header className="app-header">
        <div className="brand">
          <span className="brand-mark" aria-hidden="true">
            <FilmIcon size={20} />
          </span>
          <div className="brand-copy">
            <h1>ClipHotkey</h1>
            <p>Live buffer, instant clips.</p>
          </div>
        </div>
        <div className="header-actions">
          <span
            className={`dep-chip ${dependenciesReady ? "dep-ok" : "dep-warn"}`}
            title={dependencyMessage}
          >
            <span className="state-dot" aria-hidden="true" />
            {dependenciesReady ? "Tools ready" : "Setup needed"}
          </span>
          <button type="button" className="ghost-button" onClick={clipNow}>
            Clip now
          </button>
          <button
            type="button"
            className="icon-button"
            onClick={toggleTheme}
            aria-label={`Switch to ${config?.theme === "dark" ? "light" : "dark"} theme`}
            title={`Switch to ${config?.theme === "dark" ? "light" : "dark"} theme`}
          >
            {config?.theme === "dark" ? <SunIcon /> : <MoonIcon />}
          </button>
        </div>
      </header>

      <main className="app-main">
        {loading ? (
          <div className="state-panel">Loading your settings…</div>
        ) : loadError ? (
          <div className="state-panel state-error">
            <strong>Could not load settings</strong>
            <span>{loadError}</span>
          </div>
        ) : config ? (
          <div className="panel-stack">
            <ChannelList
              channels={config.channels}
              statuses={statuses}
              activeChannel={config.active_channel}
              bufferSeconds={config.buffer_seconds}
              hotkeys={config.hotkeys}
              onAdd={addChannel}
              onRemove={removeChannel}
              onSelect={setActiveChannel}
            />
            <HotkeyEditor
              hotkeys={config.hotkeys}
              conflicts={conflicts}
              onBinding={setHotkeyBinding}
              onSeconds={setHotkeySeconds}
              onEnabled={setHotkeyEnabled}
              onAdd={addHotkey}
              onRemove={removeHotkey}
            />
            <RecentClips
              clips={clips}
              onPlay={playClip}
              onOpenFolder={openClipsFolder}
              onRename={renameClip}
              onDelete={deleteClip}
            />
          </div>
        ) : null}
      </main>

      <footer className="app-footer">
        <span>
          {config
            ? `${config.quality} · ${config.buffer_seconds}s buffer`
            : "ClipHotkey"}
        </span>
        {config && (
          <span className="output-path" title={config.output_dir}>
            {config.output_dir}
          </span>
        )}
      </footer>

      <ToastStack toasts={toasts} onDismiss={dismissToast} />
    </div>
  );
}
