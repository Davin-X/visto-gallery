import { useCallback, useEffect, useRef, useState } from "react";
import { tauri } from "../../../engine/commands/tauri";
import type { SearchIndexStatus } from "../../../engine/types/commands";

/** Opt-in for searching what is in photos, with the on-device index's progress. */
export function ContentSearch() {
  const [status, setStatus] = useState<SearchIndexStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const restartRef = useRef(false);
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  const refresh = useCallback(async (): Promise<SearchIndexStatus | null> => {
    try {
      const next = (await tauri.searchIndex.status()) ?? null;
      setStatus(next);
      return next;
    } catch {
      setStatus(null);
      return null;
    }
  }, []);

  const run = useCallback(
    async (
      action: () => Promise<void>,
    ): Promise<{ ok: boolean; status: SearchIndexStatus | null }> => {
      setError(null);
      let ok = true;
      try {
        await action();
      } catch (e) {
        ok = false;
        setError(e instanceof Error ? e.message : String(e));
      }
      return { ok, status: await refresh() };
    },
    [refresh],
  );
  const build = useCallback(() => {
    const done = run(() => tauri.searchIndex.build());
    // Shows the running state while the call is still pending.
    if (timerRef.current) clearTimeout(timerRef.current);
    timerRef.current = setTimeout(() => void refresh(), 200);
    return done;
  }, [refresh, run]);

  useEffect(() => {
    return () => {
      if (timerRef.current) clearTimeout(timerRef.current);
    };
  }, []);

  const running = status?.running ?? false;
  useEffect(() => {
    void refresh();
    if (!running) {
      // Finish a queued opt-in that arrived while the previous run was stopping.
      if (restartRef.current && status?.enabled) {
        restartRef.current = false;
        void build();
      }
      return;
    }
    const timer = setInterval(() => void refresh(), 1000);
    return () => clearInterval(timer);
  }, [build, refresh, running, status?.enabled]);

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
              if (!on) restartRef.current = false;
              void run(() => tauri.searchIndex.setEnabled(on)).then(({ ok, status: next }) => {
                if (!ok || !on) return;
                if (next?.running) restartRef.current = true;
                else void build();
              });
            }}
          />
          <span className="toggle-track" />
        </label>
      </div>
    </div>
  );
}
