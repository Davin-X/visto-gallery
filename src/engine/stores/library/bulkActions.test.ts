/// <reference types="vitest/globals" />
import { vi } from "vitest";
import { makeMediaItem } from "../../../test/fixtures";
import { tauri } from "../../commands/tauri";
import { useLibraryStore } from "../useLibraryStore";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn() }));

// Select all selects matching items the grid has not loaded yet.
const ids = ["loaded", "unloaded"];

beforeEach(() => {
  useLibraryStore.setState({
    items: [makeMediaItem({ id: "loaded" })],
    hiddenItems: [],
    selectedIds: ids,
    loadItemsPage: async () => {},
    loadHiddenItems: async () => {},
  });
});

test("favorite, rating and color label reach selected items that are not loaded", async () => {
  const favorite = vi.spyOn(tauri.items, "toggleFavorite").mockResolvedValue(undefined);
  const rating = vi.spyOn(tauri.items, "setRating").mockResolvedValue(undefined);
  const label = vi.spyOn(tauri.items, "setColorLabel").mockResolvedValue(undefined);
  const store = useLibraryStore.getState();

  await store.setFavoriteForIds(ids, true);
  await store.setRatingForIds(ids, 4);
  await store.setColorLabelForIds(ids, "red");

  expect(favorite).toHaveBeenCalledWith(ids, true);
  expect(rating).toHaveBeenCalledWith(ids, 4);
  expect(label).toHaveBeenCalledWith(ids, "red");
  expect(useLibraryStore.getState().items[0]).toMatchObject({
    favorite: true,
    rating: 4,
    colorLabel: "red",
  });
});

test("hiding reaches items that are not loaded, and album counts include them", async () => {
  const hide = vi.spyOn(tauri.items, "toggleHidden").mockResolvedValue(undefined);
  vi.spyOn(tauri.library, "getFolders").mockResolvedValue([]);
  const fetch = vi
    .spyOn(tauri.library, "getItemsByIds")
    .mockResolvedValue([makeMediaItem({ id: "unloaded", albumIds: ["trip"] })]);
  useLibraryStore.setState({
    albums: [
      {
        id: "trip",
        name: "Trip",
        colorIndex: 0,
        itemCount: 3,
        itemSize: 0,
        itemIds: [],
        createdAt: 0,
        updatedAt: 0,
      },
    ],
  });

  await useLibraryStore.getState().setHiddenForIds(ids, true);

  expect(fetch).toHaveBeenCalledWith(["unloaded"]);
  expect(hide).toHaveBeenCalledWith(ids, true);
  const state = useLibraryStore.getState();
  expect(state.items).toEqual([]);
  expect(state.selectedIds).toEqual([]);
  expect(state.albums[0].itemCount).toBe(2);
});
