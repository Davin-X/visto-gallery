import { useEffect, useMemo, useState } from "react";
import { tauri } from "../engine/commands/tauri";
import type { MediaItem } from "../engine/types/media";

/**
 * The items for `ids`, in id order. Uses `loaded` when it holds every id and
 * otherwise fetches from the catalog, so a selection that spans unloaded
 * pages (Select all on a large library) still resolves to every item.
 */
export function useItemsByIds(ids: string[], loaded: MediaItem[]): MediaItem[] {
  const fromLoaded = useMemo(() => {
    const byId = new Map(loaded.map((item) => [item.id, item]));
    const found = ids.flatMap((id) => byId.get(id) ?? []);
    return found.length === ids.length ? found : null;
  }, [ids, loaded]);
  const [fetched, setFetched] = useState<{ ids: string[]; items: MediaItem[] } | null>(null);

  useEffect(() => {
    if (fromLoaded) return;
    let cancelled = false;
    tauri.library
      .getItemsByIds(ids)
      .then((items) => !cancelled && setFetched({ ids, items }))
      // On failure keep showing the loaded subset rather than an empty batch.
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [ids, fromLoaded]);

  if (fromLoaded) return fromLoaded;
  // While the fetch for these ids is in flight, show what is loaded.
  if (fetched?.ids === ids) return fetched.items;
  const selected = new Set(ids);
  return loaded.filter((item) => selected.has(item.id));
}
