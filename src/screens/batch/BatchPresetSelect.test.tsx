// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { tauri } from "../../engine/commands/tauri";
import { BatchPresetSelect } from "./BatchPresetSelect";

const preset = {
  id: "p1",
  name: "Warm",
  edits: {
    exposure: 0,
    contrast: 0,
    warmth: 20,
    shadows: 0,
    highlights: 0,
    saturation: 0,
    rotation: 0,
    flip: false,
  },
  createdAt: 0,
  updatedAt: 0,
};

describe("BatchPresetSelect", () => {
  afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
  });

  it("picks a saved preset", async () => {
    vi.spyOn(tauri.edit, "listPresets").mockResolvedValue([preset]);
    const onChange = vi.fn();
    render(<BatchPresetSelect preset={null} onChange={onChange} />);
    await screen.findByRole("option", { name: "Warm" });

    fireEvent.change(screen.getByRole("combobox", { name: "Edit preset" }), {
      target: { value: "p1" },
    });

    expect(onChange).toHaveBeenCalledWith(preset);
  });

  it("drops a selection that has since been deleted", async () => {
    vi.spyOn(tauri.edit, "listPresets").mockResolvedValue([]);
    const onChange = vi.fn();
    render(<BatchPresetSelect preset={preset} onChange={onChange} />);

    await vi.waitFor(() => expect(onChange).toHaveBeenCalledWith(null));
  });
});
