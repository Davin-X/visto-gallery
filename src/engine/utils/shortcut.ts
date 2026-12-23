/**
 * Return the platform-appropriate search keyboard shortcut label.
 * macOS -> "⌘F", everything else -> "Ctrl F".
 */
function platformName(): string | null {
  if (typeof navigator === "undefined") return null;
  const uaData = (navigator as unknown as { userAgentData?: { platform?: string } }).userAgentData;
  return uaData?.platform || navigator.platform || "";
}

export function isWindowsPlatform(): boolean {
  return /windows|win32|win64/i.test(platformName() ?? "");
}

/** What the system calls its file browser. */
export function fileManagerName(): string {
  return isWindowsPlatform() ? "File Explorer" : "Finder";
}

export function searchShortcutLabel(): string {
  const platform = platformName();
  return platform === null || /mac|iphone|ipad|ipod/i.test(platform) ? "⌘F" : "Ctrl F";
}
