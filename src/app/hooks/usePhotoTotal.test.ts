import { renderHook, waitFor } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { tauri } from "../../engine/commands/tauri";
import { useLibraryStore } from "../../engine/stores/useLibraryStore";
import { usePhotoTotal } from "./usePhotoTotal";

it("counts every photo in the view, leaving out its videos", async () => {
  const getItems = vi
    .spyOn(tauri.library, "getItems")
    .mockResolvedValue({ items: [], hasMore: true, totalCount: 120 });
  useLibraryStore.setState({ filter: "All", query: "beach", totalCount: 500 });

  const { result } = renderHook(() => usePhotoTotal(true));
  expect(result.current).toBeUndefined();
  await waitFor(() => expect(result.current).toBe(380));
  expect(getItems).toHaveBeenCalledWith(
    expect.objectContaining({ kind: "video", query: "beach", limit: 1 }),
  );
});

it("uses the view's own count when the filter already leaves videos out", () => {
  const getItems = vi.spyOn(tauri.library, "getItems").mockClear();
  useLibraryStore.setState({ filter: "RAW", query: "", totalCount: 42 });

  const { result } = renderHook(() => usePhotoTotal(true));
  expect(result.current).toBe(42);
  expect(getItems).not.toHaveBeenCalled();
});
