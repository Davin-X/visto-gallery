import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { tauri } from "../../engine/commands/tauri";
import { useBatchStore } from "../../engine/stores/useBatchStore";
import { makeMediaItem } from "../../test/fixtures";
import { BatchOutputPreview } from "./BatchOutputPreview";

describe("BatchOutputPreview", () => {
  it("shows size, metadata changes and failures per file", async () => {
    vi.spyOn(tauri.batch, "preview").mockResolvedValue([
      { id: "a", outputSize: 500, changes: ["Location removed"], error: null },
      { id: "b", outputSize: null, changes: [], error: "Cannot be read." },
    ]);
    const items = ["a", "b"].map((id) => makeMediaItem({ id, name: `${id}.jpg` }));
    render(
      <BatchOutputPreview
        items={items}
        config={useBatchStore.getState()}
        nameOf={(item) => `out-${item.name}`}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: /preview sizes/i }));

    expect(await screen.findByText(/Location removed/)).toBeTruthy();
    expect(screen.getByText("Cannot be read.")).toBeTruthy();
  });
});
