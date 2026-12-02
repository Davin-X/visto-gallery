import { beforeEach, describe, expect, it } from "vitest";
import { makeMediaItem } from "../../test/fixtures";
import { useLibraryStore } from "./useLibraryStore";
import { useViewerStore } from "./useViewerStore";

describe("useViewerStore loose files", () => {
  beforeEach(() => useViewerStore.getState().close());

  it("walks opened files without touching the library selection", () => {
    const inspectedBefore = useLibraryStore.getState().inspectedId;
    const items = ["a", "b", "c"].map((id) => makeMediaItem({ id, path: `/tmp/${id}.jpg` }));
    const viewer = useViewerStore.getState();

    viewer.openLoose(items);
    expect(useViewerStore.getState()).toMatchObject({ isOpen: true, looseIndex: 0 });

    viewer.navigateLoose(-1);
    expect(useViewerStore.getState().looseIndex).toBe(2);
    viewer.selectLoose("b");
    expect(useViewerStore.getState().looseIndex).toBe(1);
    expect(useLibraryStore.getState().inspectedId).toBe(inspectedBefore);

    viewer.close();
    expect(useViewerStore.getState().loose).toEqual([]);
  });
});
