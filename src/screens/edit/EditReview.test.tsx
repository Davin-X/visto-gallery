// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { tauri } from "../../engine/commands/tauri";
import { makeMediaItem } from "../../test/fixtures";
import { EditReview } from "./EditReview";
import { cssFilter } from "./editedStyle";

const values = {
  exposure: 10,
  contrast: 0,
  warmth: 0,
  shadows: 0,
  highlights: 0,
  saturation: 0,
  rotation: 0,
  flip: false,
};
const crop = { enabled: false, x: 0, y: 0, width: 1, height: 1, aspectRatio: "free" as const };

function show() {
  const onSetValues = vi.fn();
  render(
    <EditReview
      item={makeMediaItem({ id: "a" })}
      assetUrl={(path) => path}
      values={values}
      crop={crop}
      onSetValues={onSetValues}
      onSetCrop={vi.fn()}
    />,
  );
  return onSetValues;
}

describe("EditReview", () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it("restores a saved version", async () => {
    vi.spyOn(tauri.edit, "listVersions").mockResolvedValue([
      { id: 1, edits: { ...values, exposure: 5 }, crop: null, createdAt: 0, stale: false },
    ]);
    const onSetValues = show();

    fireEvent.click(screen.getByRole("button", { name: "Versions" }));
    fireEvent.click(await screen.findByRole("button", { name: "Restore" }));

    await waitFor(() => expect(onSetValues).toHaveBeenCalledWith({ ...values, exposure: 5 }));
  });

  it("records the current look as a version", async () => {
    vi.spyOn(tauri.edit, "listVersions").mockResolvedValue([]);
    const save = vi.spyOn(tauri.edit, "saveVersion").mockResolvedValue();
    show();

    fireEvent.click(screen.getByRole("button", { name: "Versions" }));
    fireEvent.click(await screen.findByRole("button", { name: "Save current as a version" }));

    await waitFor(() => expect(save).toHaveBeenCalledWith({ mediaId: "a", edits: values, crop }));
  });

  it("zooms before and after together", () => {
    show();
    fireEvent.click(screen.getByRole("button", { name: "Side by side" }));
    fireEvent.click(screen.getByRole("button", { name: "Zoom in" }));

    const zoomed = screen.getAllByRole("img").map((img) => img.parentElement!.style.transform);
    expect(zoomed).toHaveLength(2);
    expect(zoomed[0]).toContain("scale(1.5)");
    expect(zoomed[1]).toBe(zoomed[0]);
  });

  it("cools negative warmth smoothly without a 180deg hue flip", () => {
    expect(cssFilter({ warmth: -1 })).toContain("hue-rotate(-0.2deg)");
    expect(cssFilter({ warmth: -1 })).not.toContain("180deg");
    expect(cssFilter({ warmth: 25 })).toContain("hue-rotate(0deg)");
  });
});
