/// <reference types="vitest/globals" />
import { vi } from "vitest";
import { renderHook, waitFor } from "@testing-library/react";

vi.mock("../engine/commands/tauri", () => ({
  tauri: { library: { getItemsByIds: vi.fn() } },
}));

import { tauri } from "../engine/commands/tauri";
import { useItemsByIds } from "./useItemsByIds";
import type { MediaItem } from "../engine/types/media";

const item = (id: string) => ({ id }) as MediaItem;

test("uses loaded items when they cover the selection, and fetches when they do not", async () => {
  const loaded = [item("1"), item("2")];
  const all = ["1", "2"];
  const { result, rerender } = renderHook(({ ids }) => useItemsByIds(ids, loaded), {
    initialProps: { ids: all },
  });
  expect(result.current.map((i) => i.id)).toEqual(["1", "2"]);
  expect(tauri.library.getItemsByIds).not.toHaveBeenCalled();

  vi.mocked(tauri.library.getItemsByIds).mockResolvedValue([item("1"), item("2"), item("3")]);
  const spanning = ["1", "2", "3"];
  rerender({ ids: spanning });
  await waitFor(() => expect(result.current).toHaveLength(3));
  expect(tauri.library.getItemsByIds).toHaveBeenCalledWith(spanning);
});
