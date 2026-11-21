import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import ChannelList from "./components/ChannelList";
import { FilmIcon, GearIcon, MoonIcon, SunIcon } from "./components/Icons";
import HotkeyEditor from "./components/HotkeyEditor";
import RecentClips from "./components/RecentClips";
import SettingsPage from "./components/SettingsPage";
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
  } = useAppState();

  const [dependencies, setDependencies] = useState<DependencyStatus | null>(null);
  const [view, setView] = useState<"dashboard" | "settings">("dashboard");

  useEffect(() => {
    if (settingsRequest > 0) setView("settings");
  }, [settingsRequest]);

  useEffect(() => {
    invoke<DependencyStatus>("test_dependencies")
      .then(setDependencies)
      .catch(() => setDependencies(null));
  }, []);

  useEffect(() => {
    document.documentElement.dataset.theme = config?.theme ?? "dark";
  }, [config?.theme]);

  const dependencyMessage = dependencies
    ? dependencies.hints.length
      ? dependencies.hints.join(" ")
      : [
          dependencies.ffmpeg ? null : "ffmpeg is missing",
          dependencies.streamlink ? null : "streamlink is missing",
        ]
          .filter(Boolean)
          .join(", ")
    : "Checking tools…";
  const dependencyHints = dependencies?.hints ?? [];
  const primaryHotkey = config?.hotkeys.find((hotkey) => hotkey.enabled)?.binding;
  const isTwitchOnly = config?.clip_mode === "twitch-only";
  const dependenciesReady =
    isTwitchOnly || Boolean(dependencies?.ffmpeg && dependencies.streamlink);

  return (
    <div className="app-shell">
      <header className="app-header">
        <div className="brand">
          <span className="brand-mark" aria-hidden="true">
            <FilmIcon size={20} />
          </span>
          <div className="brand-copy">
            <h1>ClipHotkey</h1>
          </div>
        </div>
        <div className="header-actions">
          <span
            className={`dep-chip ${dependenciesReady ? "dep-ok" : "dep-warn"}`}
            title={isTwitchOnly ? "Official clips need Twitch sign-in" : dependencyMessage}
          >
            <span className="state-dot" aria-hidden="true" />
            {isTwitchOnly ? "Twitch only" : dependenciesReady ? "Ready" : "Setup"}
          </span>
          <button
            type="button"
            className="primary-button clip-now"
            onClick={clipNow}
            title={primaryHotkey ? `Clip the active channel (${primaryHotkey})` : "Clip the active channel"}
          >
            <FilmIcon size={15} />
            Clip now
            {primaryHotkey && <kbd className="clip-hint">{primaryHotkey}</kbd>}
          </button>
          <button
            type="button"
            className="icon-button"
            onClick={() => setView(view === "settings" ? "dashboard" : "settings")}
            aria-label={view === "settings" ? "Back to dashboard" : "Open settings"}
            title={view === "settings" ? "Back to dashboard" : "Settings"}
          >
            <GearIcon />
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

      {!isTwitchOnly && dependencyHints.length > 0 && (
        <div className="setup-banner" role="alert">
          <strong>Setup needed before buffering can start</strong>
          <ul>
            {dependencyHints.map((hint) => (
              <li key={hint}>{hint}</li>
            ))}
          </ul>
        </div>
      )}

      <main className="app-main">
        {loading ? (
          <div className="state-panel">Loading your settings…</div>
        ) : loadError ? (
          <div className="state-panel state-error">
            <strong>Could not load settings</strong>
            <span>{loadError}</span>
          </div>
        ) : config ? (
          view === "settings" ? (
            <SettingsPage
              config={config}
              conflicts={conflicts}
              onUpdate={updateSettings}
              onHotkeyBinding={setHotkeyBinding}
              onHotkeySeconds={setHotkeySeconds}
              onHotkeyEnabled={setHotkeyEnabled}
              onAddHotkey={addHotkey}
              onRemoveHotkey={removeHotkey}
              twitchStatus={twitchStatus}
              twitchLoginResult={twitchLoginResult}
              onTwitchLogin={twitchLogin}
              onTwitchLogout={twitchLogout}
              onBack={() => setView("dashboard")}
            />
          ) : (
            <div className="dashboard-grid">
              <div className="dashboard-main">
                <ChannelList
                  channels={config.channels}
                  statuses={statuses}
                  activeChannel={config.active_channel}
                  bufferSeconds={config.buffer_seconds}
                  clipMode={config.clip_mode}
                  hotkeys={config.hotkeys}
                  onAdd={addChannel}
                  onRemove={removeChannel}
                  onSelect={setActiveChannel}
                />
              </div>
              <div className="dashboard-rail">
                <HotkeyEditor
                  hotkeys={config.hotkeys}
                  clipMode={config.clip_mode}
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
            </div>
          )
        ) : null}
      </main>

      <footer className="app-footer">
        <span>
          {config
            ? isTwitchOnly
              ? "Twitch clips · no local buffer"
              : `${config.quality} · ${config.buffer_seconds}s buffer`
            : "ClipHotkey"}
        </span>
        {config && !isTwitchOnly && (
          <span className="output-path" title={config.output_dir}>
            {config.output_dir}
          </span>
        )}
      </footer>

      <ToastStack toasts={toasts} onDismiss={dismissToast} />
    </div>
  );
}
