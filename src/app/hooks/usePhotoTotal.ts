import { useEffect, useState } from "react";
import { tauri } from "../../engine/commands/tauri";
import { useLibraryStore } from "../../engine/stores/useLibraryStore";
import { libraryViewKey } from "../../engine/stores/library/filters";

/**
 * Photos in the current Library view, counting pages not loaded yet. The
 * viewer skips videos, so they are counted for the same filter and taken off.
 * Undefined until that count arrives.
 */
export function usePhotoTotal(enabled: boolean): number | undefined {
  const viewKey = useLibraryStore(libraryViewKey);
  const totalCount = useLibraryStore((state) => state.totalCount);
  const request = `${viewKey}|${totalCount}`;
  const [videos, setVideos] = useState<{ request: string; count: number } | null>(null);

  useEffect(() => {
    if (!enabled) return;
    const filter = JSON.parse(viewKey);
    if (filter.kind) return;
    let current = true;
    tauri.library
      .getItems({ ...filter, kind: "video", limit: 1 })
      .then((page) => {
        if (current && page.totalCount != null) setVideos({ request, count: page.totalCount });
      })
      // Without a count the viewer keeps showing "250+".
      .catch(() => {});
    return () => {
      current = false;
    };
  }, [enabled, viewKey, request]);

  if (!enabled) return undefined;
  if (JSON.parse(viewKey).kind) return totalCount;
  return videos?.request === request ? totalCount - videos.count : undefined;
}
