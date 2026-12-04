// @vitest-environment jsdom
import { fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { tauri } from "../../engine/commands/tauri";
import type { EditValues } from "../../engine/types/media";
import { EditPresets } from "./EditPresets";

const values: EditValues = {
  exposure: 10,
  contrast: 0,
  warmth: 0,
  shadows: 0,
  highlights: 0,
  saturation: 0,
  rotation: 90,
  flip: true,
};

const preset = {
  id: "p1",
  name: "Warm",
  edits: { ...values, exposure: 0, warmth: 20, rotation: 0, flip: false },
  createdAt: 0,
  updatedAt: 0,
};

describe("EditPresets", () => {
  afterEach(() => vi.restoreAllMocks());

  it("applies a look without touching rotation or flip", async () => {
    vi.spyOn(tauri.edit, "listPresets").mockResolvedValue([preset]);
    const onApply = vi.fn();
    render(<EditPresets values={values} onApply={onApply} onNotice={vi.fn()} />);

    fireEvent.click(await screen.findByRole("button", { name: "Warm" }));

    expect(onApply).toHaveBeenCalledWith({ ...values, exposure: 0, warmth: 20 });
  });

  it("updates the preset of the same name, and deletes only after a second click", async () => {
    vi.spyOn(tauri.edit, "listPresets").mockResolvedValue([preset]);
    const save = vi.spyOn(tauri.edit, "savePreset").mockResolvedValue(preset);
    const remove = vi.spyOn(tauri.edit, "deletePreset").mockResolvedValue(true);
    const onNotice = vi.fn();
    render(<EditPresets values={values} onApply={vi.fn()} onNotice={onNotice} />);
    await screen.findByRole("button", { name: "Warm" });

    fireEvent.change(screen.getByRole("textbox", { name: "Preset name" }), {
      target: { value: " Warm " },
    });
    fireEvent.click(screen.getByRole("button", { name: "Save preset" }));
    await vi.waitFor(() => expect(onNotice).toHaveBeenCalledWith("Updated preset “Warm”"));
    expect(save).toHaveBeenCalledWith({
      id: "p1",
      name: "Warm",
      edits: { ...values, rotation: 0, flip: false },
    });

    fireEvent.click(screen.getByRole("button", { name: "Delete preset Warm" }));
    expect(remove).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Confirm delete preset Warm" }));
    expect(remove).toHaveBeenCalledWith("p1");
  });
});
