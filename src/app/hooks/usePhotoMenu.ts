import { useEffect } from "react";
import { tauri } from "../../engine/commands/tauri";
import { useLibraryStore, useViewerStore } from "../../engine/stores";
import { mutationTargets } from "../../engine/stores/library/itemMetadata";
import type { MediaItem } from "../../engine/types/media";
import type { Screen } from "../screen";

interface MenuContext {
  screen: Screen;
  /** The item on the Viewer or Video screen. */
  openItem: MediaItem | null;
  /** `openItem` was opened from Finder and is not in the library. */
  loose: boolean;
  selectedIds: string[];
  /** A dialog or slideshow is up and owns the app. */
  blocked: boolean;
  inspectorAvailable: boolean;
  canGoBack: boolean;
  canGoForward: boolean;
}

/** Library items the Photo menu acts on: the open one, or the grid selection. */
export function photoMenuIds({ screen, openItem, loose, selectedIds }: MenuContext): string[] {
  if (screen === "Viewer" || screen === "Video") return openItem && !loose ? [openItem.id] : [];
  return screen === "Library" ? selectedIds : [];
}

/** Which menu bar items apply right now, by native menu id. */
export function menuEnabled(context: MenuContext): Record<string, boolean> {
  const { screen, openItem, loose, blocked } = context;
  const catalogued = !blocked && photoMenuIds(context).length > 0;
  const photoOpen = !blocked && screen === "Viewer" && Boolean(openItem);
  const looseOpen = !blocked && loose && (screen === "Viewer" || screen === "Video");
  return {
    photo_favorite: catalogued,
    photo_rating: catalogued,
    photo_hidden: catalogued,
    photo_trash: catalogued || looseOpen,
    "photo_rotate-left": photoOpen,
    "photo_rotate-right": photoOpen,
    view_zoom_in: photoOpen,
    view_zoom_out: photoOpen,
    view_toggle_inspector: !blocked && context.inspectorAvailable,
    go_back: !blocked && context.canGoBack,
    go_forward: !blocked && context.canGoForward,
  };
}

interface PhotoMenuActions {
  requestDelete: (ids: string[]) => void;
  requestLooseDelete: (item: MediaItem) => void;
  onError: (error: unknown) => void;
}

/** Run a Photo menu action, named by the end of its native id ("rate-3"). */
export async function runPhotoMenuAction(
  action: string,
  context: MenuContext,
  { requestDelete, requestLooseDelete, onError }: PhotoMenuActions,
) {
  const ids = photoMenuIds(context);
  const library = useLibraryStore.getState();
  try {
    if (action === "rotate-left") useViewerStore.getState().rotate(-90);
    else if (action === "rotate-right") useViewerStore.getState().rotate(90);
    else if (action === "trash" && context.loose && context.openItem)
      requestLooseDelete(context.openItem);
    else if (!ids.length) return;
    else if (action === "trash") requestDelete(ids);
    else if (action.startsWith("rate-"))
      await library.setRatingForIds(ids, Number(action.slice("rate-".length)));
    else {
      // Same rule as the right-click menu: any favorite or hidden item turns all off.
      const items = [...mutationTargets(library, ids).values()];
      if (action === "favorite")
        await library.setFavoriteForIds(ids, !items.some((item) => item.favorite));
      if (action === "hidden")
        await library.setHiddenForIds(ids, !items.some((item) => item.hidden));
    }
  } catch (error) {
    onError(error);
  }
}

/** Keep the menu bar's enabled items in step with the screen. */
export function usePhotoMenu(context: MenuContext, actions: PhotoMenuActions) {
  const enabled = JSON.stringify(menuEnabled(context));
  useEffect(() => {
    // Browser preview has no native menu.
    void tauri.menu.setEnabled(JSON.parse(enabled)).catch(() => {});
  }, [enabled]);
  return (action: string) => void runPhotoMenuAction(action, context, actions);
}
