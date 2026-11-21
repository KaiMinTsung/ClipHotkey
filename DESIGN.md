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
  1px hairline rules, not floating rounded cards with drop shadows or gradients.
- **One energetic hue.** Signal orange `#ff5a1f` carries the primary action,
  selection, and focus; status stays semantic (live red, buffer teal, warn
  amber, ok green) and is always paired with a text label so no state is
  communicated by color alone.
- **Type is the hierarchy.** 13px/500 row labels, 11px muted secondary text,
  tabular monospace for seconds and paths, 20px/650 page titles. No kickers,
  eyebrow labels, section numbers, or marketing subtitles. Controls name their
  action; errors name the problem and recovery.

## Tokens

Dark (default) and light themes share semantic names under
`[data-theme="dark"|"light"]`.

| Token | Dark | Light | Use |
| --- | --- | --- | --- |
| `--bg` | `#0e0f11` | `#f6f6f4` | window background |
| `--surface` | `#16171a` | `#ffffff` | raised surfaces |
| `--surface-2` | `#1e2024` | `#f0f0ee` | inputs, hover |
| `--border` | `#26282d` | `#dbdbd7` | section dividers |
| `--border-strong` | `#36393f` | `#c2c2bd` | control borders |
| `--text` | `#eceef1` | `#16171a` | primary text |
| `--text-2` | `#b0b6bf` | `#4c5158` | secondary text |
| `--text-3` | `#878d96` | `#64696f` | muted labels |
| `--accent` | `#ff5a1f` | `#e8490f` | primary action, selection, focus |
| `--live` | `#ff5157` | `#d92c40` | live tally, error |
| `--buffer` | `#34d3c0` | `#0f9e8b` | buffering, healthy progress |
| `--warn` | `#f0a92c` | `#b06f06` | reconnecting, connecting |
| `--ok` | `#3ddc97` | `#149e68` | success, saved |

Radius: 6px blocks, 4px controls, 999px toggles/chips. Font: Segoe UI /
system-ui for UI, `ui-monospace` + Cascadia Code for numbers and paths.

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
shadows carry offset and soft blur only where used sparingly (none here by
design), tight groups with generous section separation, body measure 65–75ch,
display max 6rem, tracking floor -0.04em, hover/disabled/loading/error/empty
states covered, selection/caret/scrollbars/focus rings themed, copy in the
product's own language, and every brief requirement present and findable within
seconds.
