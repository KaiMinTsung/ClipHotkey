import { open } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type {
  AppConfig,
  ClipMode,
  Quality,
  Theme,
  TwitchLoginResult,
  TwitchStatus,
} from "../types";
import {
  AlertIcon,
  BellIcon,
  BoltIcon,
  CheckIcon,
  ChevronDownIcon,
  CloseIcon,
  FilmIcon,
  FolderIcon,
  InfoIcon,
  KeyIcon,
  MonitorIcon,
  PaletteIcon,
  VolumeIcon,
} from "./Icons";
import HotkeyEditor from "./HotkeyEditor";
import { BellPict, GearPict, MonitorPict } from "./Pictograms";
import TwitchLogin from "./TwitchLogin";
import { applyAccentColor } from "../lib/accent";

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
}

const SECTIONS = [
  { id: "appearance", label: "Appearance", icon: PaletteIcon },
  { id: "clipping", label: "Clips & buffer", icon: FilmIcon },
  { id: "feedback", label: "Feedback", icon: BellIcon },
  { id: "system", label: "System", icon: MonitorIcon },
  { id: "twitch", label: "Twitch sign-in", icon: KeyIcon },
  { id: "hotkeys", label: "Hotkeys", icon: BoltIcon },
] as const;

type SectionId = (typeof SECTIONS)[number]["id"];

const CLIP_MODE_HINTS: Record<ClipMode, string> = {
  "local-only": "Saves a local MP4 from the rolling buffer.",
  both: "Saves a local MP4 and creates an official Twitch clip.",
  "twitch-only":
    "Creates an official Twitch clip only. Twitch chooses the clip length; no local MP4 is saved.",
};

