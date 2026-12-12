import { useCallback, useEffect, useRef, useState } from "react";
import { tauri } from "../../engine/commands/tauri";
import { useSettingsStore } from "../../engine/stores";
import type { ErrorCode, UpdateCheckResult } from "../../engine/types/commands";
import { shouldCheckForUpdatesOnLaunch } from "../startup";

interface UseUpdateCheckOptions {
  settingsHydrated: boolean;
  showNotice: (text: string, code?: ErrorCode) => void;
  showErrorNotice: (error: unknown, prefix?: string) => void;
  /** Close the About dialog when an update prompt replaces it. */
  setAboutOpen: (open: boolean) => void;
}

/**
 * App version, the update prompt's state, and the update check itself —
 * both the explicit menu check and the check on launch.
 */
export function useUpdateCheck({
  settingsHydrated,
  showNotice,
  showErrorNotice,
  setAboutOpen,
}: UseUpdateCheckOptions) {
  const [appVersion, setAppVersion] = useState("");
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckResult | null>(null);
  const [updateDialogOpen, setUpdateDialogOpen] = useState(false);
  const [updateChecking, setUpdateChecking] = useState(false);
  useEffect(() => {
    let cancelled = false;
    tauri.app
      .getVersion()
      .then((v) => {
        if (!cancelled) setAppVersion(v);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, []);

  // When the answer last prompted for was fetched: the hourly tick reads the
  // same cached answer all day, and "Later" must not reopen it every hour.
  const promptedAt = useRef<number | null>(null);

  const checkForUpdates = useCallback(
    async (manual = false) => {
      if (manual) setUpdateChecking(true);
      try {
        const result = await tauri.app.checkUpdates(manual);
        if (!result.available) {
          if (manual) {
            showNotice(`You're up to date on v${result.currentVersion}.`);
          }
          return;
        }
        // Skipping a version silences the launch prompt only; an explicit
        // menu check should always surface it again.
        const skipped = localStorage.getItem(`update:skip:${result.latestVersion}`);
        if (!manual && (skipped === "1" || promptedAt.current === result.checkedAt)) return;
        promptedAt.current = result.checkedAt;
        setUpdateInfo(result);
        setAboutOpen(false);
        setUpdateDialogOpen(true);
      } catch (error) {
        if (manual) {
          showErrorNotice(error, "Could not check for updates");
        }
      } finally {
        if (manual) setUpdateChecking(false);
      }
    },
    [showErrorNotice, showNotice, setAboutOpen],
  );

  // Launch checks are on by default. The explicit menu action bypasses this
  // gate and always works.
  const checkForUpdatesOnLaunch = useSettingsStore((s) => s.checkForUpdatesOnLaunch);
  useEffect(() => {
    if (!settingsHydrated) return;
    if (!shouldCheckForUpdatesOnLaunch({ checkForUpdatesOnLaunch })) return;
    // Hourly, because a sleeping Mac pauses timers; the backend's 24-hour
    // cache keeps the GitHub request to once a day.
    const check = () => void checkForUpdates(false);
    const launch = window.setTimeout(check, 4000);
    const recheck = window.setInterval(check, 60 * 60 * 1000);
    return () => {
      window.clearTimeout(launch);
      window.clearInterval(recheck);
    };
  }, [settingsHydrated, checkForUpdatesOnLaunch, checkForUpdates]);

  return {
    appVersion,
    updateInfo,
    updateDialogOpen,
    setUpdateDialogOpen,
    updateChecking,
    checkForUpdates,
  };
}
