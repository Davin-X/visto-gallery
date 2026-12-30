import { ChevronDownIcon, LockIcon, ShieldIcon } from "../icons";
import { useHiddenLockStore } from "../../../engine/stores/useHiddenLockStore";
import { ContentSearch } from "./ContentSearch";
import { tauri } from "../../../engine/commands/tauri";
import { isWindowsPlatform } from "../../../engine/utils/shortcut";

export function PrivacyPanel(props: {
  checkForUpdatesOnLaunch: boolean;
  requireHiddenUnlock: boolean;
  hiddenAutoLockMinutes: number;
  lockHiddenInBackground: boolean;
  onChange: (
    key: "checkForUpdatesOnLaunch" | "requireHiddenUnlock" | "lockHiddenInBackground",
    value: boolean,
  ) => void;
  onChangeAutoLock: (minutes: number) => void;
}) {
  const delay = props.hiddenAutoLockMinutes;
  const lockSummary =
    delay < 0
      ? "Leaving Hidden keeps it unlocked."
      : delay === 0
        ? "It also locks as soon as you leave Hidden."
        : `It also locks ${delay} minute${delay === 1 ? "" : "s"} after you leave Hidden.`;
  const windows = isWindowsPlatform();
  const unlockName = windows ? "Windows Hello" : "Touch ID or password";
  // Windows does not tell the app about screen locks yet.
  const lockEvents = windows ? "the window closes" : "the screen locks or the window closes";
  const unlocking = useHiddenLockStore((s) => s.unlocking);
  // Turning the lock off is itself protected: otherwise anyone at the Mac
  // could switch it off and open Hidden.
  const setRequireUnlock = async (value: boolean) => {
    if (!value && !(await useHiddenLockStore.getState().unlock())) return;
    props.onChange("requireHiddenUnlock", value);
    // Save at once rather than after the settings debounce: the backend reads
    // this on every Hidden request, and the lock state shown must match it.
    try {
      await tauri.settings.save({ requireHiddenUnlock: value });
    } finally {
      await useHiddenLockStore.getState().refresh();
    }
  };
  return (
    <section className="settings-section privacy-section">
      <h2 className="settings-section-title">
        <ShieldIcon size={14} /> Privacy
      </h2>
      <div className="privacy-overview">
        <span className="privacy-overview-icon" aria-hidden="true">
          <LockIcon size={17} />
        </span>
        <div>
          <b>Your library stays on this {windows ? "PC" : "Mac"}</b>
          <p>
            VistoGallery scans and processes media locally. There is no analytics, crash reporting,
            or media upload.
          </p>
        </div>
      </div>

      <ContentSearch />

      <div className="settings-row">
        <div className="settings-row-label">
          <b>Check for updates automatically</b>
          <span className="settings-row-desc">
            On by default. Once a day (hourly retries if a check fails) VistoGallery asks GitHub for
            the latest release and shows an Update badge in the sidebar. GitHub sees your IP address
            and app version; no library data is sent. Nothing downloads or installs by itself.
          </span>
        </div>
        <div className="settings-row-control">
          <label className="toggle-switch">
            <input
              type="checkbox"
              aria-label="Check for updates automatically"
              checked={props.checkForUpdatesOnLaunch}
              onChange={(e) => props.onChange("checkForUpdatesOnLaunch", e.target.checked)}
            />
            <span className="toggle-track" />
          </label>
        </div>
      </div>

      <div className="settings-row">
        <div className="settings-row-label">
          <b>Require {unlockName} for Hidden</b>
          <span className="settings-row-desc">
            Hidden asks for {windows ? "Windows Hello" : "Touch ID or your Mac password"} before it
            shows anything, and its count is not shown while locked. It locks again when{" "}
            {lockEvents}. {lockSummary}
          </span>
          <span className="settings-callout">
            Hidden is not encryption: hidden files stay readable in their folders.
          </span>
        </div>
        <div className="settings-row-control">
          <label className="toggle-switch">
            <input
              type="checkbox"
              aria-label={`Require ${unlockName} for Hidden`}
              checked={props.requireHiddenUnlock}
              disabled={unlocking}
              onChange={(e) => void setRequireUnlock(e.target.checked)}
            />
            <span className="toggle-track" />
          </label>
        </div>
      </div>

      {props.requireHiddenUnlock && (
        <>
          <div className="settings-row">
            <div className="settings-row-label">
              <b>Lock Hidden again</b>
              <span className="settings-row-desc">
                After you leave Hidden. It always locks when {lockEvents}, and View → Lock Hidden
                {windows ? "" : " (⌃⌘L)"} locks it at any time.
              </span>
            </div>
            <div className="settings-row-control">
              <span className="settings-select-wrap">
                <select
                  className="settings-select"
                  aria-label="Lock Hidden again"
                  value={props.hiddenAutoLockMinutes}
                  onChange={(e) => props.onChangeAutoLock(Number(e.target.value))}
                >
                  <option value={0}>As soon as I leave it</option>
                  <option value={1}>After 1 minute</option>
                  <option value={5}>After 5 minutes</option>
                  <option value={15}>After 15 minutes</option>
                  <option value={-1}>Only when the screen locks</option>
                </select>
                <ChevronDownIcon size={16} className="settings-select-chevron" />
              </span>
            </div>
          </div>
          <div className="settings-row">
            <div className="settings-row-label">
              <b>Lock when VistoGallery is in the background</b>
              <span className="settings-row-desc">
                Locks Hidden whenever you switch to another app, for screen sharing or stepping
                away.
              </span>
            </div>
            <div className="settings-row-control">
              <label className="toggle-switch">
                <input
                  type="checkbox"
                  aria-label="Lock Hidden when VistoGallery is in the background"
                  checked={props.lockHiddenInBackground}
                  onChange={(e) => props.onChange("lockHiddenInBackground", e.target.checked)}
                />
                <span className="toggle-track" />
              </label>
            </div>
          </div>
        </>
      )}

      <div className="privacy-facts" aria-label="How VistoGallery handles your data">
        <div>
          <span>Library</span>
          <b>Local database</b>
          <small>Library details and preferences are stored on this device.</small>
        </div>
        <div>
          <span>Exports</span>
          <b>Re-encoded locally</b>
          <small>
            Edited copies keep the source's embedded metadata (camera details, GPS). Batch export is
            stripped by default.
          </small>
        </div>
        <div>
          <span>Network</span>
          <b>Release checks only</b>
          <small>
            The only network request is a GitHub release check, which you can turn off. It never
            includes your photos, paths, or library contents.
          </small>
        </div>
      </div>
    </section>
  );
}
