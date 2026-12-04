// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from "vitest";
import { tauri } from "../../commands/tauri";
import { useLibraryStore } from "../useLibraryStore";

describe("library paging", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
  });

  it("finishes an items load when a catalog load starts meanwhile", async () => {
    (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {};
    let answer: (page: { items: []; hasMore: boolean }) => void = () => {};
    vi.spyOn(tauri.library, "getItems").mockReturnValue(new Promise((done) => (answer = done)));
    vi.spyOn(tauri.albums, "getOverviews").mockResolvedValue([]);
    vi.spyOn(tauri.smartAlbums, "get").mockResolvedValue([]);
    vi.spyOn(tauri.albums, "getTags").mockResolvedValue([]);
    vi.spyOn(tauri.library, "getFolders").mockResolvedValue([]);

    const items = useLibraryStore.getState().loadItemsPage();
    await useLibraryStore.getState().loadCatalogMetadata();
    answer({ items: [], hasMore: false });
    await items;

    expect(useLibraryStore.getState().refreshingLibrary).toBe(false);
    expect(useLibraryStore.getState().loadedViewKey).not.toBeNull();
  });
});
