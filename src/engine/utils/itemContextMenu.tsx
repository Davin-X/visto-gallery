import type { ContextMenuItem } from "../../design/components/ContextMenu";
import { tauri } from "../commands/tauri";
import type { MediaItem } from "../types/media";
import { fileManagerName, isWindowsPlatform, trashName } from "./shortcut";

/**
 * What the surface can do with the item in its menu. Every handler is
 * optional, so the menu only offers actions the surface actually performs: a
 * grid tile adds "Open", the viewer is already open; a video adds "Play in
 * background", a photo adds "Edit".
 */
export interface ItemMenuActions {
  onOpen?: (id: string) => void;
  onPlayBackground?: (id: string) => void;
  onEdit?: (item: MediaItem) => void;
  onCopyTagsToFinder?: (ids: string[]) => void | Promise<void>;
  onOpenAlbumPicker?: (ids: string[]) => void;
  onCreateAlbum?: (ids: string[]) => void;
  /** Current album, when the surface is scoped to one. */
  activeAlbum?: string | null;
  onRequestRemoveFromAlbum?: (albumId: string, ids: string[]) => void;
  onToggleFavorite?: (id: string) => void | Promise<void>;
  /** Bulk setters; when present they act on every targeted item. */
  onSetFavorite?: (ids: string[], favorite: boolean) => void | Promise<void>;
  onSetHidden?: (ids: string[], hidden: boolean) => void | Promise<void>;
  /**
   * The current selection. Right-clicking an item inside a multi-item
   * selection acts on the whole selection (as in Finder); right-clicking
   * outside it acts on that item alone.
   */
  selection?: MediaItem[];
  onSetRating?: (ids: string[], rating: number) => void | Promise<void>;
  onSetColorLabel?: (ids: string[], colorLabel: string | null) => void | Promise<void>;
  onToggleHidden?: (id: string) => void | Promise<void>;
  onRequestDelete?: (ids: string[]) => void;
  onError?: (error: unknown) => void;
  onViewFolder?: () => void;
}

const COLOR_LABELS = [
  { label: "Red", value: "red" },
  { label: "Yellow", value: "yellow" },
  { label: "Green", value: "green" },
  { label: "Blue", value: "blue" },
  { label: "Purple", value: "purple" },
];

/**
 * The item menu shown on right-click, built once so the library grid, the
 * Hidden grid and the photo viewer offer the same actions in the same order.
 */
