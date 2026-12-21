import React, { useRef, useState } from "react";
import { createPortal } from "react-dom";
import { clampPan, clampZoom, MIN_ZOOM } from "../../design/components/CompareOverlay";
import { useFocusTrap } from "../../design/hooks/useFocusTrap";
import { tauri } from "../../engine/commands/tauri";
import type { CropState, EditVersion } from "../../engine/types/commands";
import type { EditValues, MediaItem } from "../../engine/types/media";
import { cssFilter } from "./editedStyle";
import type { EditScreenProps } from "./types";

const NO_CROP: CropState = { enabled: false, x: 0, y: 0, width: 1, height: 1, aspectRatio: "free" };

function describe(version: EditVersion) {
  const changed = Object.entries(version.edits)
    .filter(([, value]) => value !== 0 && value !== false)
    .map(([key, value]) => (value === true ? key : `${key} ${value}`));
  if (version.crop?.enabled) changed.push("crop");
  return changed.join(", ") || "Original look";
}

/** Toolbar buttons for reviewing an edit: side-by-side zoom and saved versions. */
export function EditReview({
  item,
  assetUrl,
  values,
  crop,
  onSetValues,
  onSetCrop,
}: {
  item: MediaItem;
  assetUrl: EditScreenProps["assetUrl"];
  values: EditValues;
  crop: NonNullable<EditScreenProps["crop"]>;
  onSetValues: EditScreenProps["onSetValues"];
  onSetCrop: EditScreenProps["onSetCrop"];
}) {
  const [sideBySide, setSideBySide] = useState(false);
  const [history, setHistory] = useState<{ id: string; versions: EditVersion[] }>();
  const [error, setError] = useState("");
  const open = history?.id === item.id ? history : undefined;

  const load = async () => {
    try {
      setHistory({ id: item.id, versions: await tauri.edit.listVersions(item.id) });
      setError("");
    } catch (e) {
      setHistory({ id: item.id, versions: [] });
      setError(String(e));
    }
  };

  const save = async () => {
    try {
      await tauri.edit.saveVersion({
        mediaId: item.id,
        edits: values,
        crop: { ...crop, aspectRatio: crop.aspectRatio ?? "free" },
      });
      await load();
    } catch (e) {
      setError(String(e));
    }
  };

  const restore = async (version: EditVersion) => {
    try {
      await onSetValues(version.edits);
      await onSetCrop(version.crop ?? NO_CROP);
      setHistory(undefined);
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <>
      <button type="button" onClick={() => setSideBySide(true)}>
        <span>Side by side</span>
      </button>
      <button
        type="button"
        aria-expanded={Boolean(open)}
        onClick={() => (open ? setHistory(undefined) : void load())}
      >
        <span>Versions</span>
      </button>
      {open && (
        <div className="edit-versions" role="group" aria-label="Edit versions">
          <button type="button" onClick={() => void save()}>
            Save current as a version
          </button>
          {error && <p role="alert">{error}</p>}
          {!error && open.versions.length === 0 && <p>No saved versions yet.</p>}
          <ul>
            {open.versions.map((version) => (
              <li key={version.id}>
                <span>
                  <b>{new Date(version.createdAt).toLocaleString()}</b>
                  <small>
                    {describe(version)}
                    {version.stale && " · made before the file changed"}
                  </small>
                </span>
                <button type="button" onClick={() => void restore(version)}>
                  Restore
                </button>
              </li>
            ))}
          </ul>
        </div>
      )}
      {sideBySide && (
        <SideBySide
          name={item.name}
          src={`${assetUrl(item.path)}?v=${item.modifiedAt}`}
          values={values}
          crop={{ ...crop, aspectRatio: crop.aspectRatio ?? "free" }}
          onClose={() => setSideBySide(false)}
        />
      )}
    </>
  );
}

/** Original and edited, sharing one zoom and pan. */
function SideBySide({
  name,
  src,
  values,
  crop,
  onClose,
}: {
  name: string;
  src: string;
  values: EditValues;
  crop: CropState;
  onClose: () => void;
}) {
  // The crop frame is drawn on the upright picture, so only clip when it is one.
  const upright = values.rotation % 360 === 0 && !values.flip;
  const clipPath =
    crop.enabled && upright
      ? `inset(${[crop.y, 1 - crop.x - crop.width, 1 - crop.y - crop.height, crop.x]
          .map((edge) => `${edge * 100}%`)
          .join(" ")})`
      : undefined;
  const editedStyle = {
    transform: `rotate(${values.rotation}deg) scaleX(${values.flip ? -1 : 1})`,
    filter: cssFilter(values),
    clipPath,
  };
  const dialog = useRef<HTMLDivElement>(null);
  const drag = useRef<{ x: number; y: number } | null>(null);
  const [view, setView] = useState({ zoom: MIN_ZOOM, x: 0, y: 0 });
  useFocusTrap(true, dialog);

  const move = (zoom: number, dx: number, dy: number, pane: HTMLElement | null) =>
    setView((now) => {
      const next = clampZoom(zoom);
      const size = { width: pane?.clientWidth ?? 0, height: pane?.clientHeight ?? 0 };
      return { zoom: next, ...clampPan({ x: now.x + dx, y: now.y + dy }, next, size) };
    });
  const pane = () => dialog.current?.querySelector<HTMLElement>(".side-pane") ?? null;
  const zoomTo = (zoom: number) => move(zoom, 0, 0, pane());

  const onKeyDown = (event: React.KeyboardEvent) => {
    const pan: Record<string, [number, number]> = {
      ArrowLeft: [32, 0],
      ArrowRight: [-32, 0],
      ArrowUp: [0, 32],
      ArrowDown: [0, -32],
    };
    if (event.key === "Escape") onClose();
    else if (event.key === "+" || event.key === "=") zoomTo(view.zoom * 1.5);
    else if (event.key === "-") zoomTo(view.zoom / 1.5);
    else if (event.key === "0") zoomTo(MIN_ZOOM);
    else if (pan[event.key]) move(view.zoom, ...pan[event.key], pane());
    else return;
    event.preventDefault();
    event.stopPropagation();
  };

  return createPortal(
    <div
      ref={dialog}
      className="side-by-side"
      role="dialog"
      aria-modal="true"
      aria-label={`Before and after: ${name}`}
      tabIndex={-1}
      onKeyDown={onKeyDown}
    >
      <header>
        <button type="button" onClick={() => zoomTo(view.zoom / 1.5)} aria-label="Zoom out">
          −
        </button>
        <span>{Math.round(view.zoom * 100)}%</span>
        <button type="button" onClick={() => zoomTo(view.zoom * 1.5)} aria-label="Zoom in">
          +
        </button>
        <button type="button" onClick={onClose}>
          Close
        </button>
      </header>
      {[
        { label: "Before", style: undefined },
        {
          label: crop.enabled && !upright ? "After (crop not shown)" : "After",
          style: editedStyle,
        },
      ].map((side) => (
        <figure key={side.label}>
          <figcaption>{side.label}</figcaption>
          <div
            className="side-pane"
            onWheel={(e) => move(view.zoom * (e.deltaY < 0 ? 1.1 : 1 / 1.1), 0, 0, e.currentTarget)}
            onPointerDown={(e) => {
              e.currentTarget.setPointerCapture(e.pointerId);
              drag.current = { x: e.clientX, y: e.clientY };
            }}
            onPointerMove={(e) => {
              if (!drag.current) return;
              move(
                view.zoom,
                e.clientX - drag.current.x,
                e.clientY - drag.current.y,
                e.currentTarget,
              );
              drag.current = { x: e.clientX, y: e.clientY };
            }}
            onPointerUp={() => (drag.current = null)}
            onPointerCancel={() => (drag.current = null)}
          >
            <div style={{ transform: `translate(${view.x}px, ${view.y}px) scale(${view.zoom})` }}>
              <img src={src} alt={`${name}, ${side.label}`} draggable={false} style={side.style} />
            </div>
          </div>
        </figure>
      ))}
    </div>,
    document.body,
  );
}
