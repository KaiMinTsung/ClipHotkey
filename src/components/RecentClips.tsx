import { convertFileSrc } from "@tauri-apps/api/core";
import { useState } from "react";
import { clipName, type ClipMeta } from "../types";
import {
  ArrowRightIcon,
  CheckIcon,
  ClockIcon,
  CloseIcon,
  FolderIcon,
  PencilIcon,
  PlayIcon,
  TrashIcon,
} from "./Icons";

interface RecentClipsProps {
  clips: ClipMeta[];
  onPlay: (path: string) => void;
  onOpenFolder: () => void;
  onRename: (path: string, name: string) => void;
  onDelete: (path: string) => void;
}

function formatTime(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return new Intl.DateTimeFormat(undefined, {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  }).format(date);
}

function ClipCard({
  clip,
  onPlay,
  onRename,
  onDelete,
}: Omit<RecentClipsProps, "clips" | "onOpenFolder"> & { clip: ClipMeta }) {
  const [editing, setEditing] = useState(false);
  const [name, setName] = useState(clipName(clip));
  const [confirming, setConfirming] = useState(false);

  const save = () => {
    const trimmed = name.trim();
    if (trimmed && trimmed !== clipName(clip)) onRename(clip.path, trimmed);
    setEditing(false);
  };

  return (
    <article className="clip-card">
      <div className="clip-thumb">
        {clip.thumbnail ? (
          <img src={convertFileSrc(clip.thumbnail)} alt="" loading="lazy" />
        ) : (
          <span className="clip-thumb-fallback" aria-hidden="true">
            <span>{clip.channel.slice(0, 1).toUpperCase()}</span>
          </span>
        )}
        <button
          type="button"
          className="clip-thumb-button"
          onClick={() => onPlay(clip.path)}
          aria-label={`Play ${clipName(clip)}`}
          title="Play clip"
        >
          <span className="clip-play-badge" aria-hidden="true">
            <PlayIcon size={15} />
          </span>
        </button>
        <span className="clip-duration">{clip.seconds}s</span>
      </div>
      <div className="clip-body">
        {editing ? (
          <div className="clip-rename">
            <input
              autoFocus
              value={name}
              onChange={(event) => setName(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === "Enter") save();
                if (event.key === "Escape") setEditing(false);
              }}
              aria-label="New clip name"
            />
            <button
              type="button"
              className="icon-button success"
              onClick={save}
              aria-label="Save clip name"
              title="Save"
            >
              <CheckIcon size={14} />
            </button>
            <button
              type="button"
              className="icon-button"
              onClick={() => setEditing(false)}
              aria-label="Cancel rename"
              title="Cancel"
            >
              <CloseIcon size={14} />
            </button>
          </div>
        ) : (
          <>
            <span className="clip-channel">{clip.channel}</span>
            <strong className="clip-name" title={clip.path}>
              {clipName(clip)}
            </strong>
            <span className="clip-time">{formatTime(clip.created_at)}</span>
          </>
        )}

        {confirming ? (
          <div className="clip-confirm">
            <span>Delete this clip?</span>
            <button
              type="button"
              className="danger-button"
              onClick={() => onDelete(clip.path)}
            >
              Delete
            </button>
            <button
              type="button"
              className="ghost-button small"
              onClick={() => setConfirming(false)}
            >
              Cancel
            </button>
          </div>
        ) : (
          <div className="clip-actions">
            <button
              type="button"
              className="icon-button"
              onClick={() => onPlay(clip.path)}
              aria-label={`Play ${clipName(clip)}`}
              title="Play"
            >
              <PlayIcon size={13} />
            </button>
            <button
              type="button"
              className="icon-button"
              onClick={() => {
                setName(clipName(clip));
                setEditing(true);
              }}
              aria-label={`Rename ${clipName(clip)}`}
              title="Rename"
            >
              <PencilIcon size={13} />
            </button>
            <button
              type="button"
              className="icon-button danger"
              onClick={() => setConfirming(true)}
              aria-label={`Delete ${clipName(clip)}`}
              title="Delete"
            >
              <TrashIcon size={13} />
            </button>
          </div>
        )}
      </div>
    </article>
  );
}

export default function RecentClips({
  clips,
  onPlay,
  onOpenFolder,
  onRename,
  onDelete,
}: RecentClipsProps) {
  return (
    <section className="panel clips-panel" aria-labelledby="clips-heading">
      <div className="panel-head">
        <h2 id="clips-heading" className="panel-title">
          Recent clips
        </h2>
        <span className="panel-meta">{clips.length} saved</span>
        <button type="button" className="ghost-button small panel-action" onClick={onOpenFolder}>
          <FolderIcon size={14} />
          Open folder
        </button>
      </div>

      {clips.length === 0 ? (
        <div className="empty-clips">
          <span className="empty-clips-mark" aria-hidden="true">
            <ClockIcon size={18} />
          </span>
          <div>
            <strong>No clips yet</strong>
            <span>Buffer a live channel, then press a hotkey.</span>
          </div>
        </div>
      ) : (
        <>
          <div className="clip-scroll">
            <div className="clip-list">
              {clips.map((clip) => (
                <ClipCard
                  key={clip.path}
                  clip={clip}
                  onPlay={onPlay}
                  onRename={onRename}
                  onDelete={onDelete}
                />
              ))}
            </div>
          </div>
          <button
            type="button"
            className="clips-foot"
            onClick={onOpenFolder}
          >
            Open clips folder <ArrowRightIcon size={14} />
          </button>
        </>
      )}
    </section>
  );
}
