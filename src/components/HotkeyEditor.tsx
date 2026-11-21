import type { ClipMode, HotkeyConfig } from "../types";
import { AlertIcon, PlusIcon, TrashIcon } from "./Icons";
import KeyCaptureInput from "./KeyCaptureInput";

interface HotkeyEditorProps {
  hotkeys: HotkeyConfig[];
  clipMode?: ClipMode;
  conflicts: string[];
  onBinding: (id: string, binding: string) => void;
  onSeconds: (id: string, seconds: number) => void;
  onEnabled: (id: string, enabled: boolean) => void;
  onAdd: () => void;
  onRemove: (id: string) => void;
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
}: HotkeyEditorProps) {
  const isTwitchOnly = clipMode === "twitch-only";
  return (
    <section className="settings-panel" aria-labelledby="hotkeys-heading">
      <div className="panel-head">
        <div>
          <h2 id="hotkeys-heading">Global hotkeys</h2>
          <p className="panel-subtitle">
            {isTwitchOnly
              ? "Hotkeys trigger an official clip; Twitch chooses its length."
              : "Save the last N seconds while another window has focus."}
          </p>
        </div>
        <button type="button" className="ghost-button" onClick={onAdd}>
          <PlusIcon />
          Add
        </button>
      </div>

      {hotkeys.length === 0 ? (
        <p className="empty-inline">No hotkeys configured. Add one to start clipping.</p>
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
                    onChange={(event) =>
                      onEnabled(hotkey.id, event.target.checked)
                    }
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
                  <label className="seconds-field">
                    <input
                      type="number"
                      min={10}
                      max={120}
                      value={hotkey.seconds}
                      onChange={(event) => {
                        if (event.target.value === "") return;
                        onSeconds(hotkey.id, Number(event.target.value));
                      }}
                      aria-label={`Clip length for ${hotkey.binding || hotkey.id}`}
                    />
                    <span>sec</span>
                  </label>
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
                  <TrashIcon />
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
