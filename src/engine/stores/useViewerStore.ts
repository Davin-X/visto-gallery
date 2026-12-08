import { create } from "zustand";
import { devtools } from "zustand/middleware";
import { useLibraryStore } from "./useLibraryStore";
import { debugLog, useSettingsStore } from "./useSettingsStore";
import { clampZoom, stepZoom } from "../utils/zoom";
import type { MediaItem } from "../types/media";

export interface ViewerState {
  // State
  isOpen: boolean;
  zoom: number;
  fitMode: "fit" | "actual" | "fill";
  rotation: number; // 0, 90, 180, 270
  flipX: boolean; // horizontal flip
  /** Files opened from Finder that are not in the catalog; empty otherwise. */
  loose: MediaItem[];
  looseIndex: number;

  // Actions
  open: (itemId?: string) => void;
  /** Show uncataloged files. They never enter the library store. */
  openLoose: (items: MediaItem[]) => void;
  navigateLoose: (delta: number) => void;
  selectLoose: (id: string) => void;
  removeLoose: (id: string) => void;
  close: () => void;
  navigate: (delta: number) => void;
  setZoom: (zoom: number) => void;
  zoomIn: () => void;
  zoomOut: () => void;
  resetZoom: () => void;
  toggleFitMode: () => void;
  setFitMode: (mode: "fit" | "actual" | "fill") => void;
  setRotation: (deg: number) => void;
  rotate: (delta: number) => void;
  toggleFlip: () => void;
  resetTransform: () => void;
  toggleFullscreen: () => Promise<void>;
}

export const useViewerStore = create<ViewerState>()(
  devtools(
    (set, get) => ({
      isOpen: false,
      zoom: 100,
      fitMode: "fit",
      rotation: 0,
      flipX: false,
      loose: [],
      looseIndex: 0,

      open: (itemId) => {
        const { inspectedId, viewerSelected } = useLibraryStore.getState();
        const targetId = itemId || inspectedId || viewerSelected?.id;
        if (targetId) {
          // Opening the viewer moves inspection only - the user's
          // multi-selection must survive a trip through the viewer.
          useLibraryStore.getState().inspectItem(targetId);
          // Honor the viewer_zoom_behavior setting on open; fall back to "fit".
          const stored = useSettingsStore.getState().viewerZoomBehavior;
          const fitMode = stored === "last" ? get().fitMode : (stored as "fit" | "actual" | "fill");
          set({
            isOpen: true,
            zoom: 100,
            fitMode,
            rotation: 0,
            flipX: false,
            loose: [],
          });
        }
      },

      openLoose: (items) => {
        const stored = useSettingsStore.getState().viewerZoomBehavior;
        const fitMode = stored === "last" ? get().fitMode : (stored as "fit" | "actual" | "fill");
        set({
          isOpen: true,
          zoom: 100,
          fitMode,
          rotation: 0,
          flipX: false,
          loose: items,
          looseIndex: 0,
        });
      },

      navigateLoose: (delta) => {
        const { loose, looseIndex } = get();
        if (loose.length < 2) return;
        set({
          looseIndex: (looseIndex + delta + loose.length) % loose.length,
          rotation: 0,
          flipX: false,
        });
      },

      selectLoose: (id) => {
        const index = get().loose.findIndex((item) => item.id === id);
        if (index >= 0) set({ looseIndex: index, rotation: 0, flipX: false });
      },

      // The next file takes the removed one's place, wrapping at the end.
      removeLoose: (id) => {
        const { loose, looseIndex } = get();
        const index = loose.findIndex((item) => item.id === id);
        if (index < 0) return;
        const rest = loose.filter((item) => item.id !== id);
        const kept = index < looseIndex ? looseIndex - 1 : looseIndex;
        set({
          loose: rest,
          looseIndex: kept < rest.length ? kept : 0,
          rotation: 0,
          flipX: false,
        });
      },

      close: () => set({ isOpen: false, zoom: 100, rotation: 0, flipX: false, loose: [] }),

      navigate: (delta) => {
        const { viewerItems, viewerSelected } = useLibraryStore.getState();
        if (!viewerSelected || viewerItems.length === 0) return;
        const currentIndex = viewerItems.findIndex((i) => i.id === viewerSelected.id);
        const nextIndex = (currentIndex + delta + viewerItems.length) % viewerItems.length;
        useLibraryStore.getState().inspectItem(viewerItems[nextIndex].id);
        // Each photo starts untransformed - a rotation applied to one image
        // must not leak onto the next one.
        set({ rotation: 0, flipX: false });
      },

      setZoom: (zoom) => set({ zoom: clampZoom(zoom) }),

      zoomIn: () => set((s) => ({ zoom: stepZoom(s.zoom, 1) })),

      zoomOut: () => set((s) => ({ zoom: stepZoom(s.zoom, -1) })),

      resetZoom: () => set({ zoom: 100, fitMode: "fit" }),

      toggleFitMode: () =>
        set((s) => ({
          fitMode: s.fitMode === "fit" ? "actual" : s.fitMode === "actual" ? "fill" : "fit",
          zoom: 100,
        })),
      setFitMode: (mode) => set({ fitMode: mode }),

      setRotation: (deg) => set({ rotation: ((deg % 360) + 360) % 360 }),

      rotate: (delta) => set((s) => ({ rotation: (((s.rotation + delta) % 360) + 360) % 360 })),

      toggleFlip: () => set((s) => ({ flipX: !s.flipX })),

      resetTransform: () => set({ rotation: 0, flipX: false }),

      toggleFullscreen: async () => {
        try {
          if (document.fullscreenElement) {
            await document.exitFullscreen();
          } else {
            await document.querySelector(".viewer-stage")?.requestFullscreen();
          }
        } catch {
          debugLog("Fullscreen not available");
        }
      },
    }),
    { name: "viewer-store" },
  ),
);

export const useViewerOpen = () => useViewerStore((s) => s.isOpen);
export const useViewerZoom = () => useViewerStore((s) => s.zoom);
export const useViewerFitMode = () => useViewerStore((s) => s.fitMode);
export const useViewerRotation = () => useViewerStore((s) => s.rotation);
export const useViewerFlipX = () => useViewerStore((s) => s.flipX);
