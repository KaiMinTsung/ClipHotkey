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

/** A button that captures the next non-modifier keypress as a Tauri shortcut. */
export default function KeyCaptureInput({
  value,
  onChange,
  label,
}: KeyCaptureInputProps) {
  const [capturing, setCapturing] = useState(false);

  useEffect(() => {
    if (!capturing) return;

    const onKeyDown = (event: KeyboardEvent) => {
      event.preventDefault();
      event.stopPropagation();
      if (event.key === "Escape") {
        setCapturing(false);
        return;
      }
      const name = keyName(event);
      if (!name) return;

      const parts: string[] = [];
      if (event.ctrlKey) parts.push("Ctrl");
      if (event.altKey) parts.push("Alt");
      if (event.shiftKey) parts.push("Shift");
      if (event.metaKey) parts.push("Meta");
      parts.push(name);
      onChange(parts.join("+"));
      setCapturing(false);
    };

    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [capturing, onChange]);

  return (
    <button
      type="button"
      className={`key-capture${capturing ? " is-capturing" : ""}`}
      onClick={() => setCapturing(true)}
      aria-label={label}
      title="Click, then press your new key combination (Esc to cancel)"
    >
      {capturing ? "Press a key…" : value || "Unassigned"}
    </button>
  );
}
