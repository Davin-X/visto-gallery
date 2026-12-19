import { useCallback, useEffect, useState } from "react";
import { tauri } from "../../../engine/commands/tauri";
import type { SearchIndexStatus } from "../../../engine/types/commands";

/** Opt-in for searching what is in photos, with the on-device index's progress. */
export function ContentSearch() {
  const [status, setStatus] = useState<SearchIndexStatus | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setStatus((await tauri.searchIndex.status()) ?? null);
    } catch {
      setStatus(null);
    }
  }, []);

  const running = status?.running ?? false;
  useEffect(() => {
    void refresh();
    if (!running) return;
    const timer = setInterval(() => void refresh(), 1000);
    return () => clearInterval(timer);
  }, [refresh, running]);

  const run = async (action: () => Promise<void>) => {
    setError(null);
    try {
      await action();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
    await refresh();
  };
  const build = () => {
    const done = run(() => tauri.searchIndex.build());
    // Shows the running state while the call is still pending.
    setTimeout(() => void refresh(), 200);
    return done;
  };

  if (!status?.supported) return null;
  return (
    <div className="settings-row">
      <div className="settings-row-label">
        <b>Search what is in photos</b>
        <span className="settings-row-desc">
          Off by default. Reads text and recognises subjects on this Mac, so search can find them.
          Nothing is uploaded. Turning it off deletes what was stored. Hidden items and videos are
          skipped.
        </span>
        {status.enabled && (
          <span className="settings-row-desc" role="status">
            {status.running ? "Indexing… " : ""}
            {status.indexed.toLocaleString()} of {status.total.toLocaleString()} photos indexed
            {status.failed > 0 ? ` · ${status.failed.toLocaleString()} unreadable` : ""}
          </span>
        )}
        {error && (
          <span className="settings-row-desc" role="alert">
            {error}
          </span>
        )}
      </div>
      <div className="settings-row-control">
        {status.enabled &&
          (status.running ? (
            <button
              type="button"
              className="secondary-button"
              onClick={() => void run(() => tauri.searchIndex.cancel())}
            >
              Stop
            </button>
          ) : (
            status.indexed < status.total && (
              <button type="button" className="secondary-button" onClick={() => void build()}>
                Index now
              </button>
            )
          ))}
        <label className="toggle-switch">
          <input
            type="checkbox"
            aria-label="Search what is in photos"
            checked={status.enabled}
            onChange={(e) => {
              const on = e.target.checked;
              void run(() => tauri.searchIndex.setEnabled(on)).then(() =>
                on ? build() : undefined,
              );
            }}
          />
          <span className="toggle-slider" />
        </label>
      </div>
    </div>
  );
}
