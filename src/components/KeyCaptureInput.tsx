import { useEffect, useState } from "react";

interface KeyCaptureInputProps {
  value: string;
  onChange: (binding: string) => void;
  label: string;
}

const MODIFIER_KEYS = new Set(["Control", "Shift", "Alt", "Meta"]);

function keyName(event: KeyboardEvent): string | null {
  const key = event.key;
  if (MODIFIER_KEYS.has(key)) return null;
  if (key === " ") return "Space";
  if (/^F\d{1,2}$/.test(key)) return key;
  if (key.length === 1) return key.toUpperCase();
  return key;
}

function isFunctionKey(name: string): boolean {
  const match = /^F(\d{1,2})$/.exec(name);
  return Boolean(match && Number(match[1]) >= 1 && Number(match[1]) <= 24);
}

/** A button that captures the next non-modifier keypress as a Tauri shortcut. */
export default function KeyCaptureInput({
  value,
  onChange,
  label,
}: KeyCaptureInputProps) {
  const [capturing, setCapturing] = useState(false);
  const [hint, setHint] = useState(false);

  useEffect(() => {
    if (!capturing) return;

    const onKeyDown = (event: KeyboardEvent) => {
      event.preventDefault();
      event.stopPropagation();
      if (event.key === "Escape") {
        setCapturing(false);
        setHint(false);
        return;
      }
      const name = keyName(event);
      if (!name) return;

      const strongModifier = event.ctrlKey || event.altKey || event.metaKey;
      // A global hotkey must not hijack a bare letter while the user types in
      // another app: require Ctrl/Alt/Super, or a function key on its own.
      if (!strongModifier && !isFunctionKey(name)) {
        setHint(true);
        return;
      }

      const parts: string[] = [];
      if (event.ctrlKey) parts.push("Ctrl");
      if (event.altKey) parts.push("Alt");
      if (event.shiftKey) parts.push("Shift");
      if (event.metaKey) parts.push("Super");
      parts.push(name);
      onChange(parts.join("+"));
      setCapturing(false);
      setHint(false);
    };

    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [capturing, onChange]);

  return (
    <span className="key-capture-field">
      <button
        type="button"
        className={`key-capture${capturing ? " is-capturing" : ""}`}
        onClick={() => {
          setHint(false);
          setCapturing(true);
        }}
        aria-label={label}
        title="Click, then press your new key combination (Esc to cancel)"
      >
        {capturing ? "Press a key…" : value || "Unassigned"}
      </button>
      {capturing && (
        <span className="key-capture-hint" role="status">
          {hint
            ? "Add Ctrl, Alt or Super, or pick F1–F24."
            : "Hold Ctrl, Alt or Super, or press F1–F24."}
        </span>
      )}
    </span>
  );
}
