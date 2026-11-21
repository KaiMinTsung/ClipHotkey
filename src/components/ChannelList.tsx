import { useState, type FormEvent } from "react";
import type { ChannelState, ChannelStatus, ClipMode, HotkeyConfig } from "../types";
import { AlertIcon, FilmIcon, PlusIcon, TrashIcon } from "./Icons";

const STATE_LABEL: Record<ChannelState, string> = {
  offline: "Offline",
  connecting: "Connecting",
  buffering: "Buffering",
  reconnecting: "Reconnecting",
  error: "Error",
};

const STATE_FALLBACK: Record<ChannelState, string> = {
  offline: "Offline — buffering resumes when this channel goes live.",
  connecting: "Connecting to the stream…",
  buffering: "",
  reconnecting: "Stream dropped — reconnecting automatically…",
  error: "Could not read this stream. Check that the channel is live.",
};

interface ChannelListProps {
  channels: string[];
  statuses: Record<string, ChannelStatus>;
  activeChannel: string | null;
  bufferSeconds: number;
  clipMode?: ClipMode;
  hotkeys: HotkeyConfig[];
  onAdd: (raw: string) => boolean;
  onRemove: (channel: string) => void;
  onSelect: (channel: string) => void;
}

export default function ChannelList({
  channels,
  statuses,
  activeChannel,
  bufferSeconds,
  clipMode,
  hotkeys,
  onAdd,
  onRemove,
  onSelect,
}: ChannelListProps) {
  const [draft, setDraft] = useState("");

  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (onAdd(draft)) setDraft("");
  };

  const enabledHotkeys = hotkeys.filter((hotkey) => hotkey.enabled);

  return (
    <section className="channels-panel" aria-labelledby="channels-heading">
      <div className="panel-head">
        <div>
          <h2 id="channels-heading">Monitored channels</h2>
          <p className="panel-subtitle">
            Hotkeys clip the channel marked as active.
          </p>
        </div>
        <span className="count-chip">{channels.length}</span>
      </div>

      <form className="add-channel" onSubmit={submit}>
        <input
          type="text"
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          placeholder="Channel name or twitch.tv/url"
          aria-label="Channel to monitor"
          spellCheck={false}
        />
        <button type="submit" className="primary-button">
          <PlusIcon />
          Add channel
        </button>
      </form>

      {enabledHotkeys.length > 0 && (
        <div className="hotkey-legend" aria-label="Configured hotkeys">
          <span className="legend-label">Hotkeys</span>
          {enabledHotkeys.map((hotkey) => (
            <span className="hotkey-chip" key={hotkey.id}>
              <kbd>{hotkey.binding}</kbd>
              {clipMode !== "twitch-only" && <span>{hotkey.seconds}s</span>}
            </span>
          ))}
          {clipMode === "twitch-only" && (
            <span className="clip-length-note">Twitch chooses clip length</span>
          )}
        </div>
      )}

      {channels.length === 0 ? (
        <div className="empty-state">
          <span className="empty-icon">
            <FilmIcon size={26} />
          </span>
          <h3>No channels yet</h3>
          <p>Add a Twitch channel above to clip with hotkeys.</p>
        </div>
      ) : (
        <ul className="channel-list">
          {channels.map((channel) => {
            const status: ChannelStatus = statuses[channel] ?? {
              channel,
              state: "connecting",
              buffered_seconds: 0,
              message: null,
            };
            const isActive = activeChannel === channel;
            const isTwitchOnly = clipMode === "twitch-only";
            const isPaused = status.message === "Buffering paused";
            const reason = isTwitchOnly
              ? "Official clips only — no local buffer."
              : status.message ?? STATE_FALLBACK[status.state];
            const percent =
              bufferSeconds > 0
                ? Math.min(100, (status.buffered_seconds / bufferSeconds) * 100)
                : 0;
            const isFull = bufferSeconds > 0 && status.buffered_seconds >= bufferSeconds;

            return (
              <li
                key={channel}
                className={`channel-row state-${status.state}${isActive ? " is-active" : ""}`}
              >
                <label className="active-toggle" title="Clip this channel with your hotkeys">
                  <input
                    type="radio"
                    name="active-channel"
                    checked={isActive}
                    onChange={() => onSelect(channel)}
                    aria-label={`Make ${channel} the active channel`}
                  />
                  <span className="active-toggle-mark" aria-hidden="true" />
                </label>

                <div className="channel-copy">
                  <div className="channel-name-line">
                    <span className="channel-name">{channel}</span>
                    {isTwitchOnly ? (
                      <span className="state-chip chip-twitch">
                        <span className="state-dot" aria-hidden="true" />
                        Twitch only
                      </span>
                    ) : (
                      <span className={`state-chip chip-${status.state}`}>
                        <span className="state-dot" aria-hidden="true" />
                        {isPaused ? "Paused" : STATE_LABEL[status.state]}
                      </span>
                    )}
                    {isActive && <span className="active-tag">Active</span>}
                  </div>
                  {reason && (
                    <p className="channel-message">
                      <AlertIcon size={13} />
                      <span>{reason}</span>
                    </p>
                  )}
                </div>

                {!isTwitchOnly && (
                  <div className="channel-buffer">
                    <div className={`buffer-numbers${isFull ? " is-full" : ""}`}>
                      <span className="buffer-value">
                        {status.buffered_seconds}s
                      </span>
                      <span className="buffer-target">/ {bufferSeconds}s</span>
                    </div>
                    <div
                      className="buffer-track"
                      role="progressbar"
                      aria-valuenow={status.buffered_seconds}
                      aria-valuemin={0}
                      aria-valuemax={bufferSeconds}
                      aria-label={`Buffered seconds for ${channel}`}
                    >
                      <div
                        className="buffer-fill"
                        style={{ width: `${percent}%` }}
                      />
                    </div>
                  </div>
                )}

                <button
                  type="button"
                  className="icon-button danger"
                  onClick={() => onRemove(channel)}
                  aria-label={`Stop monitoring ${channel}`}
                  title={`Stop monitoring ${channel}`}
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
