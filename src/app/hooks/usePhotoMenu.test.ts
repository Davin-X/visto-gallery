import { beforeEach, describe, expect, it, vi } from "vitest";
import { useLibraryStore } from "../../engine/stores";
import { makeMediaItem } from "../../test/fixtures";
import { menuEnabled, runPhotoMenuAction } from "./usePhotoMenu";

const a = makeMediaItem({ id: "a", favorite: true });
const b = makeMediaItem({ id: "b", favorite: false });
const context = {
  screen: "Library" as const,
  openItem: null,
  loose: false,
  selectedIds: ["a", "b"],
  blocked: false,
  inspectorAvailable: true,
  canGoBack: true,
  canGoForward: false,
};
const actions = { requestDelete: vi.fn(), requestLooseDelete: vi.fn(), onError: vi.fn() };

beforeEach(() => vi.clearAllMocks());

describe("menuEnabled", () => {
  it("offers photo actions for a selection, but viewer actions only in the viewer", () => {
    expect(menuEnabled(context)).toMatchObject({
      photo_favorite: true,
      photo_trash: true,
      "photo_rotate-left": false,
      view_zoom_in: false,
      go_back: true,
      go_forward: false,
    });
    expect(menuEnabled({ ...context, screen: "Viewer", openItem: a })).toMatchObject({
      "photo_rotate-left": true,
      view_zoom_in: true,
    });
    // A selection left behind in the Library must not be trashed from Settings.
    expect(menuEnabled({ ...context, screen: "Settings" }).photo_trash).toBe(false);
  });

  it("only offers Trash and view changes for a file outside the library", () => {
    expect(menuEnabled({ ...context, screen: "Viewer", openItem: a, loose: true })).toMatchObject({
      photo_favorite: false,
      photo_trash: true,
      "photo_rotate-left": true,
    });
  });

  it("turns everything off behind a dialog", () => {
    expect(Object.values(menuEnabled({ ...context, blocked: true }))).not.toContain(true);
  });
});

describe("runPhotoMenuAction", () => {
  it("toggles favorites by the right-click menu's rule, and rates", async () => {
    const setFavoriteForIds = vi.fn();
    const setRatingForIds = vi.fn();
    useLibraryStore.setState({ items: [a, b], setFavoriteForIds, setRatingForIds });

    await runPhotoMenuAction("favorite", context, actions);
    expect(setFavoriteForIds).toHaveBeenCalledWith(["a", "b"], false);
    await runPhotoMenuAction("favorite", { ...context, selectedIds: ["b"] }, actions);
    expect(setFavoriteForIds).toHaveBeenLastCalledWith(["b"], true);
    await runPhotoMenuAction("rate-3", context, actions);
    expect(setRatingForIds).toHaveBeenCalledWith(["a", "b"], 3);
  });

  it("asks before moving to Trash, and keeps loose files out of the library delete", async () => {
    await runPhotoMenuAction("trash", context, actions);
    expect(actions.requestDelete).toHaveBeenCalledWith(["a", "b"]);
    await runPhotoMenuAction(
      "trash",
      { ...context, screen: "Viewer", openItem: a, loose: true },
      actions,
    );
    expect(actions.requestLooseDelete).toHaveBeenCalledWith(a);
    expect(actions.requestDelete).toHaveBeenCalledTimes(1);
  });
});