export function buildItemContextMenu(item: MediaItem, actions: ItemMenuActions): ContextMenuItem[] {
  const selection = actions.selection ?? [];
  const targets =
    selection.length > 1 && selection.some((selected) => selected.id === item.id)
      ? selection
      : [item];
  const ids = targets.map((target) => target.id);
  const menu: ContextMenuItem[] = [];

  // Say up front when the menu acts on more than the item under the pointer.
  if (targets.length > 1) {
    menu.push({ label: `${targets.length.toLocaleString()} items selected`, heading: true });
    menu.push({ divider: true });
  }

  if (actions.onOpen) {
    menu.push({ label: "Open", onClick: () => actions.onOpen?.(item.id) });
  }
  if (item.kind === "video" && actions.onPlayBackground) {
    menu.push({
      label: "Play in background",
      onClick: () => actions.onPlayBackground?.(item.id),
    });
  }
  if (item.kind === "photo" && actions.onEdit) {
    menu.push({ label: "Edit", onClick: () => actions.onEdit?.(item) });
  }

  menu.push(
    { label: "Open in default app", onClick: () => tauri.items.openFile(item.path) },
    { label: `Show in ${fileManagerName()}`, onClick: () => tauri.items.revealInFinder(item.path) },
    ...(actions.onViewFolder
      ? [{ label: "View all in folder", onClick: actions.onViewFolder }]
      : []),
    {
      label: "Copy path",
      onClick: () =>
        void navigator.clipboard.writeText(targets.map((target) => target.path).join("\n")),
    },
  );
  if (item.kind !== "video" && targets.length === 1) {
    menu.push({
      label: "Copy image",
      onClick: () => void tauri.items.copyImage(item.path).catch(actions.onError),
    });
  }
  if (
    !isWindowsPlatform() &&
    actions.onCopyTagsToFinder &&
    targets.some((target) => target.tags?.length)
  ) {
    menu.push({
      label: "Copy tags to Finder",
      onClick: () => actions.onCopyTagsToFinder?.(ids),
    });
  }

  const albumActions =
    actions.onOpenAlbumPicker ||
    actions.onCreateAlbum ||
    (actions.activeAlbum && actions.onRequestRemoveFromAlbum);
  if (albumActions) {
    menu.push({ divider: true });
    if (actions.onOpenAlbumPicker) {
      menu.push({
        label: "Add to album…",
        onClick: () => actions.onOpenAlbumPicker?.(ids),
      });
    }
    if (actions.activeAlbum && actions.onRequestRemoveFromAlbum) {
      menu.push({
        label: "Remove from this album",
        danger: true,
        onClick: () => actions.onRequestRemoveFromAlbum?.(actions.activeAlbum!, ids),
      });
    }
    if (actions.onCreateAlbum) {
      menu.push({ label: "New album…", onClick: () => actions.onCreateAlbum?.(ids) });
    }
  }

  menu.push({ divider: true });

  // Same rule as the selection bar: if any target is a favorite, the action
  // removes the favorite from all of them; otherwise it adds it.
  const anyFavorite = targets.some((target) => target.favorite);
  if (actions.onSetFavorite) {
    menu.push({
      label: anyFavorite ? "Unfavorite" : "Favorite",
      onClick: () => actions.onSetFavorite?.(ids, !anyFavorite),
    });
  } else if (actions.onToggleFavorite) {
    menu.push({
      label: item.favorite ? "Unfavorite" : "Favorite",
      onClick: () => actions.onToggleFavorite?.(item.id),
    });
  }
  if (actions.onSetRating) {
    const rating = item.rating ?? 0;
    menu.push({
      label: rating ? `Rating ${"★".repeat(rating)}` : "Rating",
      icon: rating ? (
        <span className="ctx-star">★</span>
      ) : (
        <span className="ctx-star ctx-star-empty">☆</span>
      ),
      submenu: [
        {
          label: <span className="ctx-star ctx-star-empty">Unrate</span>,
          onClick: () => actions.onSetRating?.(ids, 0),
        },
        ...[1, 2, 3, 4, 5].map((stars) => ({
          label: <span className="ctx-star">{"★".repeat(stars)}</span>,
          onClick: () => actions.onSetRating?.(ids, stars),
        })),
      ],
    });
  }
  if (actions.onSetColorLabel) {
    menu.push({
      label: "Color label",
      icon: item.colorLabel ? <span className={`ctx-dot ctx-dot-${item.colorLabel}`} /> : null,
      submenu: [
        {
          label: "None",
          icon: <span className="ctx-dot ctx-dot-none" />,
          onClick: () => actions.onSetColorLabel?.(ids, null),
        },
        ...COLOR_LABELS.map((color) => ({
          label: color.label,
          icon: <span className={`ctx-dot ctx-dot-${color.value}`} />,
          onClick: () => actions.onSetColorLabel?.(ids, color.value),
        })),
      ],
    });
  }
  const anyHidden = targets.some((target) => target.hidden);
  if (actions.onSetHidden) {
    menu.push({
      label: anyHidden ? "Unhide" : "Hide",
      onClick: () => actions.onSetHidden?.(ids, !anyHidden),
    });
  } else if (actions.onToggleHidden) {
    menu.push({
      label: item.hidden ? "Unhide" : "Hide",
      onClick: () => actions.onToggleHidden?.(item.id),
    });
  }
  if (actions.onRequestDelete) {
    // The destructive action sits apart from the toggles above it.
    if (!menu[menu.length - 1]?.divider) menu.push({ divider: true });
    menu.push({
      label: `Move to ${trashName()}…`,
      danger: true,
      onClick: () => actions.onRequestDelete?.(ids),
    });
  }

  // A surface with no library actions would otherwise end on the divider.
  if (menu[menu.length - 1]?.divider) menu.pop();

  return menu;
}
