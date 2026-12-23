/// <reference types="vitest/globals" />
import { renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";

const native = vi.hoisted(() => {
  const listeners: Array<() => void> = [];
  const listen = async (callback: () => void) => {
    listeners.push(callback);
    return () => {};
  };
  const work = { position: { x: 0, y: 0 }, size: { width: 1366, height: 728 } };
  return {
    listeners,
    monitor: { ...work, workArea: work, scaleFactor: 1 },
    win: {
      outerPosition: vi.fn(),
      outerSize: vi.fn(),
      innerSize: vi.fn(),
      isFullscreen: vi.fn(async () => false),
      isMaximized: vi.fn(async () => false),
      isMinimized: vi.fn(async () => false),
      setSize: vi.fn(async () => {}),
      setPosition: vi.fn(async () => {}),
      center: vi.fn(async () => {}),
      onMoved: listen,
      onResized: listen,
    },
  };
});

vi.mock("@tauri-apps/api/window", () => {
  class Size {
    constructor(
      public width: number,
      public height: number,
    ) {}
  }
  class PhysicalPosition {
    constructor(
      public x: number,
      public y: number,
    ) {}
  }
  return {
    currentMonitor: async () => native.monitor,
    primaryMonitor: async () => native.monitor,
    getCurrentWindow: () => native.win,
    LogicalSize: Size,
    PhysicalSize: Size,
    PhysicalPosition,
  };
});

import { readStoredWindowFrame, useWindowState, WINDOW_FRAME_KEY } from "./useWindowState";

const { win } = native;

function place(x: number, y: number, inner: [number, number], outer: [number, number]) {
  win.outerPosition.mockResolvedValue({ x, y });
  win.innerSize.mockResolvedValue({ width: inner[0], height: inner[1] });
  win.outerSize.mockResolvedValue({ width: outer[0], height: outer[1] });
}

async function windowChanged() {
  native.listeners.forEach((listener) => listener());
  await vi.advanceTimersByTimeAsync(500);
}

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  native.listeners.length = 0;
  localStorage.clear();
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("useWindowState on Windows", () => {
  beforeEach(() => vi.stubGlobal("navigator", { platform: "Win32" }));

  test("leaves the window alone when it is maximized and restored", async () => {
    renderHook(() => useWindowState({ settingsHydrated: true }));

    place(-8, -8, [1366, 705], [1382, 744]);
    win.isMaximized.mockResolvedValue(true);
    await windowChanged();
    expect(readStoredWindowFrame()).toBeNull();

    place(40, 20, [1280, 880], [1296, 919]);
    win.isMaximized.mockResolvedValue(false);
    await windowChanged();

    expect(win.setPosition).not.toHaveBeenCalled();
    expect(win.center).not.toHaveBeenCalled();
  });

  test("saves the inner size, so restoring it does not grow the window", async () => {
    place(40, 20, [1000, 680], [1016, 719]);
    renderHook(() => useWindowState({ settingsHydrated: true }));
    await windowChanged();
    expect(readStoredWindowFrame()).toEqual({ x: 40, y: 20, width: 1000, height: 680 });

    renderHook(() => useWindowState({ settingsHydrated: true, restoreFrame: true }));
    await vi.advanceTimersByTimeAsync(0);
    expect(win.setSize).toHaveBeenLastCalledWith({ width: 1000, height: 680 });
  });

  test("leaves room for the title bar when shrinking an oversized frame", async () => {
    localStorage.setItem(
      WINDOW_FRAME_KEY,
      JSON.stringify({ x: 288, y: -118, width: 1920, height: 1319 }),
    );
    place(0, 0, [1280, 689], [1296, 728]);
    renderHook(() => useWindowState({ settingsHydrated: true, restoreFrame: true }));
    await vi.advanceTimersByTimeAsync(0);

    expect(win.setSize).toHaveBeenCalledWith({ width: 1350, height: 689 });
    expect(win.setPosition).toHaveBeenCalledWith({ x: 0, y: 0 });
  });
});

test("macOS still pulls a system-filled window on screen and saves it", async () => {
  vi.stubGlobal("navigator", { platform: "MacIntel" });
  place(0, 30, [1366, 728], [1366, 728]);
  win.isMaximized.mockResolvedValue(true);
  renderHook(() => useWindowState({ settingsHydrated: true }));
  await windowChanged();

  expect(win.setPosition).toHaveBeenCalledWith({ x: 0, y: 0 });
  expect(readStoredWindowFrame()).toEqual({ x: 0, y: 30, width: 1366, height: 728 });
});
