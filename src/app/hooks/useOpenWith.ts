import { useCallback, useEffect, useRef } from "react";
import { events, tauri } from "../../engine/commands/tauri";
import { useLibraryStore } from "../../engine/stores";
import type { MediaItem, OpenPath, ScanResult } from "../../engine/types/commands";
import type { ShowErrorNotice, ShowNotice } from "../types";
import { setScreen } from "../useNavigationStore";
import { isFolderInLibrary, parentFolder } from "../openWith";

interface UseOpenWithOptions {
  /** Play a library item: photos open in the viewer, videos in the player. */
  openViewer: (id: string) => void;
  /** Show files that are not in the library straight from disk, uncataloged. */
  openLoose: (items: MediaItem[]) => void;
  /** Import files, or index a folder wholesale. */
  importPaths: (paths: string[]) => Promise<ScanResult | null>;
  showNotice: ShowNotice;
  showErrorNotice: ShowErrorNotice;
}

/**
 * Finder "Open With" / double-click.
 *
 * The paths arrive at the process, not the page, so Rust queues them and emits
 * `open-paths-pending`. The queue is the single source of truth: drain it on
 * mount (covers a cold launch that happened before the page existed) and again
 * on every wake-up. Draining empties the queue, so the two routes cannot both
 * deliver the same open.
 *
 * A file inside a library source is imported (a refresh of its row) and played
 * as a library item. Any other file plays like Preview: shown from its path and
 * never cataloged, so it cannot leave an inferred folder group in the sidebar.
 * Its folder is only offered as an "Add folder" action, because double-clicking
 * one photo must not sweep in every neighbour on disk.
 */
export function useOpenWith(options: UseOpenWithOptions) {
  const optionsRef = useRef(options);
  optionsRef.current = options;
  // Only a file Finder handed over may list its folder, so remember which ones.
  const openedRef = useRef(new Set<string>());

  // Both only touch refs, so they stay stable for the effect below.
  const failFolder = useCallback(
    (error: unknown) => optionsRef.current.showErrorNotice(error, "Could not open the folder"),
    [],
  );

  const viewFolder = useCallback(
    (path: string) => {
      tauri.library
        .listOpenFileFolder(path)
        .then(({ items, truncated }) => {
          if (!items.length) return;
          optionsRef.current.openLoose(items);
          if (truncated) {
            optionsRef.current.showNotice(
              `Large folder: showing this file and ${items.length - 1} others.`,
            );
          }
        })
        .catch(failFolder);
    },
    [failFolder],
  );

  useEffect(() => {
    let cancelled = false;
    // Drains run one after another: two wakes in a row must not import at the
    // same time, and each takes its own slice of the queue.
    let chain: Promise<void> = Promise.resolve();

    const play = async (paths: string[]) => {
      const { importPaths, openViewer, openLoose, showNotice } = optionsRef.current;
      const libraryFolders = useLibraryStore.getState().folders.map((root) => root.path);
      const inLibrary = (path: string) => isFolderInLibrary(parentFolder(path), libraryFolders);

      if (paths.every(inLibrary)) {
        const result = await importPaths(paths);
        if (cancelled || !result?.items.length) return;
        // `import_files` orders by modification time, so the newest of a
        // multi-file open is the one that lands on screen.
        const item = result.items[0];
        // The imported file may sort outside the loaded page; the viewer needs
        // it in `items` to resolve the selection.
        useLibraryStore.getState().includeItem(item);
        openViewer(item.id);
        return;
      }

      // Newest first, like `import_files`.
      const items = await tauri.library.inspectOpenFiles(paths);
      if (cancelled || !items.length) return;
      const item = items[0];
      openLoose(items);

      const folder = parentFolder(item.path);
      if (folder !== "/" && !inLibrary(item.path)) {
        // Finder granted the file, not its folder: both choices go through the
        // backend, which only opens up the folder of a file that was opened.
        for (const opened of items) openedRef.current.add(opened.path);
        showNotice(`Opened “${item.name}”.`, undefined, {
          label: "View all in folder",
          run: () => viewFolder(item.path),
          alt: {
            label: "Add folder",
            run: () => {
              tauri.library
                .grantOpenFileFolder(item.path)
                .then((granted) => importPaths([granted]))
                .catch(failFolder);
            },
          },
        });
      }
    };

    const handle = async (paths: OpenPath[]) => {
      // Folders opened with the app are an explicit "index this folder", so
      // import them first and let the files below still take over the screen.
      for (const folder of paths.filter((entry) => entry.isDir)) {
        const result = await optionsRef.current.importPaths([folder.path]);
        if (cancelled) return;
        if (result?.items.length) setScreen("Library");
      }
      const files = paths.filter((entry) => !entry.isDir).map((entry) => entry.path);
      if (files.length) {
        if (cancelled) return;
        await play(files);
      }
    };

    const drain = () => {
      chain = chain
        .then(async () => {
          if (cancelled) return;
          const paths = await tauri.library.takePendingOpenPaths();
          if (cancelled || !paths.length) return;
          await handle(paths);
        })
        .catch((error: unknown) => {
          if (!cancelled) optionsRef.current.showErrorNotice(error, "Could not open the file");
        });
    };

    let unlisten: (() => void) | undefined;
    void (async () => {
      try {
        const stop = await events.onOpenPathsPending(drain);
        if (cancelled) stop();
        else {
          unlisten = stop;
          // Subscribe before draining so Finder events cannot land in a gap.
          drain();
        }
      } catch {
        /* browser preview has no Tauri event bridge */
      }
    })();

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [failFolder, viewFolder]);

  /** "View all in folder" for the file on screen, or undefined when it may not. */
  return (item: MediaItem) =>
    openedRef.current.has(item.path) ? () => viewFolder(item.path) : undefined;
}
