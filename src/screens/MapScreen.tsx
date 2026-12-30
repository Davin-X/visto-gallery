import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { CachedThumbnail } from "../design/components/CachedThumbnail";
import { KindBadge } from "../design/components/KindBadge";
import { MapPinIcon, MinusIcon, PlusIcon } from "../design/components/icons";
import { events, tauri } from "../engine/commands/tauri";
import { useLibraryStore } from "../engine/stores/useLibraryStore";
import type { PhotoLocation } from "../engine/types/commands";
import type { MediaItem } from "../engine/types/media";
import { formatItemDate } from "../engine/utils/mediaDate";
import { drawAtlas } from "./map/atlas";
import { dateRange } from "./map/dates";
import { groupByPlace, nearestPlace } from "./map/places";
import {
  clustersInView,
  fitView,
  mapScale,
  type MapSize,
  moveMap,
  MAX_ZOOM,
  WORLD_VIEW,
  zoomAt,
} from "./map/geometry";
import "./map/map.css";
import { fileManagerName } from "../engine/utils/shortcut";

const PAGE_SIZE = 30;

function coordinate(value: number, positive: string, negative: string): string {
  return `${Math.abs(value).toFixed(3)}° ${value < 0 ? negative : positive}`;
}

export default function MapScreen({
  showErrorNotice,
  onOpenViewer,
}: {
  showErrorNotice: (error: unknown, prefix?: string) => void;
  onOpenViewer: (id: string) => void;
}) {
  const [photos, setPhotos] = useState<PhotoLocation[]>([]);
  const [status, setStatus] = useState<"loading" | "ready" | "error">("loading");
  const [retry, setRetry] = useState(0);
  const [view, setView] = useState(WORLD_VIEW);
  const [size, setSize] = useState({ width: 0, height: 0 });
  const [group, setGroup] = useState<Set<string> | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [limit, setLimit] = useState(PAGE_SIZE);
  const [opening, setOpening] = useState(false);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const drag = useRef<{ x: number; y: number; view: typeof view } | null>(null);
  const dragFrame = useRef<number | null>(null);
  const motionFrame = useRef<number | null>(null);
  const zoomLeft = useRef<{
    factor: number;
    point: { x: number; y: number };
    size: MapSize;
    done: number;
  } | null>(null);
  const flick = useRef({ x: 0, y: 0, time: 0, vx: 0, vy: 0 });

  // Stopping mid-zoom applies the rest at once, so quick repeated zooms add up.
  const stopMotion = useCallback(() => {
    if (motionFrame.current !== null) cancelAnimationFrame(motionFrame.current);
    motionFrame.current = null;
    const left = zoomLeft.current;
    zoomLeft.current = null;
    if (left)
      setView((current) => zoomAt(current, left.factor ** (1 - left.done), left.point, left.size));
  }, []);
  const dragPoint = useRef<{ x: number; y: number } | null>(null);
  const fitted = useRef(false);

  useEffect(() => {
    let active = true;
    let request = 0;
    let refreshTimer: ReturnType<typeof setTimeout> | undefined;
    const listeners: Array<() => void> = [];
    const load = async () => {
      const current = ++request;
      try {
        const result = await tauri.library.getPhotoLocations();
        if (!active || current !== request) return;
        const ids = new Set(result.map((photo) => photo.id));
        setPhotos(result);
        setGroup((prev) => {
          if (!prev) return null;
          const next = new Set([...prev].filter((id) => ids.has(id)));
          return next.size ? next : null;
        });
        setSelectedId((prev) => (prev && ids.has(prev) ? prev : null));
        setStatus("ready");
      } catch {
        if (active && current === request) setStatus("error");
      }
    };
    const refresh = () => {
      clearTimeout(refreshTimer);
      refreshTimer = setTimeout(() => void load(), 250);
    };
    for (const listen of [events.onLibraryChanged, events.onLibraryCountsChanged]) {
      void listen(refresh)
        .then((stop) => (active ? listeners.push(stop) : stop()))
        .catch(() => {});
    }
    void load();
    return () => {
      active = false;
      clearTimeout(refreshTimer);
      for (const stop of listeners) stop();
    };
  }, [retry]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const observer = new ResizeObserver(([entry]) => {
      const { width, height } = entry.contentRect;
      setSize((current) =>
        current.width === width && current.height === height ? current : { width, height },
      );
      setView((current) =>
        moveMap(current, current.latitude, current.longitude, { width, height }),
      );
    });
    observer.observe(canvas);
    return () => {
      observer.disconnect();
      if (dragFrame.current !== null) cancelAnimationFrame(dragFrame.current);
      if (motionFrame.current !== null) cancelAnimationFrame(motionFrame.current);
    };
  }, []);

  const clusters = useMemo(() => clustersInView(photos, view, size), [photos, view, size]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || !size.width || !size.height) return;
    // 64px markers centered on x, y; the count badge reaches 8px past the corner.
    const markers = clusters.map(({ x, y }) => ({
      left: x - 40,
      right: x + 40,
      top: y - 40,
      bottom: y + 40,
    }));
    // shortcut: fixed sizes of the toolbar and credit in map.css; measure them if either can change.
    markers.push(
      { left: size.width - 190, right: size.width, top: 0, bottom: 52 },
      { left: size.width - 165, right: size.width, top: size.height - 30, bottom: size.height },
    );
    const paint = () => drawAtlas(canvas, view, size, markers);
    paint();
    const theme = new MutationObserver(paint);
    theme.observe(canvas.closest(".app-frame") ?? document.documentElement, {
      attributes: true,
      attributeFilter: ["class", "style"],
    });
    return () => theme.disconnect();
  }, [view, size, clusters]);

  // Open on the user's photos, not the whole world, once both are known.
  useEffect(() => {
    if (fitted.current || status !== "ready" || !size.width || !size.height) return;
    fitted.current = true;
    setView(fitView(photos, size));
  }, [status, photos, size]);

  // Native listener: React's wheel handler is passive and cannot stop page zoom.
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const onWheel = (event: WheelEvent) => {
      event.preventDefault();
      const rect = canvas.getBoundingClientRect();
      const lines = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? 16 : 1;
      // Pinch arrives as ctrl+wheel with small deltas.
      const factor = Math.exp(-event.deltaY * lines * (event.ctrlKey ? 0.01 : 0.002));
      const point = { x: event.clientX - rect.left, y: event.clientY - rect.top };
      stopMotion();
      setView((current) => zoomAt(current, factor, point, size));
    };
    canvas.addEventListener("wheel", onWheel, { passive: false });
    return () => canvas.removeEventListener("wheel", onWheel);
  }, [size, stopMotion]);

  // The rail follows the map: a clicked cluster, else whatever is in view.
  const groupPhotos = useMemo(() => {
    const ids = group ?? new Set(clusters.flatMap((cluster) => cluster.photos.map((p) => p.id)));
    return photos.filter((photo) => ids.has(photo.id));
  }, [photos, group, clusters]);
  const placeGroups = useMemo(
    () => groupByPlace(groupPhotos.slice(0, limit)),
    [groupPhotos, limit],
  );
  const selected = photos.find((photo) => photo.id === selectedId);
  // Name the area by the middle of the listed photos' bounding box.
  const groupPlace = useMemo(() => {
    if (!groupPhotos.length) return null;
    // A loop, not Math.min(...), which fails on very large libraries.
    let [south, north, west, east] = [90, -90, 180, -180];
    for (const { latitude, longitude } of groupPhotos) {
      [south, north] = [Math.min(south, latitude), Math.max(north, latitude)];
      [west, east] = [Math.min(west, longitude), Math.max(east, longitude)];
    }
    // Photos spread over more than a few degrees have no single place to name.
    if (north - south > 4 || east - west > 4) return null;
    return nearestPlace((south + north) / 2, (west + east) / 2);
  }, [groupPhotos]);

  const showAll = () => {
    stopMotion();
    setGroup(null);
    setLimit(PAGE_SIZE);
    setView(fitView(photos, size));
  };

  // Ease a zoom over ~200 ms, or jump when the system asks for reduced motion.
  const animateZoom = (factor: number, point: { x: number; y: number }) => {
    stopMotion();
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      setView((current) => zoomAt(current, factor, point, size));
      return;
    }
    const start = performance.now();
    const run = { factor, point, size, done: 0 };
    zoomLeft.current = run;
    const step = (now: number) => {
      const t = Math.min(1, (now - start) / 200);
      const eased = 1 - (1 - t) ** 3;
      const part = factor ** (eased - run.done);
      run.done = eased;
      setView((current) => zoomAt(current, part, point, size));
      if (t < 1) motionFrame.current = requestAnimationFrame(step);
      else motionFrame.current = zoomLeft.current = null;
    };
    motionFrame.current = requestAnimationFrame(step);
  };

  // Keep drifting after a flick, slowing down like a rolling map.
  const coast = (vx: number, vy: number) => {
    stopMotion();
    let last = performance.now();
    const step = (now: number) => {
      const dt = Math.min(48, now - last);
      last = now;
      [vx, vy] = [vx * 0.94 ** (dt / 16), vy * 0.94 ** (dt / 16)];
      setView((current) => {
        const scale = mapScale(size, current.zoom);
        return scale
          ? moveMap(
              current,
              current.latitude + (vy * dt) / scale,
              current.longitude - (vx * dt) / scale,
              size,
            )
          : current;
      });
      motionFrame.current = Math.hypot(vx, vy) > 0.02 ? requestAnimationFrame(step) : null;
    };
    motionFrame.current = requestAnimationFrame(step);
  };

  const zoomBy = (factor: number) => animateZoom(factor, { x: size.width / 2, y: size.height / 2 });

  const selectPhoto = (photo: PhotoLocation) => {
    stopMotion();
    // Keep the list put while the map moves to the photo.
    if (!group) setGroup(new Set(groupPhotos.map((item) => item.id)));
    setSelectedId(photo.id);
    setView((current) =>
      moveMap(
        { ...current, zoom: Math.max(4, current.zoom) },
        photo.latitude,
        photo.longitude,
        size,
      ),
    );
  };

  /** Open the viewer on this photo; arrow keys step through the photos listed beside the map. */
  const openInViewer = async (id: string) => {
    setOpening(true);
    try {
      const found = await tauri.library.getItemsByIds(groupPhotos.map((photo) => photo.id));
      const byId = new Map(found.map((item) => [item.id, item]));
      const items = groupPhotos
        .map((photo) => byId.get(photo.id))
        .filter((item): item is MediaItem => !!item && !item.hidden);
      if (!items.some((item) => item.id === id)) throw new Error("Item is no longer available.");
      useLibraryStore.getState().setMapItems(items);
      onOpenViewer(id);
    } catch (error) {
      showErrorNotice(error, "Could not open item");
    } finally {
      setOpening(false);
    }
  };

  const showInFinder = async (id: string) => {
    setOpening(true);
    try {
      const [item] = await tauri.library.getItemsByIds([id]);
      if (!item || item.hidden) throw new Error("Item is no longer available.");
      await tauri.items.revealInFinder(item.path);
    } catch (error) {
      showErrorNotice(error, `Could not show item in ${fileManagerName()}`);
    } finally {
      setOpening(false);
    }
  };

  const countLabel = (list: PhotoLocation[]) => {
    const noun = list.some((item) => item.kind === "video") ? "item" : "photo";
    return `${list.length.toLocaleString()} ${list.length === 1 ? noun : `${noun}s`}`;
  };

  return (
    <section className="feature-page photo-map" aria-labelledby="photo-map-title">
      <header className="page-heading photo-map-heading">
        <h1 id="photo-map-title">Map</h1>
        <p>
          {status === "ready"
            ? countLabel(photos).replace(" ", " geotagged ")
            : "Photo and video locations"}
        </p>
      </header>
      <div className="photo-map-layout">
        <div className="photo-map-atlas">
          <canvas
            ref={canvasRef}
            className={view.zoom > 1 ? "photo-map-canvas is-pannable" : "photo-map-canvas"}
            tabIndex={0}
            aria-label="World map. Use arrow keys to pan and plus or minus to zoom."
            onDoubleClick={(event) => {
              const rect = event.currentTarget.getBoundingClientRect();
              const point = { x: event.clientX - rect.left, y: event.clientY - rect.top };
              animateZoom(event.shiftKey ? 0.5 : 2, point);
            }}
            onPointerDown={(event) => {
              if (event.button !== 0 || view.zoom === 1) return;
              stopMotion();
              event.currentTarget.setPointerCapture(event.pointerId);
              drag.current = { x: event.clientX, y: event.clientY, view };
              flick.current = {
                x: event.clientX,
                y: event.clientY,
                time: event.timeStamp,
                vx: 0,
                vy: 0,
              };
            }}
            onPointerMove={(event) => {
              const origin = drag.current;
              if (!origin) return;
              dragPoint.current = { x: event.clientX, y: event.clientY };
              const f = flick.current;
              const dt = event.timeStamp - f.time;
              if (dt > 0) {
                // Smoothed pointer speed in pixels per millisecond.
                f.vx = 0.7 * f.vx + (0.3 * (event.clientX - f.x)) / dt;
                f.vy = 0.7 * f.vy + (0.3 * (event.clientY - f.y)) / dt;
                [f.x, f.y, f.time] = [event.clientX, event.clientY, event.timeStamp];
              }
              if (dragFrame.current !== null) return;
              dragFrame.current = requestAnimationFrame(() => {
                dragFrame.current = null;
                const point = dragPoint.current;
                if (!point || !drag.current) return;
                const scale = mapScale(size, origin.view.zoom);
                if (!scale) return;
                setView(
                  moveMap(
                    origin.view,
                    origin.view.latitude + (point.y - origin.y) / scale,
                    origin.view.longitude - (point.x - origin.x) / scale,
                    size,
                  ),
                );
              });
            }}
            onPointerUp={(event) => {
              const f = flick.current;
              const moving = drag.current && event.timeStamp - f.time < 80;
              if (moving && Math.hypot(f.vx, f.vy) > 0.1) {
                if (!window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
                  // Same direction as a drag: the map follows the pointer.
                  coast(f.vx, f.vy);
                }
              }
            }}
            onLostPointerCapture={() => {
              drag.current = null;
              dragPoint.current = null;
              if (dragFrame.current !== null) {
                cancelAnimationFrame(dragFrame.current);
                dragFrame.current = null;
              }
            }}
            onKeyDown={(event) => {
              if (event.metaKey || event.altKey || event.ctrlKey) return;
              if (event.key === "+" || event.key === "=" || event.key === "-") {
                event.preventDefault();
                zoomBy(event.key === "-" ? 0.5 : 2);
                return;
              }
              const step = 35 / view.zoom;
              const latitude =
                event.key === "ArrowUp" ? step : event.key === "ArrowDown" ? -step : 0;
              const longitude =
                event.key === "ArrowRight" ? step : event.key === "ArrowLeft" ? -step : 0;
              if (!latitude && !longitude) return;
              event.preventDefault();
              stopMotion();
              setView(moveMap(view, view.latitude + latitude, view.longitude + longitude, size));
            }}
          />
          {status === "ready" &&
            clusters.map(({ x, y, photos: cluster }) => {
              const first = cluster[0];
              return (
                <button
                  key={first.id}
                  type="button"
                  className="photo-map-marker"
                  style={{ left: x, top: y }}
                  aria-label={
                    cluster.length > 1
                      ? `${countLabel(cluster)} in this area`
                      : `${first.name}${first.kind === "video" ? ", video" : ""}`
                  }
                  aria-pressed={cluster.some((photo) => photo.id === selectedId)}
                  onClick={() => {
                    setGroup(new Set(cluster.map((photo) => photo.id)));
                    setSelectedId(first.id);
                    setLimit(PAGE_SIZE);
                    // Zoom in so the cluster's photos spread out.
                    stopMotion();
                    if (cluster.length > 1)
                      setView((current) => {
                        const next = fitView(cluster, size);
                        return next.zoom > current.zoom ? next : current;
                      });
                  }}
                >
                  <CachedThumbnail itemId={first.id} name="" size={128} eager />
                  {first.kind === "video" && <KindBadge kind="video" />}
                  {cluster.length > 1 && (
                    <span className="photo-map-count">{cluster.length.toLocaleString()}</span>
                  )}
                </button>
              );
            })}
          <div className="photo-map-controls" role="group" aria-label="Map controls">
            <button
              type="button"
              className="icon-button"
              aria-label="Zoom in"
              title="Zoom in"
              disabled={view.zoom >= MAX_ZOOM}
              onClick={() => zoomBy(2)}
            >
              <PlusIcon size={17} />
            </button>
            <button
              type="button"
              className="icon-button"
              aria-label="Zoom out"
              title="Zoom out"
              disabled={view.zoom <= 1}
              onClick={() => zoomBy(0.5)}
            >
              <MinusIcon size={17} />
            </button>
            <button
              type="button"
              className="quiet-button"
              disabled={view.zoom === 1}
              onClick={() => {
                stopMotion();
                setView(moveMap(WORLD_VIEW, WORLD_VIEW.latitude, 0, size));
              }}
            >
              World view
            </button>
          </div>
          <small className="photo-map-credit">Made with Natural Earth</small>
        </div>

        <aside aria-label="Map photos" className="photo-map-rail">
          {status === "loading" && <p role="status">Loading photo locations…</p>}
          {status === "error" && (
            <div className="photo-map-empty" role="alert">
              <p>Could not load photo locations.</p>
              <button
                type="button"
                className="quiet-button"
                onClick={() => {
                  setStatus("loading");
                  setRetry((value) => value + 1);
                }}
              >
                Try again
              </button>
            </div>
          )}
          {status === "ready" && !photos.length && (
            <div className="photo-map-empty">
              <MapPinIcon size={24} />
              <h2>No geotagged photos or videos</h2>
              <p>Media with GPS coordinates will appear here after import.</p>
            </div>
          )}
          {status === "ready" && photos.length > 0 && (
            <>
              <div className="photo-map-rail-heading">
                <div>
                  <h2>
                    {countLabel(groupPhotos)} {group ? "here" : "in view"}
                  </h2>
                  {groupPhotos.length > 0 && (
                    <small>
                      {[groupPlace, dateRange(groupPhotos)].filter(Boolean).join(" · ")}
                    </small>
                  )}
                </div>
                {(group || groupPhotos.length < photos.length) && (
                  <button type="button" className="quiet-button" onClick={showAll}>
                    Show all
                  </button>
                )}
              </div>
              {selected && (
                <div className="photo-map-preview">
                  <div className="photo-map-preview-image">
                    <CachedThumbnail
                      key={selected.id}
                      itemId={selected.id}
                      name={selected.name}
                      size={512}
                      eager
                      showStatus
                    />
                  </div>
                  <button
                    type="button"
                    className="photo-map-preview-close"
                    aria-label="Close preview"
                    onClick={() => setSelectedId(null)}
                  >
                    ×
                  </button>
                  <h3 title={selected.name}>{selected.name}</h3>
                  <p>
                    {formatItemDate(selected)} · {coordinate(selected.latitude, "N", "S")},{" "}
                    {coordinate(selected.longitude, "E", "W")}
                  </p>
                  <div className="photo-map-preview-actions">
                    <button
                      type="button"
                      className="primary-button"
                      disabled={opening}
                      onClick={() => void openInViewer(selected.id)}
                    >
                      Open
                    </button>
                    <button
                      type="button"
                      className="quiet-button"
                      disabled={opening}
                      onClick={() => void showInFinder(selected.id)}
                    >
                      Show in {fileManagerName()}
                    </button>
                  </div>
                </div>
              )}
              {!groupPhotos.length && (
                <p className="photo-map-hint">Nothing in this part of the map.</p>
              )}
              <div className="photo-map-strip">
                {placeGroups.map(([place, list]) => (
                  <section key={place} className="photo-map-place">
                    {/* A single group is already named in the heading above. */}
                    {(placeGroups.length > 1 || !groupPlace) && <h3>{place}</h3>}
                    <ul className="photo-map-grid">
                      {list.map((photo) => (
                        <li key={photo.id}>
                          <button
                            type="button"
                            onClick={() => selectPhoto(photo)}
                            aria-pressed={photo.id === selectedId}
                            aria-label={`${photo.name}, ${formatItemDate(photo)}${photo.kind === "video" ? ", video" : ""}`}
                            title={`${photo.name} · ${formatItemDate(photo)}`}
                          >
                            <CachedThumbnail itemId={photo.id} name="" size={128} />
                            {photo.kind === "video" && <KindBadge kind="video" />}
                          </button>
                        </li>
                      ))}
                    </ul>
                  </section>
                ))}
                {groupPhotos.length > limit && (
                  <button
                    type="button"
                    className="quiet-button"
                    onClick={() => setLimit((count) => count + PAGE_SIZE)}
                  >
                    Show more
                  </button>
                )}
              </div>
            </>
          )}
        </aside>
      </div>
    </section>
  );
}
