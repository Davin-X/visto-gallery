import { EditIcon, HeartIcon, SlideshowIcon } from "../../design/components/icons";
import type { MediaItem } from "../../engine/types/media";

/** Viewer bar buttons that need a catalog row: favorite, edit and slideshow. */
export function ViewerLibraryActions({
  item,
  canSlideshow,
  onToggleFavorite,
  onOpenEdit,
  onStartSlideshow,
}: {
  item: MediaItem | null | undefined;
  canSlideshow: boolean;
  onToggleFavorite: (id: string) => void | Promise<void>;
  onOpenEdit: (item: MediaItem) => void;
  onStartSlideshow: () => void;
}) {
  return (
    <>
      <button
        type="button"
        onClick={() => item && onToggleFavorite(item.id)}
        aria-pressed={!!item?.favorite}
        aria-label={item?.favorite ? "Remove favorite" : "Add favorite"}
        title={item?.favorite ? "Remove favorite (L)" : "Favorite (L)"}
      >
        <HeartIcon size={14} filled={!!item?.favorite} />
        <span className="viewer-bar-label">{item?.favorite ? "Unfavorite" : "Favorite"}</span>
      </button>
      {item?.kind === "photo" && (
        <button
          type="button"
          onClick={() => onOpenEdit(item)}
          aria-label="Edit photo"
          title="Edit photo"
        >
          <EditIcon size={14} /> <span className="viewer-bar-label">Edit</span>
        </button>
      )}
      {canSlideshow && (
        <button
          type="button"
          onClick={onStartSlideshow}
          aria-label="Start photo slideshow"
          title="Start photo slideshow"
        >
          <SlideshowIcon size={14} />
          <span className="viewer-bar-label">Slideshow</span>
        </button>
      )}
    </>
  );
}
