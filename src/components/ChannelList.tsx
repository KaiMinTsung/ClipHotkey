import type { CSSProperties } from "react";
import type { ChannelState, ChannelStatus, ClipMode, HotkeyConfig } from "../types";
import {
  AlertIcon,
  InfoIcon,
  TrashIcon,
} from "./Icons";
import { ArrowRightPict, FilmPict, TargetPict } from "./Pictograms";

const STATE_LABEL: Record<ChannelState, string> = {
  offline: "Offline",
  connecting: "Connecting",
  buffering: "Live",
  reconnecting: "Reconnecting",
  error: "Error",
};

const STATE_CAPTION: Record<ChannelState, string> = {
  offline: "Not buffering",
  connecting: "Starting capture",
  buffering: "Buffering",
  reconnecting: "Buffer holding",
  error: "Capture stopped",
};

const STATE_FALLBACK: Record<ChannelState, string> = {
  offline: "Offline — buffering resumes when this channel goes live.",
  connecting: "Connecting to the stream…",
  buffering: "Buffering live stream.",
  reconnecting: "Stream dropped — reconnecting automatically…",
  error: "Could not read this stream. Check that the channel is live.",
};

function formatClock(totalSeconds: number): string {
  const safe = Math.max(0, Math.round(totalSeconds));
  const minutes = Math.floor(safe / 60);
  const seconds = safe % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}

