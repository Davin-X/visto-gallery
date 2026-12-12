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
const found = { available: true, latestVersion: "2.0.0" };
const noop = () => {};

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

test("automatic checks light the badge without opening the dialog", async () => {
  checkUpdates.mockResolvedValue(found);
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
  expect(result.current.updateInfo?.latestVersion).toBe("2.0.0");
  expect(result.current.updateDialogOpen).toBe(false);

  localStorage.setItem("update:skip:2.0.0", "1"); // what "Skip this version" does
  act(() => result.current.setUpdateDialogOpen(false));
  expect(result.current.updateInfo).toBeNull();
  await wait(HOUR);
  expect(checkUpdates).toHaveBeenCalledTimes(2);
  expect(result.current.updateInfo).toBeNull();

  await act(() => result.current.checkForUpdates(true));
  expect(result.current.updateDialogOpen).toBe(true);

  // The next tick must not empty the dialog that is open on a skipped version.
  await wait(HOUR);
  expect(result.current.updateInfo?.latestVersion).toBe("2.0.0");
});
