/**
 * Native menu event names emitted by `src-tauri/src/lib.rs`.
 *
 * Keeping the dispatch table in one small module means the File > Export…
 * menu item and the in-app keyboard shortcut can be verified to call the same
 * action without mounting the whole application.
 */
export type NativeMenuEvent =
  | "menu-open-folder"
  | "menu-import-files"
  | "menu-export"
  | "menu-toggle-sidebar"
  | "menu-toggle-inspector"
  | "menu-lock-hidden"
  | "menu-zoom-in"
  | "menu-zoom-out"
  | "menu-go-back"
  | "menu-go-forward"
  | "menu-photo"
  | "menu-about"
  | "menu-check-updates"
  | "menu-settings"
  | "menu-shortcuts";

export interface NativeMenuHandlers {
  importFolder: () => void;
  importFiles: () => void;
  exportToBatch: () => void;
  toggleSidebar: () => void;
  toggleInspector: () => void;
  lockHidden: () => void;
  zoomIn: () => void;
  zoomOut: () => void;
  goBack: () => void;
  goForward: () => void;
  /** A Photo menu item; `action` names it, such as "favorite" or "rate-3". */
  photo: (action: string) => void;
  showAbout: () => void;
  checkUpdates: () => void;
  showSettings: () => void;
  showShortcuts: () => void;
}

/**
 * Route a native menu event to its app action. Returns false for unknown
 * events so callers can ignore forward-compatible additions.
 */
export function dispatchNativeMenuEvent(
  event: string,
  handlers: NativeMenuHandlers,
  action = "",
): boolean {
  switch (event) {
    case "menu-open-folder":
      handlers.importFolder();
      return true;
    case "menu-import-files":
      handlers.importFiles();
      return true;
    case "menu-export":
      handlers.exportToBatch();
      return true;
    case "menu-toggle-sidebar":
      handlers.toggleSidebar();
      return true;
    case "menu-toggle-inspector":
      handlers.toggleInspector();
      return true;
    case "menu-lock-hidden":
      handlers.lockHidden();
      return true;
    case "menu-zoom-in":
      handlers.zoomIn();
      return true;
    case "menu-zoom-out":
      handlers.zoomOut();
      return true;
    case "menu-go-back":
      handlers.goBack();
      return true;
    case "menu-go-forward":
      handlers.goForward();
      return true;
    case "menu-photo":
      handlers.photo(action);
      return true;
    case "menu-about":
      handlers.showAbout();
      return true;
    case "menu-check-updates":
      handlers.checkUpdates();
      return true;
    case "menu-settings":
      handlers.showSettings();
      return true;
    case "menu-shortcuts":
      handlers.showShortcuts();
      return true;
    default:
      return false;
  }
}
