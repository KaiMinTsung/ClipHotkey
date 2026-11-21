import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import type {
  AppConfig,
  ClipMode,
  Quality,
  Theme,
  TwitchLoginResult,
  TwitchStatus,
} from "../types";
import { AlertIcon, BackIcon, FolderIcon } from "./Icons";
import HotkeyEditor from "./HotkeyEditor";
import TwitchLogin from "./TwitchLogin";

interface SettingsPageProps {
  config: AppConfig;
  conflicts: string[];
  onUpdate: (mutate: (config: AppConfig) => AppConfig) => void;
  onHotkeyBinding: (id: string, binding: string) => void;
  onHotkeySeconds: (id: string, seconds: number) => void;
  onHotkeyEnabled: (id: string, enabled: boolean) => void;
  onAddHotkey: () => void;
  onRemoveHotkey: (id: string) => void;
  twitchStatus: TwitchStatus | null;
  twitchLoginResult: TwitchLoginResult | null;
  onTwitchLogin: (clientId: string) => void;
  onTwitchLogout: () => void;
  onBack: () => void;
}

function Toggle({
  label,
  description,
  checked,
  onChange,
}: {
  label: string;
  description: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <label className="setting-row setting-toggle">
      <span className="setting-copy">
        <strong>{label}</strong>
        <span>{description}</span>
      </span>
      <input
        type="checkbox"
        role="switch"
        checked={checked}
        onChange={(event) => onChange(event.target.checked)}
        aria-label={label}
      />
      <span className="toggle-track" aria-hidden="true">
        <span className="toggle-knob" />
      </span>
    </label>
  );
}

