# Design — ClipHotkey

## World

A **broadcast control surface**, not a marketing site. ClipHotkey is an
operate-mode desktop utility: the user scans several channels at once, needs
to know instantly which are live and how much buffer is available, and must
never be misled into thinking an offline channel is clippable. Precision and
restraint are the ambition. The user confirmed a multi-channel curator as the
primary user, with live + buffer coverage foregrounded and errors/offline
reasons unmistakable.

## Principles

- Status before decoration. Color is supported by text labels and icons; no
  state is communicated by color alone.
- Dense but calm. Rows are compact, numerals are monospaced and tabular, and
  the only "alarm" color is reserved for error/offline or the live tally.
- Local-first honesty. Empty states say there are no channels yet; no
  placeholder channel data, fake thumbnails, or invented metrics.

## Tokens

Dark (default) and light themes share semantic names under
`[data-theme="dark"|"light"]`.

| Token | Dark | Light | Use |
| --- | --- | --- | --- |
| `--bg` | `#0d1017` | `#f4f6fa` | window background |
| `--panel` | `#151a24` | `#ffffff` | cards, rows |
| `--panel-2` | `#1c2330` | `#eef1f7` | inputs, hover |
| `--border` | `#2a3342` | `#dbe1ec` | dividers |
| `--text` | `#e8edf5` | `#172033` | primary text |
| `--text-2` | `#9aa8bd` | `#59677e` | secondary text |
| `--text-3` | `#66748a` | `#8793a7` | muted labels |
| `--accent` | `#6d8cff` | `#3f63e8` | selection, focus, links |
| `--live` | `#ff4d5e` | `#d92c40` | live tally, error |
| `--buffer` | `#2dd4bf` | `#0f9e8b` | buffering, healthy progress |
| `--warn` | `#f5a524` | `#b97406` | reconnecting, connecting |
| `--ok` | `#3ddc97` | `#149e68` | success, saved |

Radius: 10px cards, 7px controls, 999px chips. Font: Inter / Segoe UI for UI,
`ui-monospace` + Cascadia Code for numbers and hotkey chips.

## First surface (main window)

Header: wordmark + product role, dependency chip, theme toggle. Toolbar:
channel input with add action and a hotkey legend derived from config (e.g.
`F9 · 30s`). Channel rows: state chip (text + dot), channel name, buffered
seconds (`NNs / NNNs`) with a progress bar, active-channel radio, remove
button, and an always-visible reason line whenever state is not `buffering`.
Toasts: fixed bottom-right, success/error/info, auto-dismiss after 5s.

Empty state: "No channels yet — add a Twitch channel above to start
buffering." No fabricated data.

## Future surfaces

Settings, clips gallery, and OAuth flows must inherit these tokens and the
status-before-decoration rule. The gallery adds thumbnails but keeps the same
row/chip grammar; settings uses the same panel/control primitives.
