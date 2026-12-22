import type { RefObject } from "react";
import { tauri } from "../../engine/commands/tauri";
import { useKeyboard } from "../../engine/hooks/useKeyboard";
import { useLibraryStore, useSlideshowStore, useViewerStore } from "../../engine/stores";
import type { MediaItem } from "../../engine/types/media";
import type { Screen } from "../screen";
import { isExportShortcut } from "../shortcuts";
import type { ShowErrorNotice } from "../types";
import { setScreen, useNavigationStore } from "../useNavigationStore";

export interface AppShortcutContext {
  screen: Screen;
  viewerOrigin: Screen;
  /** True while any modal owns the keyboard (dialogs handle Enter/Escape). */
  modalOpen: boolean;
  searchInputRef: RefObject<HTMLInputElement | null>;
  toggleShortcutsCheatSheet: () => void;
  importFolder: () => void;
  importFiles: () => void;
  exportToBatch: () => void;
  navigateViewer: (delta: number) => void;
  openViewer: (id: string) => void;
  playbackItem: MediaItem | null;
  looseVideo: boolean;
  folderViewer: (item: MediaItem) => (() => void) | undefined;
  requestLooseDelete: (item: MediaItem) => void;
  showErrorNotice: ShowErrorNotice;
}

function isEditableTarget(target: HTMLElement) {
  return (
    target.isContentEditable ||
    target.tagName === "INPUT" ||
    target.tagName === "TEXTAREA" ||
    target.tagName === "SELECT"
  );
}

/**
 * The app-wide keyboard shortcuts. `useKeyboard` keeps the latest handler,
 * so the context passed on each render is always current.
 */
export function useAppShortcuts(context: AppShortcutContext) {
  useKeyboard([(e) => handleAppShortcut(e, context)]);
}

function openItem(context: AppShortcutContext, loose: boolean) {
  if (context.screen === "Video") return context.playbackItem;
  const viewer = useViewerStore.getState();
  return loose ? viewer.loose[viewer.looseIndex] : useLibraryStore.getState().viewerSelected;
}

/** ⌘C, ⌥⌘C and ⌘⌫ for the photo or video on screen. True when handled. */
function handleOpenItemShortcut(e: KeyboardEvent, context: AppShortcutContext) {
  const { screen } = context;
  if (screen !== "Viewer" && screen !== "Video") return false;
  if (!(e.metaKey || e.ctrlKey) || e.shiftKey || e.repeat) return false;
  if (isEditableTarget(e.target as HTMLElement)) return false;
  const viewer = useViewerStore.getState();
  const loose = screen === "Video" ? context.looseVideo : viewer.loose.length > 0;
  const item = openItem(context, loose);
  if (!item) return false;
  const failed = (error: unknown) => context.showErrorNotice(error, "Could not copy");
  // `code`, not `key`: Option turns C into "ç" on a Mac.
  if (e.code === "KeyC" && e.altKey) {
    void navigator.clipboard.writeText(item.path).catch(failed);
  } else if (e.key.toLowerCase() === "c" && !e.altKey) {
    // Selected text (file name, details) keeps the normal Copy.
    if (item.kind === "video" || window.getSelection()?.toString()) return false;
    void tauri.items.copyImage(item.path).catch(failed);
  } else if (e.key === "Backspace" && !e.altKey && loose) {
    context.requestLooseDelete(item);
  } else {
    return false;
  }
  e.preventDefault();
  return true;
}

