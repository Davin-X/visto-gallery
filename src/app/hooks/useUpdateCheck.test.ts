import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { useUpdateCheck } from "./useUpdateCheck";

const checkUpdates = vi.hoisted(() => vi.fn());
vi.mock("../../engine/stores", () => ({
  useSettingsStore: (selector: (state: { checkForUpdatesOnLaunch: boolean }) => unknown) =>
    selector({ checkForUpdatesOnLaunch: true }),
}));
vi.mock("../../engine/commands/tauri", () => ({
  tauri: { app: { checkUpdates, getVersion: () => Promise.resolve("1.0.0") } },
}));

const HOUR = 60 * 60 * 1000;
const found = (checkedAt: number) => ({ available: true, latestVersion: "2.0.0", checkedAt });
const noop = () => {};

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

test("rechecks hourly but prompts once per fetched answer", async () => {
  checkUpdates.mockResolvedValue(found(1));
  const { result } = renderHook(() =>
    useUpdateCheck({
      settingsHydrated: true,
      showNotice: noop,
      showErrorNotice: noop,
      setAboutOpen: noop,
    }),
  );
  const wait = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));

  await wait(4000);
  expect(result.current.updateDialogOpen).toBe(true);

  act(() => result.current.setUpdateDialogOpen(false));
  await wait(HOUR);
  expect(checkUpdates).toHaveBeenCalledTimes(2);
  expect(result.current.updateDialogOpen).toBe(false);

  checkUpdates.mockResolvedValue(found(2));
  await wait(HOUR);
  expect(result.current.updateDialogOpen).toBe(true);
});
