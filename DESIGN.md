# Design — ClipHotkey

## World

A **broadcast control surface**, not a card deck or marketing site. ClipHotkey
is an operate-mode desktop utility: the user scans several Twitch channels at
once, needs to know instantly which are live and how much buffer each holds,
and must trust that a global hotkey clips the selected channel. Precision and
restraint are the ambition — status before decoration, every panel earning its
place by functional priority, and nothing decorative competing with the data.

## Composition

- **Primary + rail.** Monitored channels fill the wide left column (add field,
  hotkey legend, live rows with buffer meters); a right rail stacks global
  hotkeys and recent clips. Stacks into one column below 900px viewports.
- **Flat blocks divided by hairlines.** Sections are flat blocks separated by
  1px translucent hairline rules, not floating rounded cards with drop shadows
  or gradients. No card is ever nested inside another card.
- **One rationed accent.** Signal orange `#ff5a1f` appears only where the UI
  has something to say — the primary action, selection, focus, and active
  state. Everything else is near-black, white, or a muted status hue.
- **Type is the hierarchy.** Uppercase wide-tracked meta-labels (`0.14em`
  letter-spacing) recur as section labels; 13px/500 row labels; 11px muted
  secondary; tabular monospace for seconds and paths; 20px/650 page titles.
  Single family (Segoe UI/system-ui) plus monospace for data — hierarchy from
  scale and weight, never a second face. No kickers, eyebrow labels, section
  numbers, or marketing subtitles.
- **Density is the feature.** Compact rows, tight padding, a screen that fits
  one more row of real data beats one with more air.

## Tokens

Dark (default) and light themes share semantic names under
`[data-theme="dark"|"light"]`.

| Token | Dark | Light | Use |
| --- | --- | --- | --- |
| `--bg` | `#0a0a0a` | `#fafafa` | window background |
| `--surface` | `#111111` | `#ffffff` | raised surfaces |
| `--surface-2` | `#1a1a1a` | `#f5f5f5` | inputs, hover |
| `--border` | `rgba(255,255,255,0.06)` | `rgba(0,0,0,0.06)` | section dividers |
| `--border-strong` | `rgba(255,255,255,0.12)` | `rgba(0,0,0,0.12)` | control borders |
| `--border-active` | `rgba(249,115,22,0.4)` | `rgba(249,115,22,0.4)` | active/focus border |
| `--text` | `#fafafa` | `#1a1a1a` | primary text |
| `--text-2` | `#a1a1aa` | `#71717a` | secondary text |
| `--text-3` | `#808088` | `#808088` | meta labels |
| `--accent` | `#ff5a1f` | `#f97316` | primary action, selection, focus |
| `--live` | `#ef4444` | `#dc2626` | live tally, error |
| `--buffer` | `#22c55e` | `#059669` | buffering, healthy progress |
| `--warn` | `#eab308` | `#d97706` | reconnecting, connecting |
| `--ok` | `#22c55e` | `#16a34a` | success, saved |

Radius: 3px controls, 0px blocks. Font: Segoe UI / system-ui for UI,
`ui-monospace` + Cascadia Code for numbers and paths.

## Surfaces

- **Header:** wordmark, compact dependency status (dot + "Ready"/"Setup"),
  theme toggle, and the primary "Clip now" action with its keychip.
- **Channels block:** add field, hotkey legend, and channel rows. Each row
  shows the active-channel radio, name, status chip (label + dot), buffered
  seconds with progress bar, and a reason line when state is not buffering.
- **Hotkeys block:** each row holds the capture chip, seconds field, enable
  switch, conflict warning when applicable, and remove.
- **Recent clips block:** list rows with a thumbnail placeholder on leave,
  channel/name/time, and play/rename/delete actions on hover.
- **Settings block:** stacked sections (Theme, Clips & buffer, Feedback,
  System, Twitch sign-in, Hotkeys) using the same segmented-control and
  toggle primitives; mode-specific hint text for clip mode, buffer size clamped
  to cover the longest hotkey plus 15 seconds.
- **Empty states:** honest copy ("No channels yet," "No clips yet") with no
  fabricated data.
- **Toasts:** fixed bottom-right, success/error/info, auto-dismiss, compact
  dismiss button.

## Accessibility & motion

- Readable contrast in both themes (≥4.5:1 body), visible `:focus-visible`
  rings from the accent color, text labels alongside status colors.
- One authored moment per interaction: hover states, a toggle transition, the
  active-channel inset, and a toast entrance — exponential ease-out from an
  already-visible default, honoring `prefers-reduced-motion`.
- Browser surfaces themed from the palette: selection, caret, custom scrollbars,
  focus rings.

## Craft floor

Verified against the built result: contrast ≥4.5:1 body / ≥3:1 large text,
flat surfaces with depth via 1px translucent borders and border-color lift on
hover (no drop shadows), tight groups with generous section separation, body
measure 65–75ch, display max 6rem, tracking floor -0.04em, hover/disabled/
loading/error/empty states covered, selection/caret/scrollbars/focus rings
themed, copy in the product's own language, and every brief requirement present
and findable within seconds.
