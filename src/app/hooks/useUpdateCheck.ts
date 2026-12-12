import { useCallback, useEffect, useState } from "react";
import { tauri } from "../../engine/commands/tauri";
import { useSettingsStore } from "../../engine/stores";
import type { ErrorCode, UpdateCheckResult } from "../../engine/types/commands";
import { shouldCheckForUpdatesOnLaunch } from "../startup";

const isSkipped = (version: string) => localStorage.getItem(`update:skip:${version}`) === "1";

interface UseUpdateCheckOptions {
  settingsHydrated: boolean;
  showNotice: (text: string, code?: ErrorCode) => void;
  showErrorNotice: (error: unknown, prefix?: string) => void;
  /** Close the About dialog when an update prompt replaces it. */
  setAboutOpen: (open: boolean) => void;
}

/**
 * App version, the update notice and dialog state, and the update check itself —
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

  const checkForUpdates = useCallback(
    async (manual = false) => {
      if (manual) setUpdateChecking(true);
      try {
        const result = await tauri.app.checkUpdates(manual);
        if (!manual) {
          // The automatic check only lights the badge, and never empties it: the
          // dialog may be open on a skipped version from a menu check.
          if (result.available && !isSkipped(result.latestVersion)) setUpdateInfo(result);
          return;
        }
        if (!result.available) {
          showNotice(`You're up to date on v${result.currentVersion}.`);
          return;
        }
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

  // "Skip this version" closes the dialog, so the badge is cleared here.
  const setDialogOpen = (open: boolean) => {
    setUpdateDialogOpen(open);
    if (!open && updateInfo && isSkipped(updateInfo.latestVersion)) setUpdateInfo(null);
  };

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
    setUpdateDialogOpen: setDialogOpen,
    updateChecking,
    checkForUpdates,
  };
}
