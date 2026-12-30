import { useEffect, useState } from "react";
import type { ClipMode, HotkeyConfig } from "../types";
import { AlertIcon, PlusIcon, TrashIcon } from "./Icons";
import KeyCaptureInput from "./KeyCaptureInput";

function SecondsInput({
  seconds,
  label,
  onCommit,
}: {
  seconds: number;
  label: string;
  onCommit: (seconds: number) => void;
}) {
  const [draft, setDraft] = useState(String(seconds));

  useEffect(() => setDraft(String(seconds)), [seconds]);

  const commit = () => {
    const value = Number(draft);
    if (draft.trim() === "" || !Number.isFinite(value)) {
      setDraft(String(seconds));
      return;
    }
    const clamped = Math.max(10, Math.min(120, Math.round(value)));
    setDraft(String(clamped));
    if (clamped !== seconds) onCommit(clamped);
  };

  return (
    <label className="seconds-field">
      <input
        type="number"
        min={10}
        max={120}
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
        onBlur={commit}
        onKeyDown={(event) => {
          if (event.key === "Enter") commit();
        }}
        aria-label={label}
      />
      <span>sec</span>
    </label>
  );
}

interface HotkeyEditorProps {
  hotkeys: HotkeyConfig[];
  clipMode?: ClipMode;
  conflicts: string[];
  onBinding: (id: string, binding: string) => void;
  onSeconds: (id: string, seconds: number) => void;
  onEnabled: (id: string, enabled: boolean) => void;
  onAdd: () => void;
  onRemove: (id: string) => void;
  embedded?: boolean;
}

export default function HotkeyEditor({
  hotkeys,
  clipMode,
  conflicts,
  onBinding,
  onSeconds,
  onEnabled,
  onAdd,
  onRemove,
  embedded = false,
}: HotkeyEditorProps) {
  const isTwitchOnly = clipMode === "twitch-only";
  const armedCount = hotkeys.filter((hotkey) => hotkey.enabled).length;

  const list =
    hotkeys.length === 0 ? (
      <p className="empty-inline">
        {embedded ? "No hotkeys yet." : "No hotkeys yet — add one to clip without leaving your game."}
      </p>
    ) : (
      <ul className="hotkey-list">
        {hotkeys.map((hotkey) => {
          const hasConflict = conflicts.includes(hotkey.id);
          return (
            <li
              key={hotkey.id}
              className={`hotkey-row${hasConflict ? " has-conflict" : ""}${hotkey.enabled ? "" : " is-disabled"}`}
            >
              <label className="switch" title={hotkey.enabled ? "Disable" : "Enable"}>
                <input
                  type="checkbox"
                  checked={hotkey.enabled}
                  onChange={(event) => onEnabled(hotkey.id, event.target.checked)}
                  aria-label={`Enable ${hotkey.binding || hotkey.id}`}
                />
                <span className="switch-track" aria-hidden="true" />
              </label>

              <KeyCaptureInput
                value={hotkey.binding}
                onChange={(binding) => onBinding(hotkey.id, binding)}
                label={`Rebind ${hotkey.binding || hotkey.id}`}
              />

              {isTwitchOnly ? (
                <span className="clip-length-note">Twitch picks length</span>
              ) : (
                <SecondsInput
                  seconds={hotkey.seconds}
                  label={`Clip length for ${hotkey.binding || hotkey.id}`}
                  onCommit={(seconds) => onSeconds(hotkey.id, seconds)}
                />
              )}

              {hasConflict && (
                <p className="conflict-warning">
                  <AlertIcon size={13} />
                  <span>Same key as another enabled hotkey.</span>
                </p>
              )}

              <button
                type="button"
                className="icon-button danger"
                onClick={() => onRemove(hotkey.id)}
                aria-label={`Remove hotkey ${hotkey.binding || hotkey.id}`}
                title="Remove hotkey"
              >
                <TrashIcon size={15} />
              </button>
            </li>
          );
        })}
      </ul>
    );

  if (embedded) {
    return (
      <div className="hotkey-embed">
        <div className="settings-subhead">
          <h3>Hotkeys</h3>
          <button type="button" className="ghost-button small" onClick={onAdd}>
            <PlusIcon size={14} />
            Add hotkey
          </button>
        </div>
        {list}
      </div>
    );
  }

  return (
    <section className="panel hotkeys-panel" aria-labelledby="hotkeys-heading">
      <div className="panel-head">
        <h2 id="hotkeys-heading" className="panel-title">
          Hotkeys
        </h2>
        <span className="panel-meta">
          {armedCount} armed
        </span>
        <button type="button" className="ghost-button small panel-action" onClick={onAdd}>
          <PlusIcon size={14} />
          Add
        </button>
      </div>
      {list}
    </section>
  );
}
