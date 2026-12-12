import { useCallback, useEffect, useMemo, useState, type RefObject } from "react";
import { displayPixelRatio, stepDisplayedZoom } from "../../engine/utils/zoom";

type Size = { width?: number | null; height?: number | null };

/**
 * The photo's displayed size and the zoom as display pixels (100% = 1:1) for
 * the toolbar. Sizes are the larger of catalog and decoded, as the Fit cap in
 * `buildViewerImageStyle` uses: either can be a stand-in (a preview, a stale row).
 */
export function useDisplayZoom(
  stageRef: RefObject<HTMLElement | null>,
  catalog: Size | null,
  decoded: Size | null,
  rotation: number,
  {
    fitMode,
    zoom,
    onSetZoom,
  }: { fitMode: "fit" | "actual" | "fill"; zoom: number; onSetZoom: (zoom: number) => void },
) {
  const imageW = Math.max(catalog?.width ?? 0, decoded?.width ?? 0);
  const imageH = Math.max(catalog?.height ?? 0, decoded?.height ?? 0);
  // The photo as displayed (after rotation), when its size is known.
  const shownSize = useMemo(
    () =>
      imageW && imageH
        ? rotation % 180
          ? { width: imageH, height: imageW }
          : { width: imageW, height: imageH }
        : null,
    [imageW, imageH, rotation],
  );
  const [stageSize, setStageSize] = useState({ width: 0, height: 0 });
  useEffect(() => {
    const stage = stageRef.current;
    if (!stage || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(([entry]) =>
      setStageSize({ width: entry.contentRect.width, height: entry.contentRect.height }),
    );
    observer.observe(stage);
    return () => observer.disconnect();
  }, [stageRef, catalog]);
  const pixelRatio = shownSize
    ? displayPixelRatio(fitMode, stageSize, shownSize, window.devicePixelRatio || 1)
    : null;
  const stepViewerZoom = useCallback(
    (direction: 1 | -1) => onSetZoom(stepDisplayedZoom(zoom, pixelRatio, direction)),
    [zoom, onSetZoom, pixelRatio],
  );
  return { shownSize, pixelRatio, stepViewerZoom };
}
