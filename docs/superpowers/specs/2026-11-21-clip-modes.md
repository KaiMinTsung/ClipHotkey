# Clip Modes Design

**Goal:** Let the user choose what a clip hotkey saves, with an explicit three-way toggle.

## Modes

| Mode | Rolling buffer | Local MP4 | Official Twitch clip |
| --- | --- | --- | --- |
| `local-only` (default) | yes | yes | no |
| `both` | yes | yes | yes |
| `twitch-only` | no | no | yes |

## Rules

- Selecting `twitch-only` stops all ffmpeg/streamlink segment capture and removes the buffer meter from the channel list. No local MP4 is written and no `clip-saved` event is emitted.
- `local-only` and `both` keep today's behavior exactly. In `both`, an official-clip failure never invalidates the already-saved local MP4.
- `twitch-only` requires an active channel, a configured Client ID, and an unexpired OAuth token with `clips:edit`. Failures surface as error toasts; success surfaces as an info toast with the clip URL.
- Twitch chooses the clip length in `twitch-only`. The per-hotkey 10–120s duration applies only to local MP4s, so the UI must not imply it is honored in `twitch-only`.
- The dependency/setup banner and header "Tools ready / Setup needed" chip apply only to buffering modes. `twitch-only` shows sign-in state instead.
- Existing config migration: `create_twitch_clip: true` becomes `both`; `false` or absent becomes `local-only`.
- Preserve the existing broadcast-control-surface UI identity. No redesign.
