// @vitest-environment jsdom
import { cleanup, fireEvent, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { tauri } from "../../engine/commands/tauri";
import { useViewerStore } from "../../engine/stores";
import type { MediaItem } from "../../engine/types/media";
import { type AppShortcutContext, useAppShortcuts } from "./useAppShortcuts";

const photo = { id: "a", path: "/tmp/a.jpg", kind: "photo" } as MediaItem;

function setup(overrides: Partial<AppShortcutContext> = {}) {
  const context = {
    screen: "Viewer",
    modalOpen: false,
    requestLooseDelete: vi.fn(),
    folderViewer: vi.fn(),
    showErrorNotice: vi.fn(),
    ...overrides,
  } as unknown as AppShortcutContext;
  renderHook(() => useAppShortcuts(context));
  return context;
}

describe("open item shortcuts", () => {
  const copyImage = vi.spyOn(tauri.items, "copyImage").mockResolvedValue(undefined);
  const writeText = vi.fn().mockResolvedValue(undefined);
  Object.defineProperty(navigator, "clipboard", { value: { writeText } });

  afterEach(() => {
    vi.clearAllMocks();
    useViewerStore.setState({ loose: [], looseIndex: 0 });
  });

  it("copies the photo, its path, and asks before trashing", () => {
    useViewerStore.setState({ loose: [photo], looseIndex: 0 });
    const context = setup();
    fireEvent.keyDown(window, { key: "c", code: "KeyC", metaKey: true });
    fireEvent.keyDown(window, { key: "ç", code: "KeyC", metaKey: true, altKey: true });
    fireEvent.keyDown(window, { key: "Backspace", metaKey: true });
    expect(copyImage).toHaveBeenCalledExactlyOnceWith(photo.path);
    expect(writeText).toHaveBeenCalledExactlyOnceWith(photo.path);
    expect(context.requestLooseDelete).toHaveBeenCalledExactlyOnceWith(photo);
  });

  it("leaves the inspector's tag field on Escape before closing the photo", () => {
    const close = vi.spyOn(useViewerStore.getState(), "close");
    setup({ screen: "Viewer" });
    const field = document.body.appendChild(document.createElement("input"));
    field.focus();
    fireEvent.keyDown(field, { key: "Escape" });
    expect(document.activeElement).not.toBe(field);
    expect(close).not.toHaveBeenCalled();
    field.remove();
  });

  it("never trashes a library item or copies a video as an image", () => {
    const context = setup({ screen: "Video", playbackItem: { ...photo, kind: "video" } });
    fireEvent.keyDown(window, { key: "c", code: "KeyC", metaKey: true });
    fireEvent.keyDown(window, { key: "Backspace", metaKey: true });
    expect(copyImage).not.toHaveBeenCalled();
    expect(context.requestLooseDelete).not.toHaveBeenCalled();
  });

  it("does nothing behind a dialog or outside the viewer", () => {
    useViewerStore.setState({ loose: [photo], looseIndex: 0 });
    const behind = setup({ modalOpen: true });
    const elsewhere = setup({ screen: "Library" });
    fireEvent.keyDown(window, { key: "Backspace", metaKey: true });
    expect(behind.requestLooseDelete).not.toHaveBeenCalled();
    expect(elsewhere.requestLooseDelete).not.toHaveBeenCalled();
  });

  it("views the folder on ⇧⌘O, and never opens the import picker instead", () => {
    useViewerStore.setState({ loose: [photo], looseIndex: 0 });
    const view = vi.fn();
    const chord = { key: "O", code: "KeyO", metaKey: true, shiftKey: true };
    const offered = setup({ folderViewer: () => view, importFolder: vi.fn() });
    fireEvent.keyDown(window, chord);
    expect(view).toHaveBeenCalledOnce();
    expect(offered.importFolder).not.toHaveBeenCalled();
    cleanup();

    const refused = setup({ folderViewer: () => undefined, importFolder: vi.fn() });
    fireEvent.keyDown(window, chord);
    expect(view).toHaveBeenCalledOnce();
    expect(refused.importFolder).not.toHaveBeenCalled();
  });
});
