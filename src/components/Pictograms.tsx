/**
 * Heavy signage pictograms for the Terminal Signage world.
 * These are authored, tile-filling SVG marks (bold strokes, filled shapes)
 * for the world-grammar tiles: channel state target, clip action arrow,
 * film, bell, gear, monitor, and key.
 */

import type { ReactNode } from "react";

interface PictogramProps {
  size?: number;
}

function Svg({ size = 24, children }: PictogramProps & { children: ReactNode }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      aria-hidden="true"
      focusable="false"
      fill="none"
      stroke="currentColor"
      strokeWidth={2.5}
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {children}
    </svg>
  );
}

export function TargetPict({ size = 26 }: PictogramProps) {
  return (
    <Svg size={size}>
      <rect x="4" y="4" width="16" height="16" strokeWidth={2.5} />
      <circle cx="12" cy="12" r="7.5" />
      <circle cx="12" cy="12" r="2.5" stroke="none" fill="currentColor" />
    </Svg>
  );
}

export function ArrowRightPict({ size = 24 }: PictogramProps) {
  return (
    <Svg size={size}>
      <path d="M5 12h13" />
      <path d="M13.5 6l6 6-6 6" />
    </Svg>
  );
}

export function FilmPict({ size = 26 }: PictogramProps) {
  return (
    <Svg size={size}>
      <rect x="4" y="7" width="16" height="10" rx="1.5" />
      <path d="M4 11.5h16" />
      <path d="M8 6.5v11" />
      <path d="M16 6.5v11" />
    </Svg>
  );
}

export function BellPict({ size = 26 }: PictogramProps) {
  return (
    <Svg size={size}>
      <path d="M12 3a5 5 0 0 1 5 5c0 2.8-.9 4.4-2.2 6.4h-5.6c-1.3-2-2.2-3.6-2.2-6.4A5 5 0 0 1 12 3z" />
      <rect x="8.5" y="16" width="7" height="3.5" rx="1" stroke="none" fill="currentColor" />
    </Svg>
  );
}

export function GearPict({ size = 26 }: PictogramProps) {
  return (
    <Svg size={size}>
      <path d="M12 2.5v3.5M12 18v3.5M2.5 12h3.5M18.5 12h3.5M5 5h3.5M16 16h3.5M19 5h-3.5M7 16h-3.5" />
      <circle cx="12" cy="12" r="4" stroke="none" fill="currentColor" />
    </Svg>
  );
}

export function MonitorPict({ size = 26 }: PictogramProps) {
  return (
    <Svg size={size}>
      <rect x="3" y="4" width="18" height="13" rx="1.5" />
      <path d="M3 17.5h18" />
      <path d="M8 7h8" />
      <path d="M8 10h5" />
      <path d="M8 13h5" />
    </Svg>
  );
}

export function KeyPict({ size = 26 }: PictogramProps) {
  return (
    <Svg size={size}>
      <circle cx="15.5" cy="7.5" r="4" />
      <path d="M11 11.5 19 19" />
      <rect x="10.5" y="11.5" width="3.5" height="3.5" rx="0.5" stroke="none" fill="currentColor" />
    </Svg>
  );
}
