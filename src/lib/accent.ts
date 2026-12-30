/// Derive the Terminal Signage palette from a single user accent hex.
/// The accent paints the live sign bands and focal controls; `--on-accent`
/// is the ink that stays readable on top of it, while `--accent-ink` is the
/// accent pushed toward ink so accent-colored text keeps 4.5:1 contrast on
/// the current theme's ground (both dark and light).

export interface Rgb {
  r: number;
  g: number;
  b: number;
}

export function hexRgb(hex: string): Rgb | null {
  const h = hex.trim().replace(/^#/, "");
  if (!/^([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/.test(h)) return null;
  const expanded = h.length === 3 ? h.split("").map((c) => c + c).join("") : h;
  return {
    r: parseInt(expanded.slice(0, 2), 16),
    g: parseInt(expanded.slice(2, 4), 16),
    b: parseInt(expanded.slice(4, 6), 16),
  };
}

export function rgbToHex(r: number, g: number, b: number): string {
  return (
    "#" +
    [r, g, b]
      .map((v) => Math.max(0, Math.min(255, Math.round(v))).toString(16).padStart(2, "0"))
      .join("")
  );
}

export function luminance(r: number, g: number, b: number): number {
  const s = [r, g, b].map((c) => {
    const n = c / 255;
    return n <= 0.03928 ? n / 12.92 : Math.pow((n + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * s[0]! + 0.7152 * s[1]! + 0.0722 * s[2]!;
}

export function clamp(v: number): number {
  return Math.max(0, Math.min(255, v));
}

export function contrastRatio(a: Rgb, b: Rgb): number {
  const la = luminance(a.r, a.g, a.b);
  const lb = luminance(b.r, b.g, b.b);
  const lighter = Math.max(la, lb);
  const darker = Math.min(la, lb);
  return (lighter + 0.05) / (darker + 0.05);
}

function mix(a: Rgb, b: Rgb, t: number): Rgb {
  return {
    r: a.r + (b.r - a.r) * t,
    g: a.g + (b.g - a.g) * t,
    b: a.b + (b.b - a.b) * t,
  };
}

const INK: Rgb = { r: 17, g: 17, b: 17 };
const WHITE: Rgb = { r: 255, g: 255, b: 255 };
export const DARK_GROUND = "#0e0e0c";
export const LIGHT_GROUND = "#f4f2ec";

/// Push `fg` toward black or white until it meets `min` contrast against `bg`.
export function ensureContrast(fg: Rgb, bg: Rgb, min = 4.5): Rgb {
  if (contrastRatio(fg, bg) >= min) return fg;
  const darkBg = luminance(bg.r, bg.g, bg.b) > 0.4;
  const target = darkBg ? { r: 0, g: 0, b: 0 } : WHITE;
  for (let step = 1; step <= 50; step++) {
    const mixed = mix(fg, target, step / 50);
    if (contrastRatio(mixed, bg) >= min) return mixed;
  }
  return target;
}

/// Ink for text or icons sitting directly on the accent fill.
export function onAccentInk(accent: Rgb): string {
  return contrastRatio(INK, accent) >= contrastRatio(WHITE, accent)
    ? "#111111"
    : "#ffffff";
}

/// Accent color usable as text on the theme's ground and cards.
export function readableAccentInk(hex: string, theme: string): string {
  const rgb = hexRgb(hex);
  if (!rgb) return theme === "light" ? "#7a6300" : "#f5c400";
  const ground = hexRgb(theme === "light" ? LIGHT_GROUND : DARK_GROUND) ?? { r: 244, g: 242, b: 236 };
  const surface = hexRgb(theme === "light" ? "#ffffff" : "#171715") ?? ground;
  const groundInk = ensureContrast(rgb, ground, 4.5);
  const surfaceInk = ensureContrast(rgb, surface, 4.5);
  // Pick whichever requires less movement from the raw accent.
  const moved =
    contrastRatio(groundInk, ground) >= 4.5 && contrastRatio(surfaceInk, surface) >= 4.5
      ? surfaceInk
      : groundInk;
  return rgbToHex(moved.r, moved.g, moved.b);
}

/// Applies the user accent color to `:root` so every `var(--accent*)` token
/// across the app picks it up without a rebuild.
export function applyAccentColor(hex: string): void {
  const rgb = hexRgb(hex);
  if (!rgb) return;
  const theme = document.documentElement.dataset.theme ?? "dark";
  const isLight = theme === "light";
  const root = document.documentElement;
  const accent = rgbToHex(rgb.r, rgb.g, rgb.b);
  const onAccent = onAccentInk(rgb);
  const ink = readableAccentInk(accent, theme);

  root.style.setProperty("--accent", accent);
  root.style.setProperty("--accent-rgb", `${rgb.r}, ${rgb.g}, ${rgb.b}`);
  root.style.setProperty("--on-accent", onAccent);
  root.style.setProperty("--accent-ink", ink);
  root.style.setProperty(
    "--accent-soft",
    `rgba(${rgb.r}, ${rgb.g}, ${rgb.b}, ${isLight ? "0.2" : "0.18"})`,
  );
  root.style.setProperty(
    "--accent-line",
    isLight ? ink : `rgba(${rgb.r}, ${rgb.g}, ${rgb.b}, 0.55)`,
  );
  root.style.setProperty("--focus-ring", isLight ? "#111111" : accent);
  root.style.setProperty("--selection-bg", accent);
  root.style.setProperty("--selection-fg", onAccent);
}
