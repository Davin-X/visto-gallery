// @vitest-environment jsdom
import { fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { events, tauri } from "../engine/commands/tauri";
import { useLibraryStore } from "../engine/stores/useLibraryStore";
import type { MediaItem } from "../engine/types/media";
import MapScreen from "./MapScreen";

vi.mock("./map/atlas", () => ({ drawAtlas: () => {} }));
vi.mock("../design/components/CachedThumbnail", () => ({ CachedThumbnail: () => null }));

describe("MapScreen", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it("badges a geotagged video and opens it with the player's queue", async () => {
    vi.stubGlobal(
      "ResizeObserver",
      class {
        constructor(private report: (entries: unknown[]) => void) {}
        observe() {
          this.report([{ contentRect: { width: 760, height: 400 } }]);
        }
        disconnect() {}
      },
    );
    vi.spyOn(events, "onLibraryChanged").mockResolvedValue(() => {});
    vi.spyOn(events, "onLibraryCountsChanged").mockResolvedValue(() => {});
    vi.spyOn(tauri.library, "getPhotoLocations").mockResolvedValue([
      {
        id: "v1",
        name: "clip.mov",
        kind: "video",
        latitude: 10,
        longitude: 20,
        capturedAt: null,
        modifiedAt: 0,
      },
    ]);
    const video = { id: "v1", kind: "video", hidden: false } as MediaItem;
    vi.spyOn(tauri.library, "getItemsByIds").mockResolvedValue([video]);
    const onOpenViewer = vi.fn();
    render(<MapScreen showErrorNotice={vi.fn()} onOpenViewer={onOpenViewer} />);

    expect(await screen.findByText("1 geotagged item")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "clip.mov, video" }));
    expect(screen.getAllByTitle("Video").length).toBeGreaterThan(0);
    fireEvent.click(screen.getByRole("button", { name: "Open" }));

    await vi.waitFor(() => expect(onOpenViewer).toHaveBeenCalledWith("v1"));
    expect(useLibraryStore.getState().mapItems).toEqual([video]);
  });
});
