import { useState } from "react";
import { tauri } from "../../engine/commands/tauri";
import type { TrashHistoryItem } from "../../engine/types/commands";
import { formatBytesSimple } from "../../engine/utils/mediaTypes";
import { describeError } from "../../app/utils/describeError";

interface RecentlyTrashedProps {
  onRestore: (items: TrashHistoryItem[]) => Promise<void>;
}

const day = (seconds: number) => new Date(seconds * 1000).toLocaleDateString();

/** What Cleanup and Delete moved to the Trash and can still be put back. */
export function RecentlyTrashed({ onRestore }: RecentlyTrashedProps) {
  const [items, setItems] = useState<TrashHistoryItem[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busyPath, setBusyPath] = useState<string | null>(null);

  const load = async () => {
    try {
      setItems(await tauri.items.trashHistory());
      setError(null);
    } catch (reason) {
      setError(describeError(reason));
    }
  };

  const restore = async (item: TrashHistoryItem) => {
    setBusyPath(item.path);
    try {
      await onRestore([item]);
      await load();
    } catch (reason) {
      setError(describeError(reason));
    } finally {
      setBusyPath(null);
    }
  };

  return (
    <details
      className="trash-history"
      onToggle={(event) => {
        if (event.currentTarget.open) void load();
      }}
    >
      <summary>Recently trashed</summary>
      {error && <p role="alert">{error}</p>}
      {items?.length === 0 && <p>Nothing to restore from the last 30 days.</p>}
      {!!items?.length && (
        <ul>
          {items.map((item) => (
            <li key={item.path}>
              <span className="trash-history-name" title={item.path}>
                {item.name}
              </span>
              <span className="trash-history-meta">
                {formatBytesSimple(item.size)} · trashed {day(item.trashedAt)} · albums and edits
                kept until {day(item.expiresAt)}
              </span>
              <button
                type="button"
                className="quiet-button"
                disabled={busyPath !== null}
                aria-label={`Restore ${item.name}`}
                onClick={() => void restore(item)}
              >
                {busyPath === item.path ? "Restoring…" : "Restore"}
              </button>
            </li>
          ))}
        </ul>
      )}
    </details>
  );
}
