import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useState, type FormEvent } from "react";
import ChannelList from "./components/ChannelList";
import {
  AlertIcon,
  CloseIcon,
  FilmIcon,
  GearIcon,
  GridIcon,
  MinusIcon,
  MoonIcon,
  SquareIcon,
  SunIcon,
} from "./components/Icons";
import HotkeyEditor from "./components/HotkeyEditor";
import RecentClips from "./components/RecentClips";
import SettingsPage from "./components/SettingsPage";
import ToastStack from "./components/Toast";
import { useAppState } from "./hooks/useAppState";
import type { DependencyStatus } from "./types";
import { applyAccentColor } from "./lib/accent";

function WindowControls() {
  const run = (action: "minimize" | "toggle" | "close") => {
    const internals = (
      window as {
        __TAURI_INTERNALS__?: { metadata?: unknown };
      }
    ).__TAURI_INTERNALS__;
    // The browser dev mock provides invoke but no window metadata.
    if (!internals?.metadata) return;

    const appWindow = getCurrentWindow();
    const result =
      action === "minimize"
        ? appWindow.minimize()
        : action === "toggle"
          ? appWindow.toggleMaximize()
          : appWindow.close();
    void result.catch(() => {});
  };

  return (
    <div className="window-controls">
      <button
        type="button"
        className="window-button"
        onClick={() => run("minimize")}
        aria-label="Minimize window"
        title="Minimize"
      >
        <MinusIcon size={14} />
      </button>
      <button
        type="button"
        className="window-button"
        onClick={() => run("toggle")}
        aria-label="Maximize or restore window"
        title="Maximize"
      >
        <SquareIcon size={12} />
      </button>
      <button
        type="button"
        className="window-button is-close"
        onClick={() => run("close")}
        aria-label="Close window"
        title="Close"
      >
        <CloseIcon size={14} />
      </button>
    </div>
  );
}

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
  const [channelDraft, setChannelDraft] = useState("");

  useEffect(() => {
    if (settingsRequest > 0) setView("settings");
  }, [settingsRequest]);

  useEffect(() => {
    window.scrollTo({ top: 0, behavior: "instant" });
  }, [view]);

  useEffect(() => {
    invoke<DependencyStatus>("test_dependencies")
      .then(setDependencies)
      .catch(() => setDependencies(null));
  }, []);

  useEffect(() => {
    document.documentElement.dataset.theme = config?.theme ?? "dark";
  }, [config?.theme]);

  useEffect(() => {
    if (config?.accent && /^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.test(config.accent)) {
      applyAccentColor(config.accent);
    }
  }, [config?.accent, config?.theme]);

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
  const primaryHotkeyConfig = config?.hotkeys.find((hotkey) => hotkey.enabled);
  const primaryHotkey = primaryHotkeyConfig?.binding;
  const primarySeconds = primaryHotkeyConfig?.seconds;
  const isTwitchOnly = config?.clip_mode === "twitch-only";
  const dependenciesReady =
    isTwitchOnly || Boolean(dependencies?.ffmpeg && dependencies.streamlink);
  const liveCount = config
    ? config.channels.filter((channel) => statuses[channel]?.state === "buffering").length
    : 0;

  const toolsLabel = isTwitchOnly
    ? "Twitch clips"
    : dependencies === null
      ? "Checking tools"
      : dependenciesReady
        ? "ffmpeg · streamlink OK"
        : "Setup needed";

  const submitChannel = (event: FormEvent) => {
    event.preventDefault();
    if (addChannel(channelDraft)) setChannelDraft("");
  };

  return (
    <div className="app-frame">
      <header className="topbar" data-tauri-drag-region>
        <div className="brand" data-tauri-drag-region>
          <span className="brand-mark" aria-hidden="true">
            CH
          </span>
          <h1 className="brand-name">ClipHotkey</h1>
        </div>

        <nav className="top-nav" aria-label="Workspace">
          <button
            type="button"
            className={`top-nav-item${view === "dashboard" ? " is-active" : ""}`}
            onClick={() => setView("dashboard")}
            aria-current={view === "dashboard" ? "page" : undefined}
          >
            <GridIcon size={15} />
            <span>Channels</span>
            {config && !isTwitchOnly && (
              <span className="top-nav-count" aria-label={`${liveCount} live`}>
                {liveCount} live
              </span>
            )}
          </button>
          <button
            type="button"
            className={`top-nav-item${view === "settings" ? " is-active" : ""}`}
            onClick={() => setView("settings")}
            aria-current={view === "settings" ? "page" : undefined}
          >
            <GearIcon size={15} />
            <span>Settings</span>
          </button>
        </nav>

        {view === "dashboard" && (
          <form className="add-channel" onSubmit={submitChannel}>
            <input
              type="text"
              value={channelDraft}
              onChange={(event) => setChannelDraft(event.target.value)}
              placeholder="Add Twitch channel"
              aria-label="Channel to monitor"
              spellCheck={false}
            />
            <button type="submit" className="add-channel-button">
              Add
            </button>
          </form>
        )}

        <div className="topbar-spacer" data-tauri-drag-region />

        <span
          className={`tools-chip ${dependenciesReady ? "is-ready" : "is-warn"}`}
          role="status"
          title={isTwitchOnly ? "Official clips need Twitch sign-in" : dependencyMessage}
        >
          <span className="state-dot" aria-hidden="true" />
          <span className="tools-label">{toolsLabel}</span>
        </span>

        <button
          type="button"
          className="clip-now"
          onClick={clipNow}
          title={
            primaryHotkey
              ? `Clip the active channel (${primaryHotkey})`
              : "Clip the active channel"
          }
        >
          <FilmIcon size={15} />
          <span>Clip now</span>
          {primaryHotkey && (
            <kbd className="keycap">
              {primaryHotkey}
              {!isTwitchOnly && primarySeconds ? ` · ${primarySeconds}s` : ""}
            </kbd>
          )}
        </button>

        <button
          type="button"
          className="icon-button theme-toggle"
          onClick={toggleTheme}
          aria-label={`Switch to ${config?.theme === "dark" ? "light" : "dark"} theme`}
          title={`Switch to ${config?.theme === "dark" ? "light" : "dark"} theme`}
        >
          {config?.theme === "dark" ? <SunIcon size={15} /> : <MoonIcon size={15} />}
        </button>

        <span className="topbar-divider" aria-hidden="true" />
        <WindowControls />
      </header>

      {!isTwitchOnly && dependencyHints.length > 0 && (
        <div className="setup-banner" role="alert">
          <span className="setup-banner-mark" aria-hidden="true">
            <AlertIcon size={16} />
          </span>
          <div>
            <strong>Setup needed before buffering can start</strong>
            <ul>
              {dependencyHints.map((hint) => (
                <li key={hint}>{hint}</li>
              ))}
            </ul>
          </div>
        </div>
      )}

      <main className="app-main">
        {loading ? (
          <div className="state-panel" role="status">
            <span className="state-shimmer" aria-hidden="true" />
            <span>Loading your settings…</span>
          </div>
        ) : loadError ? (
          <div className="state-panel state-error" role="alert">
            <span className="state-panel-mark" aria-hidden="true">
              <AlertIcon size={18} />
            </span>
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
                  onRemove={removeChannel}
                  onSelect={setActiveChannel}
                />
              </div>
              <aside className="dashboard-rail" aria-label="Hotkeys and recent clips">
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
              </aside>
            </div>
          )
        ) : null}
      </main>

      <ToastStack toasts={toasts} onDismiss={dismissToast} />
    </div>
  );
}
