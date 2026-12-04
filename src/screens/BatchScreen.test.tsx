// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { ComponentProps } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { tauri } from "../engine/commands/tauri";
import BatchScreen from "./BatchScreen";

const item = (id: string, extension: string, kind = "photo") => ({
  id,
  name: `${id}.${extension}`,
  path: `/photos/${id}.${extension}`,
  extension,
  kind,
  size: 1,
});

function show(format: string, preset: { id: string; name: string } | null) {
  vi.spyOn(tauri.edit, "listPresets").mockResolvedValue([]);
  const onSetSelection = vi.fn();
  const items = [item("a", "jpg"), item("b", "HEIC"), item("c", "tiff"), item("d", "mp4", "video")];
  const props = {
    items,
    selectedIds: items.map((i) => i.id),
    state: { pattern: "{name}", format, quality: 90, outputFolder: "/out", preset },
    assetUrl: (path: string) => path,
    onSetSelection,
    onSetPreset: vi.fn(),
  } as unknown as ComponentProps<typeof BatchScreen>;
  render(<BatchScreen {...props} />);
  return onSetSelection;
}

describe("BatchScreen unsupported files", () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  const warm = { id: "p1", name: "Warm" };

  it("counts photos that Keep source cannot rewrite", () => {
    const onSetSelection = show("source", warm);
    fireEvent.click(screen.getByRole("button", { name: "Remove 3 unsupported" }));
    expect(onSetSelection).toHaveBeenCalledWith(["a"]);
  });

  it("keeps those photos when converting", () => {
    const onSetSelection = show("jpeg", warm);
    fireEvent.click(screen.getByRole("button", { name: "Remove 1 unsupported" }));
    expect(onSetSelection).toHaveBeenCalledWith(["a", "b", "c"]);
  });

  it("warns about nothing when files are only copied", () => {
    show("source", null);
    expect(screen.queryByRole("button", { name: /unsupported/ })).toBeNull();
  });
});
