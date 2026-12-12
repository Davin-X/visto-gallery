import type { StateCreator } from "zustand";
import { tauri } from "../../commands/tauri";
import type { MediaItem } from "../../types/media";
import { scopedPages } from "../../../screens/timeline/monthCache";
import { debugLog } from "../useSettingsStore";
import type { LibraryState } from "./types";

export function mutationTargets(state: LibraryState, ids: string[]) {
  const wanted = new Set(ids);
  const targets = new Map<string, MediaItem>();
  const collect = (items: MediaItem[]) => {
    for (const item of items) {
      if (wanted.has(item.id)) targets.set(item.id, item);
    }
  };
  collect(state.items);
  collect(state.hiddenItems);
  collect(state.mapItems);
  const pages = scopedPages(state, false) ?? scopedPages(state, true);
  for (const page of pages?.values() ?? []) collect(page.items);
  return targets;
}

/** Every item in `ids`: Select all reaches past the loaded pages, so fetch the rest. */
export async function allTargets(state: LibraryState, ids: string[]) {
  const loaded = mutationTargets(state, ids);
  const missing = ids.filter((id) => !loaded.has(id));
  const fetched = missing.length ? await tauri.library.getItemsByIds(missing) : [];
  return [...loaded.values(), ...fetched];
}

type Actions = Pick<
  LibraryState,
  | "toggleFavorite"
  | "setFavoriteForIds"
  | "setRating"
  | "setRatingForIds"
  | "setColorLabel"
  | "setColorLabelForIds"
  | "updateItemTags"
>;

export const createItemMetadataActions: StateCreator<
  LibraryState,
  [["zustand/devtools", never]],
  [],
  Actions
> = (set, get) => {
  // Saves by id, so a selection that reaches past the loaded pages is covered.
  const update = (ids: string[], patch: Partial<MediaItem>) => {
    const wanted = new Set(ids);
    const apply = (item: MediaItem) => (wanted.has(item.id) ? { ...item, ...patch } : item);
    set((state) => ({
      items: state.items.map(apply),
      hiddenItems: state.hiddenItems.map(apply),
      mapItems: state.mapItems.map(apply),
      timelineCache: state.timelineCache && {
        ...state.timelineCache,
        pages: new Map(
          [...state.timelineCache.pages].map(([month, page]) => [
            month,
            { ...page, items: page.items.map(apply) },
          ]),
        ),
      },
    }));
    get().refreshDerived();
  };

  return {
    toggleFavorite: async (id) => {
      const item = mutationTargets(get(), [id]).get(id);
      if (item) await get().setFavoriteForIds([id], !item.favorite);
    },
    setFavoriteForIds: async (ids, favorite) => {
      await tauri.items.toggleFavorite(ids, favorite);
      update(ids, { favorite });
    },
    setRating: (id, rating) => get().setRatingForIds([id], rating),
    setRatingForIds: async (ids, rating) => {
      try {
        await tauri.items.setRating(ids, rating);
        update(ids, { rating });
      } catch (error) {
        debugLog("Could not save the rating:", error);
      }
    },
    setColorLabel: (id, label) => get().setColorLabelForIds([id], label),
    setColorLabelForIds: async (ids, label) => {
      try {
        await tauri.items.setColorLabel(ids, label);
        update(ids, { colorLabel: label || null });
      } catch (error) {
        debugLog("Could not save the color label:", error);
      }
    },
    updateItemTags: async (id, tags) => {
      await tauri.items.updateTags(id, tags);
      update([id], { tags });
    },
  };
};