export default function SettingsPage({
  config,
  conflicts,
  onUpdate,
  onHotkeyBinding,
  onHotkeySeconds,
  onHotkeyEnabled,
  onAddHotkey,
  onRemoveHotkey,
  twitchStatus,
  twitchLoginResult,
  onTwitchLogin,
  onTwitchLogout,
  onBack,
}: SettingsPageProps) {
  const minimumBuffer = Math.max(
    10,
    ...config.hotkeys.filter((h) => h.enabled).map((h) => h.seconds + 15),
  );

  const [outputDir, setOutputDir] = useState(config.output_dir);
  const [bufferSeconds, setBufferSeconds] = useState(String(config.buffer_seconds));

  useEffect(() => setOutputDir(config.output_dir), [config.output_dir]);
  useEffect(() => setBufferSeconds(String(config.buffer_seconds)), [config.buffer_seconds]);

  const isTwitchOnly = config.clip_mode === "twitch-only";
  const clipModeHint: Record<ClipMode, string> = {
    "local-only": "Saves a local MP4 from a rolling buffer.",
    both: "Saves a local MP4 and creates an official Twitch clip.",
    "twitch-only":
      "Creates an official Twitch clip only. Twitch chooses the clip length; no local MP4 is saved.",
  };

  const outputDirError = outputDir.trim().length === 0;
  const bufferValue = Number(bufferSeconds);
  const bufferError =
    !Number.isFinite(bufferValue) || bufferValue < minimumBuffer || bufferValue > 600;

  const commitOutputDir = () => {
    const trimmed = outputDir.trim();
    if (!trimmed || trimmed === config.output_dir) return;
    onUpdate((current) => ({ ...current, output_dir: trimmed }));
  };

  const commitBuffer = () => {
    const value = Number(bufferSeconds);
    if (!Number.isFinite(value)) return;
    const clamped = Math.max(minimumBuffer, Math.min(600, Math.round(value)));
    setBufferSeconds(String(clamped));
    if (clamped !== config.buffer_seconds) {
      onUpdate((current) => ({ ...current, buffer_seconds: clamped }));
    }
  };

  const browseFolder = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "Choose clips folder",
        defaultPath: config.output_dir,
      });
      if (typeof selected === "string" && selected) {
        setOutputDir(selected);
        onUpdate((current) => ({ ...current, output_dir: selected }));
      }
    } catch {
      // The dialog is unavailable in a plain browser; the text field below
      // remains a usable fallback.
    }
  };

  const setQuality = (quality: Quality) =>
    onUpdate((current) => ({ ...current, quality }));
  const setTheme = (theme: Theme) =>
    onUpdate((current) => ({ ...current, theme }));

  return (
    <div className="settings-view">
      <div className="settings-view-head">
        <button type="button" className="ghost-button" onClick={onBack}>
          <BackIcon size={14} />
          Dashboard
        </button>
        <div>
          <h2>Settings</h2>
          <p className="panel-subtitle">Changes save automatically.</p>
        </div>
      </div>

      <div className="panel-stack">
        <section className="settings-panel" aria-labelledby="appearance-heading">
          <div className="panel-head">
            <div>
              <h2 id="appearance-heading">Appearance</h2>
              <p className="panel-subtitle">Choose the interface theme.</p>
            </div>
          </div>
          <div className="setting-row">
            <span className="setting-copy">
              <strong>Theme</strong>
              <span>Dark or light broadcast surface.</span>
            </span>
            <div className="segmented" role="group" aria-label="Theme">
              <button
                type="button"
                className={config.theme === "dark" ? "selected" : ""}
                onClick={() => setTheme("dark")}
                aria-pressed={config.theme === "dark"}
              >
                Dark
              </button>
              <button
                type="button"
                className={config.theme === "light" ? "selected" : ""}
                onClick={() => setTheme("light")}
                aria-pressed={config.theme === "light"}
              >
                Light
              </button>
            </div>
          </div>
        </section>

        <section className="settings-panel" aria-labelledby="clipping-heading">
          <div className="panel-head">
            <div>
              <h2 id="clipping-heading">Clips &amp; buffer</h2>
              <p className="panel-subtitle">What a hotkey saves and how much is retained.</p>
            </div>
          </div>

          <div className="setting-row setting-stack">
            <span className="setting-copy">
              <strong>Clip mode</strong>
              <span>Choose what happens when a clip hotkey fires.</span>
            </span>
            <div className="segmented" role="group" aria-label="Clip mode">
              {(["local-only", "both", "twitch-only"] as ClipMode[]).map((mode) => (
                <button
                  key={mode}
                  type="button"
                  className={config.clip_mode === mode ? "selected" : ""}
                  onClick={() => onUpdate((current) => ({ ...current, clip_mode: mode }))}
                  aria-pressed={config.clip_mode === mode}
                >
                  {mode === "local-only" ? "Local only" : mode === "both" ? "Both" : "Twitch only"}
                </button>
              ))}
            </div>
            <p className="setting-hint clip-mode-hint">{clipModeHint[config.clip_mode]}</p>
          </div>

          {!isTwitchOnly && (
            <>
              <div className="setting-row setting-stack">
                <label className="setting-copy" htmlFor="output-dir">
                  <strong>Output folder</strong>
                  <span>Saved clips land here as {`{channel}_{date}_{time}.mp4`}.</span>
                </label>
                <div className="folder-row">
                  <input
                    id="output-dir"
                    type="text"
                    value={outputDir}
                    onChange={(event) => setOutputDir(event.target.value)}
                    onBlur={commitOutputDir}
                    onKeyDown={(event) => {
                      if (event.key === "Enter") commitOutputDir();
                    }}
                    spellCheck={false}
                    aria-invalid={outputDirError}
                  />
                  <button type="button" className="ghost-button" onClick={browseFolder}>
                    <FolderIcon size={14} />
                    Browse
                  </button>
                </div>
                {outputDirError && (
                  <p className="setting-error">
                    <AlertIcon size={13} /> Enter a folder path.
                  </p>
                )}
              </div>

              <div className="setting-row">
                <label className="setting-copy" htmlFor="quality">
                  <strong>Stream quality</strong>
                  <span>Source uses the highest available variant.</span>
                </label>
                <select
                  id="quality"
                  value={config.quality}
                  onChange={(event) => setQuality(event.target.value as Quality)}
                >
                  <option value="source">Source (best)</option>
                  <option value="720p">720p</option>
                  <option value="480p">480p</option>
                </select>
              </div>

              <div className="setting-row setting-stack">
                <label className="setting-copy" htmlFor="buffer-seconds">
                  <strong>Buffer size</strong>
                  <span>
                    Seconds of video held in memory. Minimum {minimumBuffer}s covers your
                    longest hotkey.
                  </span>
                </label>
                <div className="buffer-input-row">
                  <input
                    id="buffer-seconds"
                    type="number"
                    min={minimumBuffer}
                    max={600}
                    value={bufferSeconds}
                    onChange={(event) => setBufferSeconds(event.target.value)}
                    onBlur={commitBuffer}
                    onKeyDown={(event) => {
                      if (event.key === "Enter") commitBuffer();
                    }}
                    aria-invalid={bufferError}
                  />
                  <span>seconds</span>
                </div>
                {bufferError && (
                  <p className="setting-error">
                    <AlertIcon size={13} /> Use a value between {minimumBuffer} and 600.
                  </p>
                )}
              </div>
            </>
          )}
        </section>

        <section className="settings-panel" aria-labelledby="feedback-heading">
          <div className="panel-head">
            <div>
              <h2 id="feedback-heading">Feedback</h2>
              <p className="panel-subtitle">Confirmation when a clip is saved.</p>
            </div>
          </div>
          <Toggle
            label="Desktop notification"
            description="Show a system notification with the clip details."
            checked={config.notifications}
            onChange={(notifications) =>
              onUpdate((current) => ({ ...current, notifications }))
            }
          />
          <Toggle
            label="Confirmation sound"
            description="Play a short tone when a clip is saved."
            checked={config.sound}
            onChange={(sound) => onUpdate((current) => ({ ...current, sound }))}
          />
        </section>

        <section className="settings-panel" aria-labelledby="system-heading">
          <div className="panel-head">
            <div>
              <h2 id="system-heading">System</h2>
              <p className="panel-subtitle">How ClipHotkey integrates with your desktop.</p>
            </div>
          </div>
          <Toggle
            label="Start with system"
            description="Launch ClipHotkey automatically when you sign in."
            checked={config.start_with_system}
            onChange={(start_with_system) =>
              onUpdate((current) => ({ ...current, start_with_system }))
            }
          />
          <Toggle
            label="Minimize to tray"
            description="Closing the window keeps buffering in the system tray."
            checked={config.minimize_to_tray}
            onChange={(minimize_to_tray) =>
              onUpdate((current) => ({ ...current, minimize_to_tray }))
            }
          />
        </section>

        <TwitchLogin
          config={config}
          status={twitchStatus}
          loginResult={twitchLoginResult}
          onUpdate={onUpdate}
          onLogin={onTwitchLogin}
          onLogout={onTwitchLogout}
        />

        <HotkeyEditor
          hotkeys={config.hotkeys}
          clipMode={config.clip_mode}
          conflicts={conflicts}
          onBinding={onHotkeyBinding}
          onSeconds={onHotkeySeconds}
          onEnabled={onHotkeyEnabled}
          onAdd={onAddHotkey}
          onRemove={onRemoveHotkey}
        />
      </div>
    </div>
  );
}
