import { useEffect, useState } from "react";
import type { AppConfig, TwitchLoginResult, TwitchStatus } from "../types";
import { AlertIcon, CheckIcon } from "./Icons";

interface TwitchLoginProps {
  config: AppConfig;
  status: TwitchStatus | null;
  loginResult: TwitchLoginResult | null;
  onUpdate: (mutate: (config: AppConfig) => AppConfig) => void;
  onLogin: (clientId: string) => void;
  onLogout: () => void;
}

export default function TwitchLogin({
  config,
  status,
  loginResult,
  onUpdate,
  onLogin,
  onLogout,
}: TwitchLoginProps) {
  const [clientId, setClientId] = useState(config.twitch_client_id ?? "");
  const [waiting, setWaiting] = useState(false);

  useEffect(() => {
    setClientId(config.twitch_client_id ?? "");
  }, [config.twitch_client_id]);

  useEffect(() => {
    if (loginResult) setWaiting(false);
  }, [loginResult]);

  const commitClientId = () => {
    const trimmed = clientId.trim();
    if (trimmed !== (config.twitch_client_id ?? "")) {
      onUpdate((current) => ({
        ...current,
        twitch_client_id: trimmed || null,
      }));
    }
  };

  const signedIn = Boolean(status?.signed_in && !status.expired);
  const needsReauth = Boolean(status?.signed_in && status.expired);

  return (
    <section className="settings-panel" aria-labelledby="twitch-heading">
      <div className="block-head">
        <span className="meta-label">Twitch sign-in</span>
        <h2 id="twitch-heading">Official clips</h2>
      </div>

      <div className="setting-row setting-stack">
        <label className="setting-copy" htmlFor="twitch-client-id">
          <strong>Client ID</strong>
          <span>
            Create an app at{" "}
            <code className="inline-code">dev.twitch.tv/console/apps</code>; add{" "}
            <code className="inline-code">http://localhost:3000</code> as its
            Redirect URL.
          </span>
        </label>
        <input
          id="twitch-client-id"
          type="text"
          value={clientId}
          onChange={(event) => setClientId(event.target.value)}
          onBlur={commitClientId}
          onKeyDown={(event) => {
            if (event.key === "Enter") commitClientId();
          }}
          placeholder="Your Twitch application Client ID"
          spellCheck={false}
          autoComplete="off"
          disabled={signedIn}
        />
      </div>

      <div className="twitch-account-row">
        <span className={`twitch-state ${signedIn ? "is-positive" : needsReauth ? "is-warning" : ""}`}>
          {signedIn ? (
            <CheckIcon size={14} />
          ) : needsReauth ? (
            <AlertIcon size={14} />
          ) : null}
          {signedIn
            ? "Signed in — clips:edit granted"
            : needsReauth
              ? "Sign-in expired — sign in again"
              : "Not signed in"}
        </span>
        <div className="twitch-actions">
          {signedIn || needsReauth ? (
            <button type="button" className="ghost-button" onClick={onLogout}>
              Sign out
            </button>
          ) : null}
          <button
            type="button"
            className="primary-button"
            disabled={waiting || signedIn || clientId.trim().length === 0}
            onClick={() => {
              commitClientId();
              setWaiting(true);
              onLogin(clientId.trim());
            }}
          >
            {waiting ? "Waiting for Twitch…" : "Sign in with Twitch"}
          </button>
        </div>
      </div>
      {waiting && (
        <p className="setting-hint">
          Finish the sign-in in your browser. ClipHotkey listens on port 3000 for
          the redirect.
        </p>
      )}
    </section>
  );
}
