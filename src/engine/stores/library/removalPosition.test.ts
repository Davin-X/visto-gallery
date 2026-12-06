import { afterEach, describe, expect, it, vi } from "vitest";
import { makeMediaItem } from "../../../test/fixtures";
import { tauri } from "../../commands/tauri";
import { useLibraryStore } from "../useLibraryStore";
import { timelineKey } from "../../../screens/timeline/monthCache";
import { itemMonthKey } from "../../utils/mediaDate";
import { nextInspected } from "./selection";
import type { LibraryState } from "./types";

const items = ["a", "b", "c", "d"].map((id) => makeMediaItem({ id, kind: "photo" }));

function after(inspectedId: string, removed: string[], patch: Partial<LibraryState> = {}) {
  const state = { screen: "Viewer", viewerItems: items, inspectedId, ...patch } as LibraryState;
  return nextInspected(state, removed);
}

describe("nextInspected", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    useLibraryStore.setState({ layout: "grid", timelineCache: undefined });
  });

  it("moves to the next item, or the previous one at the end", () => {
    expect(after("b", ["b"])).toBe("c");
    expect(after("b", ["b", "c"])).toBe("d");
    expect(after("d", ["d"])).toBe("c");
    expect(after("c", ["c", "d"])).toBe("b");
    expect(after("a", ["a", "b", "c", "d"])).toBeNull();
  });

  it("leaves other removals alone and clears inspection outside the viewer", () => {
    expect(after("b", ["c"])).toBe("b");
    expect(after("b", ["b"], { screen: "Library" })).toBeNull();
  });

  it("steps over videos unless a video was removed", () => {
    const mixed = [
      makeMediaItem({ id: "p", kind: "photo" }),
      makeMediaItem({ id: "v", kind: "video" }),
      makeMediaItem({ id: "q", kind: "photo" }),
    ];
    expect(after("p", ["p"], { viewerItems: mixed })).toBe("q");
    expect(after("v", ["v"], { viewerItems: mixed })).toBe("q");
  });

  it("keeps the viewer's place after a delete", async () => {
    useLibraryStore.setState({ items, screen: "Viewer", viewerScope: "library", filter: "All" });
    useLibraryStore.getState().refreshDerived();
    useLibraryStore.getState().inspectItem("c");
    vi.spyOn(tauri.items, "moveToTrash").mockResolvedValue({ trashed: ["c"], failed: [] });

    await useLibraryStore.getState().deleteItems(["c"]);

    expect(useLibraryStore.getState().viewerSelected?.id).toBe("d");
  });

  it("keeps the next photo when the Timeline cache holds the neighbors", async () => {
    useLibraryStore.setState({
      items: items.slice(0, 2),
      totalCount: 4,
      screen: "Viewer",
      viewerScope: "library",
      filter: "All",
      layout: "timeline",
    });
    const view = timelineKey(useLibraryStore.getState(), false);
    const pages = new Map([[itemMonthKey(items[0]), { items, nextCursor: null }]]);
    useLibraryStore.setState({ timelineCache: { view, pages } });
    useLibraryStore.getState().refreshDerived();
    useLibraryStore.getState().inspectItem("c");
    vi.spyOn(tauri.items, "moveToTrash").mockResolvedValue({ trashed: ["c"], failed: [] });

    await useLibraryStore.getState().deleteItems(["c"]);

    const state = useLibraryStore.getState();
    expect(state.viewerSelected?.id).toBe("d");
    expect(state.viewerItems.map((item) => item.id)).toEqual(["a", "b", "d"]);
  });

  it("falls back to the first item when a reload drops the neighbor", () => {
    useLibraryStore.setState({ items, screen: "Viewer", viewerScope: "library", filter: "All" });
    useLibraryStore.getState().refreshDerived();
    useLibraryStore.setState({ inspectedId: "gone" });
    useLibraryStore.getState().refreshDerived();
    expect(useLibraryStore.getState().viewerSelected).toBeNull();

    useLibraryStore.getState().clearLostInspection();

    expect(useLibraryStore.getState().viewerSelected?.id).toBe("a");
  });

  it("lands on a real photo after hiding when the reload drops the neighbor", async () => {
    useLibraryStore.setState({ items, screen: "Viewer", viewerScope: "library", filter: "All" });
    useLibraryStore.getState().refreshDerived();
    useLibraryStore.getState().inspectItem("c");
    vi.spyOn(tauri.items, "toggleHidden").mockResolvedValue(undefined);
    vi.spyOn(tauri.library, "getFolders").mockResolvedValue([]);
    // The reload brings back only the first page, without the neighbor "d".
    const reload = async () => {
      useLibraryStore.setState({ items: items.slice(0, 2) });
      useLibraryStore.getState().refreshDerived();
    };
    useLibraryStore.setState({ loadItemsPage: reload, loadHiddenItems: async () => {} });

    await useLibraryStore.getState().setHiddenForIds(["c"], true);
    await vi.waitFor(() => expect(useLibraryStore.getState().viewerSelected?.id).toBe("a"));
  });
});
