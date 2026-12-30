# Design — ClipHotkey

<!-- impeccable:design-map -->
<!-- SEED: established with the user before implementation; re-run /impeccable document once there's code to capture the actual tokens and components. -->

## Colors

Dark is the default; both themes share semantic names under `[data-theme="dark"|"light"]`.

| Token | Dark | Light | Use |
| --- | --- | --- | --- |
| `--bg` | `#0e0e0c` | `#f4f2ec` | window ground |
| `--ground` | `#0e0e0c` | `#f4f2ec` | overall ground |
| `--surface` | `#171715` | `#ffffff` | panels, cards |
| `--surface-2` | `#1e1d1a` | `#faf8f2` | input backgrounds |
| `--surface-3` | `#262520` | `#f0eee6` | subtle elevation |
| `--ink` | `#f4f2ec` | `#111111` | primary text |
| `--ink-muted` | `#a9a69c` | `#5c594f` | secondary text |
| `--ink-faint` | `#8f8c83` | `#6b685f` | faint labels |
| `--rule` | `#2b2a25` | `#dcd9cf` | 1px hairlines |
| `--rule-strong` | `#45423a` | `#b8b4a6` | 1px strong rules |
| `--accent` | `#f5c400` | `#f5c400` | live bands, focal action |
| `--on-accent` | `#111111` | `#111111` | text on accent fill |
| `--accent-ink` | `#f5c400` | `#7a6300` | accent text on theme ground |
| `--accent-soft` | `rgba(245,196,0,0.18)` | `rgba(245,196,0,0.2)` | soft accent |
| `--accent-line` | `rgba(245,196,0,0.55)` | `#7a6300` | focus/selection line |
| `--focus-ring` | `#f5c400` | `#111111` | focus outline |
| `--selection-bg` | `#f5c400` | `#111111` | selection background |
| `--selection-fg` | `#111111` | `#111111` | selection foreground |
| `--danger` | `#c92a1d` | `#b3261e` | error states |
| `--danger-ink` | `#ffffff` | `#ffffff` | text on danger |
| `--danger-text` | `#ff9c90` | `#a3211a` | error copy |
| `--ok-text` | `#8fd19a` | `#1f6b32` | success/ok |
| `--ground-2` | `#121210` | `#efede5` | secondary ground |

## Typography

- **Display Font:** Fira Sans, "Segoe UI", system-ui, -apple-system, sans-serif (700/800, sentence-case, 26px sign titles)
- **Body Font:** system-ui, -apple-system, sans-serif (14px base, 1.45 line-height)
- **Mono Font:** JetBrains Mono, ui-monospace, "Cascadia Mono", Consolas, monospace (timecodes, hotkey caps, counters, tabular numerals)
- **Label Font:** JetBrains Mono, 9.5–11px, uppercase, letter-spacing 0.05–0.1em

## Layout

- **Topbar:** 64px sticky bar, brand mark "CH", workspace nav, add-channel field, tools-status chip, Clip now primary action with yellow keycap, theme toggle, window controls. Tauri drag region; decorations: false.
- **Main column:** Sign bands stacked flex, each 92px min height, gap 10px. Summary band full width showing "Channels N monitored → M live Buffer mm:ss". Individual bands: state plaque left, channel name + message center, mono readout + pictogram tile right, tick-ruled buffer scale bottom.
- **Rail (340px):** Hotkeys card (list with enable switch, seconds field, conflict warning, remove) + Recent clips card (thumbnail/channel-initial, channel name, time, play/rename/delete, folder action). Below 1080px becomes two-column row under channels.
- **Settings:** Signed yellow header, directory nav on left, standard control sections (Appearance, Clips & buffer, Feedback, System, Twitch sign-in, Hotkeys). Both themes render identically with inverted pigments.

## Elevation & Depth

- **Flat-by-default:** Surfaces are flat at rest. No offset shadows outside neobrutalist worlds.
- **1px lift** on :focus-visible, :hover of interactive, and active state of buttons/chips — `0 1px 2px rgba(0,0,0,0.08)` in dark, `0 1px 2px rgba(0,0,0,0.04)` in light.
- **Toggle/knob** state change: `background: var(--accent)` / `transform: translateX(16px)` / `background: var(--on-accent)` when checked.

## Components

- **Sign band:** grid 3-col: state plaque (196px), channel name+message (1fr), mono readout+tile (104px) + bottom tick scale. Borders: 1px var(--rule), corners 2px. Live band: var(--accent) ground, var(--on-accent) fg. Error band: var(--danger) ground, var(--danger-ink) fg. Target band inverts per theme.
- **Topbar brand:** CH tile 34px × 34px, black on accent fill. Wordmark 22px Fira Sans 800 sentence-case.
- **Hotkey chip:** mono Fira Mono kbd, accent bg, on-accent fg, 2px radius, Esc to cancel, Ctrl+Alt+Super required for global.
- **Toggle switch:** 30×18 track, 18px knob, accent fill / on-accent knob when checked. Flat at rest.
- **Recent clip card:** 72×72 thumbnail (16:10), channel monogram, name, time, play/rename/delete buttons. Grid: thumb|name+time|actions.
- **Input field:** 1px var(--rule) border, var(--surface-2) bg, 2px radius, var(--ink) fg, var(--accent-ink) on focus. 6-digit hex fallback for accent picker.
- **Settings signed header:** yellow background, black text, 2px rule bottom, 30px height, gear icon 22px left, h2 "Settings" 24px 700, mono sub-text "Changes save automatically" 10px 600.

## Do's and Don'ts

### Do:
- Use yellow `#f5c400` only on live bands, Clip now, and numeric readout — never as a general accent.
- Invert the target band per theme: black on light, paper-white on dark — and have it persist when the target is Error.
- Use Fira Sans 700/800 for sign titles in sentence-case, JetBrains Mono for timecodes/hotkey caps/counters with tabular numerals.
- Keep the tick-ruled buffer scale at the bottom of each channel band, 10% steps, no other gradients.
- Keep Settings as a signed yellow directory of standard controls, both themes rendering identically with inverted pigments.
- Keep the split-flap 180ms rotateX ease-out state-word flip, disabled under `prefers-reduced-motion`.

### Don't:
- Use yellow as a general-purpose accent color; it is rationed.
- Carry gradient text, decorative glass/blur, or hard offset shadows outside a neobrutalist world.
- Place the target band's pigment the same as the live band — it must invert per theme.
- Use system display faces or emoji icons anywhere in the UI.
- Omit the tick-scale on the buffer readout or replace it with a flat progress bar.
- Let Settings contain glass panels, cards-inside-cards, or backdrop-blur effects.

## Map

`src/devMock.ts`

Full: `.impeccable/design-full.md` (read a section when you need its detail)