function Toggle({
  label,
  checked,
  onChange,
}: {
  label: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}) {
  return (
    <label className="toggle-row">
      <span className="toggle-label">{label}</span>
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
}: SettingsPageProps) {
  const minimumBuffer = Math.max(
    10,
    ...config.hotkeys.filter((hotkey) => hotkey.enabled).map((hotkey) => hotkey.seconds + 15),
  );

  const [activeSection, setActiveSection] = useState<SectionId>("appearance");
  const [outputDir, setOutputDir] = useState(config.output_dir);
  const [bufferSeconds, setBufferSeconds] = useState(String(config.buffer_seconds));
  const [accent, setAccent] = useState(config.accent);
  const [soundFile, setSoundFile] = useState(config.clip_sound ?? "");
  const [accentError, setAccentError] = useState(false);
  const [previewError, setPreviewError] = useState<string | null>(null);

  useEffect(() => setOutputDir(config.output_dir), [config.output_dir]);
  useEffect(() => setBufferSeconds(String(config.buffer_seconds)), [config.buffer_seconds]);
  useEffect(() => setAccent(config.accent), [config.accent]);
  useEffect(() => setSoundFile(config.clip_sound ?? ""), [config.clip_sound]);

  // Apply the persisted accent on mount so it takes effect without a reload.
  // Also re-apply when theme toggles so light/dark derived values update.
  useEffect(() => {
    if (/^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.test(config.accent)) {
      applyAccentColor(config.accent);
      setAccentError(false);
    } else {
      setAccentError(true);
    }
  }, [config.accent, config.theme]);

  useEffect(() => {
    const nodes = SECTIONS.map((section) =>
      document.getElementById(`settings-${section.id}`),
    ).filter((node): node is HTMLElement => Boolean(node));
    if (nodes.length === 0) return;

    const observer = new IntersectionObserver(
      (entries) => {
        const visible = entries
          .filter((entry) => entry.isIntersecting)
          .sort((a, b) => a.boundingClientRect.top - b.boundingClientRect.top);
        const top = visible[0];
        if (top) {
          setActiveSection(top.target.id.replace("settings-", "") as SectionId);
        }
      },
      { rootMargin: "-8% 0px -68% 0px", threshold: 0 },
    );
    nodes.forEach((node) => observer.observe(node));
    return () => observer.disconnect();
  }, []);

  const isTwitchOnly = config.clip_mode === "twitch-only";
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

  const commitAccent = (value?: string | React.FocusEvent<HTMLInputElement>) => {
    const raw = typeof value === "string" ? value : accent;
    const next = raw.trim();
    if (next === config.accent) {
      setAccentError(false);
      return;
    }
    if (!/^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.test(next)) {
      setAccentError(true);
      return;
    }
    setAccentError(false);
    applyAccentColor(next);
    onUpdate((current) => ({ ...current, accent: next }));
  };

  // The native color swatch only accepts full 6-digit hex; keep it on the last
  // committed value while the user is mid-edit in the text field.
  const colorInputValue = /^#[0-9a-fA-F]{6}$/.test(accent)
    ? accent
    : /^#[0-9a-fA-F]{6}$/.test(config.accent)
      ? config.accent
      : "#f5c400";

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
  const setTheme = (theme: Theme) => onUpdate((current) => ({ ...current, theme }));

  const browseClipSound = async () => {
    try {
      const selected = await open({
        multiple: false,
        title: "Choose a clip sound",
        filters: [
          {
            name: "Audio",
            extensions: ["wav", "mp3", "flac", "ogg", "mp4"],
          },
        ],
      });
      if (typeof selected === "string" && selected) {
        setSoundFile(selected);
        setPreviewError(null);
        onUpdate((current) => ({ ...current, clip_sound: selected }));
      }
    } catch {
      // The dialog is unavailable in a plain browser; the text field remains
      // a usable fallback.
    }
  };

  const previewClipSound = async () => {
    setPreviewError(null);
    try {
      await invoke("preview_clip_sound", {
        path: soundFile || null,
        volume: config.sound_volume ?? 0.6,
      });
    } catch (error) {
      setPreviewError(String(error));
    }
  };

  const resetClipSound = () => {
    setSoundFile("");
    setPreviewError(null);
    onUpdate((current) => ({ ...current, clip_sound: null }));
  };

  return (
    <div className="settings-shell">
      <header className="settings-head">
        <span className="sign-pict sign-pict-sm" aria-hidden="true">
          <GearPict size={22} />
        </span>
        <div className="settings-head-copy">
          <h2>Settings</h2>
          <span className="settings-head-sub">Changes save automatically</span>
        </div>
        <span className="save-state" title="Changes save automatically">
          <CheckIcon size={12} />
          Autosaved
        </span>
      </header>

      <div className="settings-body">
        <nav className="settings-nav" aria-label="Settings sections">
          {SECTIONS.map(({ id, label, icon: Icon }) => (
            <a
              key={id}
              href={`#settings-${id}`}
              className={`settings-nav-item${activeSection === id ? " is-active" : ""}`}
              onClick={() => setActiveSection(id)}
              aria-current={activeSection === id ? "true" : undefined}
            >
              <Icon size={15} />
              <span>{label}</span>
            </a>
          ))}
        </nav>

        <div className="settings-content">
          <section id="settings-appearance" className="settings-section">
            <h3 className="settings-heading">Appearance</h3>
            <span className="field-label" id="theme-label">
              Theme
            </span>
            <div className="theme-grid" role="group" aria-labelledby="theme-label">
              {(["dark", "light"] as Theme[]).map((theme) => (
                <button
                  key={theme}
                  type="button"
                  className={`theme-card${config.theme === theme ? " is-selected" : ""}`}
                  onClick={() => setTheme(theme)}
                  aria-pressed={config.theme === theme}
                >
                  <span
                    className={`theme-preview theme-preview-${theme}`}
                    aria-hidden="true"
                  >
                    <span className="theme-preview-side" />
                    <span className="theme-preview-main">
                      <span className="theme-preview-line" />
                      <span className="theme-preview-line is-short" />
                      <span className="theme-preview-block" />
                    </span>
                  </span>
                  <span className="theme-card-label">
                    {theme === "dark" ? "Dark" : "Light"}
                  </span>
                  <span className="theme-check" aria-hidden="true">
                    <CheckIcon size={11} />
                  </span>
                </button>
              ))}
            </div>

            <div className="field">
              <label className="field-label" htmlFor="accent-color">
                Accent color
              </label>
              <div className="accent-row">
                <input
                  id="accent-color"
                  type="color"
                  value={colorInputValue}
                  onChange={(event) => {
                    const v = event.target.value;
                    setAccent(v);
                    setAccentError(false);
                    commitAccent(v);
                  }}
                  aria-label="Accent color"
                />
                <input
                  type="text"
                  value={accent}
                  onChange={(event) => {
                    setAccent(event.target.value);
                    if (accentError) setAccentError(false);
                  }}
                  onBlur={commitAccent}
                  onKeyDown={(event) => {
                    if (event.key === "Enter") commitAccent();
                  }}
                  spellCheck={false}
                  placeholder="#f5c400"
                  aria-label="Accent color hex"
                  aria-invalid={accentError}
                  maxLength={7}
                  className="accent-hex"
                />
                {accentError && (
                  <p className="setting-error">
                    <AlertIcon size={13} /> Use a hex color like #f5c400.
                  </p>
                )}
              </div>
              <p className="setting-hint">
                Paints live bands, Clip now, focus, and highlights. Text accent
                adjusts automatically to stay readable in both themes.
              </p>
            </div>
          </section>

          <section id="settings-clipping" className="settings-section">
            <h3 className="settings-heading">Clips &amp; buffer</h3>

            <div className="field">
              <span className="field-label" id="clip-mode-label">
                Clip mode
              </span>
              <div className="segmented" role="group" aria-labelledby="clip-mode-label">
                {(["local-only", "both", "twitch-only"] as ClipMode[]).map((mode) => (
                  <button
                    key={mode}
                    type="button"
                    className={config.clip_mode === mode ? "selected" : ""}
                    onClick={() => onUpdate((current) => ({ ...current, clip_mode: mode }))}
                    aria-pressed={config.clip_mode === mode}
                  >
                    {mode === "local-only"
                      ? "Local only"
                      : mode === "both"
                        ? "Both"
                        : "Twitch only"}
                  </button>
                ))}
              </div>
              <p className="setting-hint hint-with-icon">
                <InfoIcon size={13} />
                <span>{CLIP_MODE_HINTS[config.clip_mode]}</span>
              </p>
            </div>

            {!isTwitchOnly && (
              <>
                <div className="field">
                  <label className="field-label" htmlFor="output-dir">
                    Output folder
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

                <div className="settings-grid-2">
                  <div className="field">
                    <label className="field-label" htmlFor="quality">
                      Stream quality
                    </label>
                    <div className="select-shell">
                      <select
                        id="quality"
                        value={config.quality}
                        onChange={(event) => setQuality(event.target.value as Quality)}
                      >
                        <option value="source">Source (best)</option>
                        <option value="720p">720p</option>
                        <option value="480p">480p</option>
                      </select>
                      <ChevronDownIcon size={14} />
                    </div>
                  </div>

                  <div className="field">
                    <label className="field-label" htmlFor="buffer-seconds">
                      Buffer size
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
                    {bufferError ? (
                      <p className="setting-error">
                        <AlertIcon size={13} /> Use a value between {minimumBuffer} and 600.
                      </p>
                    ) : (
                      <p className="setting-hint">
                        At least {minimumBuffer}s to cover your longest hotkey.
                      </p>
                    )}
                  </div>
                </div>
              </>
            )}
          </section>

          <div className="settings-split">
            <section id="settings-feedback" className="settings-section settings-subpanel">
              <div className="subpanel-head">
                <span className="tile tile-feedback" aria-hidden="true">
                  <BellPict size={16} />
                </span>
                <h3>Feedback</h3>
              </div>
              <Toggle
                label="Desktop notification"
                checked={config.notifications}
                onChange={(notifications) =>
                  onUpdate((current) => ({ ...current, notifications }))
                }
              />
              <Toggle
                label="Confirmation sound"
                checked={config.sound}
                onChange={(sound) => onUpdate((current) => ({ ...current, sound }))}
              />
              <div className="field">
                <label className="field-label" htmlFor="sound-volume">
                  Sound volume
                </label>
                <div className="volume-row">
                  <input
                    id="sound-volume"
                    type="range"
                    min="0"
                    max="100"
                    step="1"
                    value={Math.round((config.sound_volume ?? 0.6) * 100)}
                    onChange={(event) => {
                      const v = Math.max(0, Math.min(100, Number(event.target.value))) / 100;
                      onUpdate((current) => ({ ...current, sound_volume: v }));
                    }}
                    aria-label="Confirmation sound volume"
                    disabled={!config.sound}
                  />
                  <span className="volume-value">
                    {Math.round((config.sound_volume ?? 0.6) * 100)}%
                  </span>
                </div>
                <p className="setting-hint">
                  Volume for the clip confirmation sound (applies to both local and
                  official Twitch clips).
                </p>
              </div>
              <div className="field">
                <label className="field-label" htmlFor="clip-sound">
                  Clip sound file
                </label>
                <div className="folder-row">
                  <input
                    id="clip-sound"
                    type="text"
                    value={soundFile}
                    readOnly
                    spellCheck={false}
                    placeholder="Built-in chime"
                    aria-label="Clip sound file"
                  />
                  <button
                    type="button"
                    className="ghost-button"
                    onClick={browseClipSound}
                    title="Choose a WAV, MP3, FLAC, OGG or MP4 sound"
                  >
                    <FolderIcon size={14} />
                    Choose
                  </button>
                  <button
                    type="button"
                    className="ghost-button small"
                    onClick={previewClipSound}
                    disabled={!config.sound && !soundFile}
                    title="Play the selected sound"
                  >
                    <VolumeIcon size={13} />
                    Play
                  </button>
                  <button
                    type="button"
                    className="ghost-button small"
                    onClick={resetClipSound}
                    disabled={!soundFile}
                    title="Use the built-in chime"
                  >
                    <CloseIcon size={13} />
                    Reset
                  </button>
                </div>
                {previewError && (
                  <p className="setting-error">
                    <AlertIcon size={13} /> {previewError}
                  </p>
                )}
                <p className="setting-hint">
                  Any WAV, MP3, FLAC, OGG or MP4 file. The built-in chime is used
                  when none is chosen.
                </p>
              </div>
            </section>

            <section id="settings-system" className="settings-section settings-subpanel">
              <div className="subpanel-head">
                <span className="tile tile-system" aria-hidden="true">
                  <MonitorPict size={16} />
                </span>
                <h3>System</h3>
              </div>
              <Toggle
                label="Start with system"
                checked={config.start_with_system}
                onChange={(start_with_system) =>
                  onUpdate((current) => ({ ...current, start_with_system }))
                }
              />
              <Toggle
                label="Minimize to tray"
                checked={config.minimize_to_tray}
                onChange={(minimize_to_tray) =>
                  onUpdate((current) => ({ ...current, minimize_to_tray }))
                }
              />
            </section>
          </div>

          <section id="settings-twitch" className="settings-section">
            <TwitchLogin
              config={config}
              status={twitchStatus}
              loginResult={twitchLoginResult}
              onUpdate={onUpdate}
              onLogin={onTwitchLogin}
              onLogout={onTwitchLogout}
            />
          </section>

          <section id="settings-hotkeys" className="settings-section">
            <HotkeyEditor
              hotkeys={config.hotkeys}
              clipMode={config.clip_mode}
              conflicts={conflicts}
              onBinding={onHotkeyBinding}
              onSeconds={onHotkeySeconds}
              onEnabled={onHotkeyEnabled}
              onAdd={onAddHotkey}
              onRemove={onRemoveHotkey}
              embedded
            />
          </section>
        </div>
      </div>
    </div>
  );
}
