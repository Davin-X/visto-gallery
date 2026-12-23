import { CalendarIcon, FilmstripIcon, FolderIcon } from "../../design/components/icons";
import type { MediaItem } from "../../engine/types/media";
import { formatItemDate } from "../../engine/utils/mediaDate";
import { formatBytesSimple } from "../../engine/utils/mediaTypes";
import { parentFolder } from "../../engine/utils/fileName";

/** The facts under the file name: place in the view, date, format and size. */
export function ViewerMeta({
  item,
  position,
  count,
  total,
  hasMore,
}: {
  item: MediaItem;
  position: number;
  /** Photos loaded so far. */
  count: number;
  /** Photos in the whole view, when known. */
  total?: number;
  hasMore?: boolean;
}) {
  const of = total?.toLocaleString() ?? `${count.toLocaleString()}${hasMore ? "+" : ""}`;
  const folderPath = parentFolder(item.path);
  return (
    <div className="viewer-meta">
      <div className="meta-row">
        <span className="video-player-meta-chip" title={`Photo ${position} of ${of} in this view`}>
          <FilmstripIcon size={11} strokeWidth={2} />
          {`${position} of ${of}`}
        </span>
        <span className="meta-chip">
          <CalendarIcon size={11} className="meta-icon" />
          {formatItemDate(item)}
        </span>
        <span className="meta-chip">{item.extension.toUpperCase()}</span>
        <span className="meta-chip">{formatBytesSimple(item.size)}</span>
        {item.kind === "photo" && item.width && item.height && (
          <span className="meta-chip">
            {item.width} × {item.height}
          </span>
        )}
        {item.camera && (
          <span className="meta-chip" title={`Camera: ${item.camera}`}>
            {item.camera}
          </span>
        )}
        {item.lens && (
          <span className="meta-chip" title={`Lens: ${item.lens}`}>
            {item.lens}
          </span>
        )}
      </div>
      {folderPath && (
        <span className="meta-chip path-chip" title={item.path}>
          <FolderIcon size={11} className="meta-icon" />
          {folderPath}
        </span>
      )}
    </div>
  );
}