interface ChannelListProps {
  channels: string[];
  statuses: Record<string, ChannelStatus>;
  activeChannel: string | null;
  bufferSeconds: number;
  clipMode?: ClipMode;
  hotkeys: HotkeyConfig[];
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
  onRemove,
  onSelect,
}: ChannelListProps) {
  const enabledHotkeys = hotkeys.filter((hotkey) => hotkey.enabled);
  const isTwitchOnly = clipMode === "twitch-only";
  const liveCount = channels.filter(
    (channel) => statuses[channel]?.state === "buffering",
  ).length;
  const clipLengths = [...new Set(enabledHotkeys.map((hotkey) => hotkey.seconds))].sort(
    (a, b) => a - b,
  );

  return (
    <section className="channel-board" aria-labelledby="channels-heading">
      <div className="sign sign-summary sign-live">
        <div className="sign-lead">
          <h2 id="channels-heading" className="sign-title">
            Channels
          </h2>
          <span className="sign-caption">
            {isTwitchOnly
              ? `${channels.length} monitored`
              : `${channels.length} monitored → ${liveCount} live`}
          </span>
        </div>
        <div className="sign-dest">
          <b className="sign-destination">
            {isTwitchOnly ? "Twitch only" : `Buffer ${formatClock(bufferSeconds)}`}
          </b>
          <span className="sign-message">
            {isTwitchOnly
              ? "Official clips only — Twitch chooses the clip length."
              : clipLengths.length > 0
                ? `Hotkey clip lengths: ${clipLengths.map((seconds) => `${seconds}s`).join(" · ")}`
                : "No hotkeys armed — add one to clip from any app."}
          </span>
        </div>
        <div className="sign-read">
          <b>{String(isTwitchOnly ? channels.length : liveCount).padStart(2, "0")}</b>
          <small>{isTwitchOnly ? "MONITORED" : "LIVE NOW"}</small>
        </div>
        <span className="sign-pict" aria-hidden="true">
          <FilmPict size={26} />
        </span>
      </div>

      {enabledHotkeys.length > 0 && (
        <div className="hotkey-legend" aria-label="Configured hotkeys">
          <span className="legend-label">Hotkeys</span>
          {enabledHotkeys.map((hotkey) => (
            <span className="hotkey-chip" key={hotkey.id}>
              <kbd>{hotkey.binding}</kbd>
              {!isTwitchOnly && <span>{hotkey.seconds}s</span>}
            </span>
          ))}
          {isTwitchOnly && (
            <span className="clip-length-note">Twitch chooses clip length</span>
          )}
        </div>
      )}

      {channels.length === 0 ? (
        <div className="sign sign-empty">
          <div className="sign-lead">
            <span className="sign-state">No channels</span>
            <span className="sign-caption">Nothing monitored</span>
          </div>
          <div className="sign-dest">
            <b className="sign-destination">Add a channel to begin</b>
            <span className="sign-message">
              {isTwitchOnly
                ? "Add a Twitch channel in the bar above to create official clips."
                : "Add a Twitch channel in the bar above to start buffering."}
            </span>
          </div>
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
            const isPaused = status.message === "Buffering paused";
            const stateWord = isPaused ? "Paused" : STATE_LABEL[status.state];
            const caption = isPaused
              ? "Buffer holding"
              : isActive && status.state === "buffering"
                ? "Target channel"
                : STATE_CAPTION[status.state];
            const reason = isTwitchOnly
              ? "Official clips only — no local buffer."
              : isPaused
                ? "Buffering paused."
                : (status.message ??
                  (isActive && status.state === "buffering"
                    ? "Clip target — hotkeys clip this channel."
                    : STATE_FALLBACK[status.state]));
            const percent =
              bufferSeconds > 0
                ? Math.min(100, (status.buffered_seconds / bufferSeconds) * 100)
                : 0;
            const isFull =
              bufferSeconds > 0 && status.buffered_seconds >= bufferSeconds;
            const needsAlert =
              status.state === "error" || status.state === "reconnecting" || isPaused;
            const ReasonIcon = needsAlert ? AlertIcon : InfoIcon;
            const isLiveTone =
              status.state !== "offline" ||
              isPaused ||
              (status.buffered_seconds > 0 && !isTwitchOnly);
            const bandClass = [
              "sign",
              "channel-sign",
              isLiveTone ? "sign-live" : "sign-off",
              status.state === "error" ? "sign-error" : "",
              isFull ? "is-full" : "",
              isActive ? "is-target" : "",
              isPaused ? "is-paused" : "",
            ]
              .filter(Boolean)
              .join(" ");

            return (
              <li key={channel} className={bandClass}>
                <div className="sign-lead">
                  <span className="sign-state flap" key={`${channel}-${stateWord}`}>
                    {stateWord}
                  </span>
                  <span className="sign-caption">{caption}</span>
                </div>

                <div className="sign-dest">
                  <div className="channel-name-line">
                    <span className="channel-name">{channel}</span>
                    {isActive && <span className="target-tag">Clip target</span>}
                    {isTwitchOnly && (
                      <span className="target-tag target-tag-quiet">Twitch only</span>
                    )}
                  </div>
                  <p
                    className={`channel-message${isTwitchOnly || !needsAlert ? " is-info" : ""}`}
                  >
                    <ReasonIcon size={13} />
                    <span>{reason}</span>
                  </p>
                </div>

                <div className="sign-read">
                  {isTwitchOnly ? (
                    <>
                      <b className="sign-clock sign-clock-text">Twitch</b>
                      <small>OFFICIAL CLIP</small>
                    </>
                  ) : (
                    <>
                      <b className="sign-clock" key={`${channel}-${status.buffered_seconds}`}>
                        {formatClock(status.buffered_seconds)}
                      </b>
                      <small>OF {formatClock(bufferSeconds)}</small>
                    </>
                  )}
                </div>

                <div className="sign-actions">
                  <label
                    className={`sign-select${isActive ? " is-active" : ""}`}
                    title="Clip this channel with your hotkeys"
                  >
                    <input
                      type="radio"
                      name="active-channel"
                      checked={isActive}
                      onChange={() => onSelect(channel)}
                      aria-label={`Make ${channel} the active channel`}
                    />
                    <span className="sign-pict" aria-hidden="true">
                      {isActive ? <TargetPict size={26} /> : <ArrowRightPict size={24} />}
                    </span>
                  </label>
                  <button
                    type="button"
                    className="icon-button band-remove"
                    onClick={() => onRemove(channel)}
                    aria-label={`Stop monitoring ${channel}`}
                    title={`Stop monitoring ${channel}`}
                  >
                    <TrashIcon size={15} />
                  </button>
                </div>

                {!isTwitchOnly && (
                  <div
                    className="sign-scale"
                    role="progressbar"
                    aria-valuenow={status.buffered_seconds}
                    aria-valuemin={0}
                    aria-valuemax={bufferSeconds}
                    aria-label={`Buffered seconds for ${channel}`}
                    style={{ "--fill": `${percent}%` } as CSSProperties}
                  />
                )}
              </li>
            );
          })}
        </ul>
      )}

      <p className="board-legend" aria-label="How to read the board">
        <span>
          <i className="swatch swatch-live" aria-hidden="true" />
          Live / connecting
        </span>
        <span>
          <i className="swatch swatch-target" aria-hidden="true" />
          Clip target
        </span>
        <span>
          <i className="swatch swatch-off" aria-hidden="true" />
          Offline
        </span>
        <span>
          <i className="swatch swatch-error" aria-hidden="true" />
          Error
        </span>
      </p>
    </section>
  );
}
