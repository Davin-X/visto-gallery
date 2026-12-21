import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { tauri } from "../../../engine/commands/tauri";
import { ContentSearch } from "./ContentSearch";

afterEach(cleanup);

test("turning it on opts in and starts indexing", async () => {
  let enabled = false;
  vi.spyOn(tauri.searchIndex, "status").mockImplementation(async () => ({
    supported: true,
    enabled,
    running: false,
    indexed: 0,
    total: 3,
    failed: 0,
  }));
  const setEnabled = vi.spyOn(tauri.searchIndex, "setEnabled").mockImplementation(async (on) => {
    enabled = on;
  });
  const build = vi.spyOn(tauri.searchIndex, "build").mockResolvedValue();
  render(<ContentSearch />);

  fireEvent.click(await screen.findByRole("checkbox", { name: "Search what is in photos" }));

  await waitFor(() => expect(build).toHaveBeenCalled());
  expect(setEnabled).toHaveBeenCalledWith(true);
  expect(screen.getByRole("status").textContent).toContain("0 of 3 photos indexed");
});

test("does not start indexing when opting in fails", async () => {
  vi.spyOn(tauri.searchIndex, "status").mockResolvedValue({
    supported: true,
    enabled: false,
    running: false,
    indexed: 0,
    total: 3,
    failed: 0,
  });
  vi.spyOn(tauri.searchIndex, "setEnabled").mockRejectedValue(new Error("boom"));
  const build = vi.spyOn(tauri.searchIndex, "build").mockResolvedValue();
  render(<ContentSearch />);

  fireEvent.click(await screen.findByRole("checkbox", { name: "Search what is in photos" }));

  expect((await screen.findByRole("alert")).textContent).toContain("boom");
  expect(build).not.toHaveBeenCalled();
});

test("starts indexing when a previous run finishes stopping during opt-in", async () => {
  let enabled = false;
  let running = true;
  vi.spyOn(tauri.searchIndex, "status").mockImplementation(async () => ({
    supported: true,
    enabled,
    running,
    indexed: 0,
    total: 3,
    failed: 0,
  }));
  vi.spyOn(tauri.searchIndex, "setEnabled").mockImplementation(async (on) => {
    enabled = on;
    running = false;
  });
  const build = vi.spyOn(tauri.searchIndex, "build").mockResolvedValue();
  render(<ContentSearch />);

  fireEvent.click(await screen.findByRole("checkbox", { name: "Search what is in photos" }));

  await waitFor(() => expect(build).toHaveBeenCalledTimes(1));
});
