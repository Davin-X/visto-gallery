import { renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { makeLibraryFolder, makeMediaItem } from "../../test/fixtures";
import type { OpenPath, ScanResult } from "../../engine/types/commands";
import type { NoticeAction } from "../types";
import { useOpenWith } from "./useOpenWith";

const mocks = vi.hoisted(() => ({
  takePendingOpenPaths: vi.fn<() => Promise<OpenPath[]>>(),
  inspectOpenFiles: vi.fn(async (paths: string[]) =>
    paths.map((path, index) => makeMediaItem({ id: `loose-${index}`, path, name: "a.jpg" })),
  ),
  listOpenFileFolder: vi.fn(async (path: string) => ({
    items: [
      makeMediaItem({ id: "opened", path, name: "a.jpg" }),
      makeMediaItem({ id: "next", path: "/Users/me/Pictures/b.jpg", name: "b.jpg" }),
    ],
    truncated: false,
  })),
  grantOpenFileFolder: vi.fn(async (path: string) => path.slice(0, path.lastIndexOf("/"))),
  onOpenPathsPending: vi.fn(async (_callback: () => void) => () => {}),
  includeItem: vi.fn(),
  setScreen: vi.fn(),
  library: { folders: [] as Array<{ path: string }> },
  wake: null as null | (() => void),
}));

vi.mock("../../engine/commands/tauri", () => ({
  tauri: {
    library: {
      takePendingOpenPaths: mocks.takePendingOpenPaths,
      inspectOpenFiles: mocks.inspectOpenFiles,
      listOpenFileFolder: mocks.listOpenFileFolder,
      grantOpenFileFolder: mocks.grantOpenFileFolder,
    },
  },
  events: {
    onOpenPathsPending: async (callback: () => void) => {
      mocks.wake = callback;
      return mocks.onOpenPathsPending(callback);
    },
  },
}));

vi.mock("../../engine/stores", () => {
  const useLibraryStore = Object.assign(
    (selector: (state: typeof mocks.library) => unknown) => selector(mocks.library),
    { getState: () => ({ ...mocks.library, includeItem: mocks.includeItem }) },
  );
  return { useLibraryStore };
});

vi.mock("../useNavigationStore", () => ({ setScreen: mocks.setScreen }));

function scanResult(paths: string[]): ScanResult {
  return {
    items: paths.map((path, index) => makeMediaItem({ id: `item-${index}`, path, name: "a.jpg" })),
    discoveredCount: paths.length,
    removedCount: 0,
    cancelled: false,
    totalSize: 0,
    duration: 0,
  };
}

function renderOpenWith(overrides: { folders?: string[] } = {}) {
  mocks.library.folders = (overrides.folders ?? []).map((path) => makeLibraryFolder({ path }));
  const importPaths = vi.fn(async (paths: string[]) => scanResult(paths));
  const openViewer = vi.fn();
  const openLoose = vi.fn();
  const showNotice = vi.fn();
  const showErrorNotice = vi.fn();
  const rendered = renderHook(() =>
    useOpenWith({ openViewer, openLoose, importPaths, showNotice, showErrorNotice }),
  );
  return { ...rendered, importPaths, openViewer, openLoose, showNotice, showErrorNotice };
}

function noticeAction(showNotice: ReturnType<typeof vi.fn>): NoticeAction | undefined {
  return showNotice.mock.calls.find((call) => call[2])?.[2] as NoticeAction | undefined;
}

describe("useOpenWith", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mocks.wake = null;
    mocks.takePendingOpenPaths.mockResolvedValue([]);
  });

  it("plays a file outside the library without cataloging it", async () => {
    mocks.takePendingOpenPaths.mockResolvedValue([
      { path: "/Users/me/Pictures/a.jpg", isDir: false },
    ]);
    const { result, importPaths, openViewer, openLoose, showNotice } = renderOpenWith();

    await waitFor(() =>
      expect(openLoose).toHaveBeenCalledWith([
        expect.objectContaining({ path: "/Users/me/Pictures/a.jpg" }),
      ]),
    );
    expect(mocks.inspectOpenFiles).toHaveBeenCalledWith(["/Users/me/Pictures/a.jpg"]);
    expect(importPaths).not.toHaveBeenCalled();
    expect(mocks.includeItem).not.toHaveBeenCalled();
    expect(openViewer).not.toHaveBeenCalled();

    const action = noticeAction(showNotice);
    expect(action?.label).toBe("View all in folder");
    action?.run();
    await waitFor(() => expect(openLoose).toHaveBeenCalledTimes(2));
    expect(openLoose).toHaveBeenLastCalledWith([
      expect.objectContaining({ path: "/Users/me/Pictures/a.jpg" }),
      expect.objectContaining({ path: "/Users/me/Pictures/b.jpg" }),
    ]);

    // The viewer can list the folder again, but only from a file Finder opened.
    expect(result.current(makeMediaItem({ path: "/Users/me/Pictures/b.jpg" }))).toBeUndefined();
    result.current(makeMediaItem({ path: "/Users/me/Pictures/a.jpg" }))?.();
    await waitFor(() => expect(openLoose).toHaveBeenCalledTimes(3));

    expect(action?.alt?.label).toBe("Add folder");
    action?.alt?.run();
    await waitFor(() => expect(importPaths).toHaveBeenLastCalledWith(["/Users/me/Pictures"]));
    expect(mocks.grantOpenFileFolder).toHaveBeenCalledWith("/Users/me/Pictures/a.jpg");
  });

  it("plays a file inside a source as a library item", async () => {
    mocks.takePendingOpenPaths.mockResolvedValue([
      { path: "/Users/me/Pictures/a.jpg", isDir: false },
    ]);
    const { importPaths, openViewer, openLoose, showNotice } = renderOpenWith({
      folders: ["/Users/me/Pictures"],
    });

    await waitFor(() => expect(openViewer).toHaveBeenCalledWith("item-0"));
    expect(importPaths).toHaveBeenCalledWith(["/Users/me/Pictures/a.jpg"]);
    expect(mocks.includeItem).toHaveBeenCalledWith(
      expect.objectContaining({ id: "item-0", path: "/Users/me/Pictures/a.jpg" }),
    );
    expect(mocks.inspectOpenFiles).not.toHaveBeenCalled();
    expect(openLoose).not.toHaveBeenCalled();
    expect(noticeAction(showNotice)).toBeUndefined();
  });

  it("indexes a drained folder and lands on the library", async () => {
    mocks.takePendingOpenPaths.mockResolvedValue([{ path: "/Users/me/Pictures", isDir: true }]);
    const { importPaths, openViewer, openLoose } = renderOpenWith();

    await waitFor(() => expect(importPaths).toHaveBeenCalledWith(["/Users/me/Pictures"]));
    expect(mocks.setScreen).toHaveBeenCalledWith("Library");
    expect(openViewer).not.toHaveBeenCalled();
    expect(openLoose).not.toHaveBeenCalled();
    expect(mocks.inspectOpenFiles).not.toHaveBeenCalled();
  });

  it("ignores an empty queue", async () => {
    const { importPaths, openViewer } = renderOpenWith();

    await waitFor(() => expect(mocks.takePendingOpenPaths).toHaveBeenCalled());
    expect(importPaths).not.toHaveBeenCalled();
    expect(openViewer).not.toHaveBeenCalled();
  });

  it("drains again when Rust says a path arrived", async () => {
    const { openLoose } = renderOpenWith();
    await waitFor(() => expect(mocks.wake).not.toBeNull());

    mocks.takePendingOpenPaths.mockResolvedValue([
      { path: "/Users/me/Pictures/b.jpg", isDir: false },
    ]);
    mocks.wake?.();

    await waitFor(() => expect(openLoose).toHaveBeenCalled());
    expect(mocks.inspectOpenFiles).toHaveBeenCalledWith(["/Users/me/Pictures/b.jpg"]);
  });

  it("does not lose a path arriving as the listener is attached", async () => {
    mocks.onOpenPathsPending.mockImplementationOnce(async (callback) => {
      mocks.takePendingOpenPaths
        .mockResolvedValueOnce([{ path: "/Users/me/Pictures/c.jpg", isDir: false }])
        .mockResolvedValueOnce([]);
      callback();
      return () => {};
    });

    const { openLoose } = renderOpenWith();

    await waitFor(() => expect(openLoose).toHaveBeenCalled());
    expect(mocks.takePendingOpenPaths).toHaveBeenCalledTimes(2);
    expect(mocks.inspectOpenFiles).toHaveBeenCalledTimes(1);
    expect(mocks.inspectOpenFiles).toHaveBeenCalledWith(["/Users/me/Pictures/c.jpg"]);
  });
});
