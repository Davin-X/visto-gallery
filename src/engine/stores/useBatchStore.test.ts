/// <reference types="vitest/globals" />
import { vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn() }));
vi.mock("../commands/tauri", () => ({
  tauri: {
    batch: { export: vi.fn(), cancel: vi.fn() },
    library: { getItemsByIds: vi.fn() },
  },
  events: { onBatchProgress: vi.fn().mockResolvedValue(() => {}) },
}));
const library = vi.hoisted(() => ({
  selectedIds: new Set<string>(),
  items: [] as Array<{ id: string; path: string }>,
}));
vi.mock("./useLibraryStore", () => ({ useLibraryStore: { getState: () => library } }));

import { tauri } from "../commands/tauri";
import { useBatchStore } from "./useBatchStore";

beforeEach(() => {
  useBatchStore.getState().reset();
});

test("a batch export keeps metadata unless stripping is turned on", () => {
  expect(useBatchStore.getState().stripMetadata).toBe(false);

  useBatchStore.getState().setRemoveLocation(true);
  expect(useBatchStore.getState().removeLocation).toBe(true);
  useBatchStore.getState().setStripMetadata(true);
  expect(useBatchStore.getState().stripMetadata).toBe(true);

  useBatchStore.getState().reset();
  expect(useBatchStore.getState().stripMetadata).toBe(false);
});

test("a chosen preset is sent as a complete look without rotation or flip", async () => {
  library.selectedIds = new Set(["1"]);
  library.items = [{ id: "1", path: "/photos/a.jpg" }];
  useBatchStore.getState().setOutputFolder("/out");

  await useBatchStore.getState().exportBatch();
  expect(vi.mocked(tauri.batch.export).mock.lastCall?.[0].look).toBeUndefined();

  useBatchStore.getState().setPreset({
    id: "p1",
    name: "Warm",
    edits: {
      exposure: 0,
      contrast: 0,
      warmth: 20,
      shadows: 0,
      highlights: 0,
      saturation: 0,
      rotation: 90,
      flip: true,
    },
    createdAt: 0,
    updatedAt: 0,
  });
  await useBatchStore.getState().exportBatch();
  expect(vi.mocked(tauri.batch.export).mock.lastCall?.[0].look).toEqual({
    exposure: 0,
    contrast: 0,
    warmth: 20,
    shadows: 0,
    highlights: 0,
    saturation: 0,
    rotation: 0,
    flip: false,
  });
});

test("exporting a selection that spans unloaded pages fetches every selected item", async () => {
  library.selectedIds = new Set(["1", "2", "3"]);
  library.items = [{ id: "1", path: "/photos/a.jpg" }];
  vi.mocked(tauri.library.getItemsByIds).mockResolvedValue([
    { id: "1", path: "/photos/a.jpg" },
    { id: "2", path: "/photos/b.jpg" },
    { id: "3", path: "/photos/c.jpg" },
  ] as never);
  useBatchStore.getState().setOutputFolder("/out");

  await useBatchStore.getState().exportBatch();
  expect(tauri.library.getItemsByIds).toHaveBeenCalledWith(["1", "2", "3"]);
  expect(vi.mocked(tauri.batch.export).mock.lastCall?.[0].items).toHaveLength(3);
});

test("a failed or short lookup blocks the export instead of exporting a subset", async () => {
  library.selectedIds = new Set(["1", "2", "3"]);
  library.items = [{ id: "1", path: "/photos/a.jpg" }];
  useBatchStore.getState().setOutputFolder("/out");
  vi.mocked(tauri.batch.export).mockClear();

  vi.mocked(tauri.library.getItemsByIds).mockRejectedValue(new Error("db busy"));
  await useBatchStore.getState().exportBatch();
  expect(useBatchStore.getState().error).toMatch(/Could not load/);

  vi.mocked(tauri.library.getItemsByIds).mockResolvedValue([
    { id: "1", path: "/photos/a.jpg" },
  ] as never);
  await useBatchStore.getState().exportBatch();
  expect(useBatchStore.getState().error).toMatch(/Only 1 of 3/);
  expect(tauri.batch.export).not.toHaveBeenCalled();
});