function handleAppShortcut(e: KeyboardEvent, context: AppShortcutContext) {
  const { screen, viewerOrigin, modalOpen, searchInputRef } = context;
  const library = useLibraryStore.getState();
  const viewer = useViewerStore.getState();
  const mod = e.metaKey || e.ctrlKey;
  const key = e.key.toLowerCase();

  // ⌘/ / Ctrl+/ toggles the keyboard shortcuts cheat sheet.
  if (mod && key === "/") {
    e.preventDefault();
    context.toggleShortcutsCheatSheet();
    return;
  }

  // A slideshow owns the keyboard while it is open: its overlay handles
  // Escape/arrows/Space itself, and nothing underneath should react.
  if (useSlideshowStore.getState().isOpen) return;

  // While a modal is open, every key belongs to it (the dialogs own Enter
  // and Escape) instead of the global shortcut map.
  if (modalOpen) return;

  if (handleOpenItemShortcut(e, context)) return;

  // ⇧⌘O: view the folder of the opened file on screen. On the viewer and video
  // screens it never falls through to ⌘O, which would open the import picker.
  if (mod && e.shiftKey && key === "o" && (screen === "Viewer" || screen === "Video")) {
    e.preventDefault();
    const loose = screen === "Video" ? context.looseVideo : viewer.loose.length > 0;
    const item = openItem(context, loose);
    if (item) context.folderViewer(item)?.();
    return;
  }

  // ⌘[ / ⌘] walk Back and Forward, as in Finder and Safari.
  if (mod && (e.key === "[" || e.key === "]") && !isEditableTarget(e.target as HTMLElement)) {
    e.preventDefault();
    const navigation = useNavigationStore.getState();
    if (e.key === "[") navigation.goBack();
    else navigation.goForward();
    return;
  }
  if (mod && key === "o") {
    e.preventDefault();
    context.importFolder();
    return;
  }
  if (mod && key === "i") {
    e.preventDefault();
    context.importFiles();
    return;
  }
  if (isExportShortcut(e)) {
    e.preventDefault();
    context.exportToBatch();
    return;
  }
  if (mod && e.key === "\\") {
    e.preventDefault();
    library.toggleSidebar();
    return;
  }
  if (mod && e.altKey && key === "i") {
    e.preventDefault();
    library.toggleInspector();
    return;
  }
  if (mod && key === "a") {
    const target = e.target as HTMLElement;
    if (
      !isEditableTarget(target) &&
      (screen === "Library" || screen === "Hidden" || screen === "Albums")
    ) {
      e.preventDefault();
      const items = screen === "Hidden" ? library.hiddenItems : library.visibleItems;
      const selectedSet = new Set(library.selectedIds);
      const allSelected = items.length > 0 && items.every((item) => selectedSet.has(item.id));
      library.setSelectedIds(allSelected ? [] : items.map((item) => item.id));
      return;
    }
  }
  if (mod && key === "f") {
    const target = e.target as HTMLElement;
    if (!isEditableTarget(target)) {
      e.preventDefault();
      const findSearchInput = () =>
        searchInputRef.current ||
        (document.querySelector(".search-field input") as HTMLInputElement | null);
      // Both the Library and Hidden screens own a search field. Jump to
      // Library only when neither is on screen, then focus once mounted.
      if (screen !== "Library" && screen !== "Hidden" && screen !== "Video") {
        setScreen("Library");
        let attempts = 0;
        const tryFocus = () => {
          const input = findSearchInput();
          if (input) {
            input.focus();
            input.select();
            return;
          }
          if (attempts++ < 10) requestAnimationFrame(tryFocus);
        };
        requestAnimationFrame(tryFocus);
      } else {
        const input = findSearchInput();
        input?.focus();
        input?.select();
      }
    }
    return;
  }
  // Arrows stay on the video player (10 s skip); the photo viewer keeps
  // ←/→ for navigating, so only that screen gets the global navigation.
  if (screen === "Viewer" && !e.defaultPrevented) {
    const editable = isEditableTarget(e.target as HTMLElement);
    if (!editable && e.key === "ArrowRight") {
      context.navigateViewer(1);
    }
    if (!editable && e.key === "ArrowLeft") {
      context.navigateViewer(-1);
    }
  }
  if (e.key === "Escape") {
    if (screen === "Viewer" && isEditableTarget(e.target as HTMLElement)) {
      // Leave the inspector's tag field first, not the photo.
      (e.target as HTMLElement).blur();
    } else if (screen === "Viewer") {
      viewer.close();
      setScreen(viewerOrigin || "Library");
    } else if (screen === "Video") {
      setScreen(viewerOrigin || "Library");
    } else if (library.showInspector) {
      library.toggleInspector();
    }
  }
  if (e.key === "Enter" && mod && screen === "Hidden" && library.inspectedId) {
    // HiddenScreen owns the reveal confirmation, so route the shortcut
    // through it instead of opening the viewer directly.
    e.preventDefault();
    window.dispatchEvent(
      new CustomEvent("mac-gallery:open-hidden", {
        detail: { id: library.inspectedId },
      }),
    );
    return;
  }
  if (e.key === "Enter" && mod && screen === "Library" && library.inspectedId) {
    context.openViewer(library.inspectedId);
  }
}
