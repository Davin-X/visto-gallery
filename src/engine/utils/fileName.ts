/**
 * File names for display.
 *
 * `MediaItem.name` is the full file name including its extension
 * ("IMG_0042.HEIC"); `extension` is the lowercase extension on its own.
 */

/** The name to show, with or without its extension per the user's setting. */
export function displayFileName(name: string, extension: string, showExtension: boolean): string {
  if (showExtension || !extension) return name;
  const suffix = `.${extension}`;
  return name.toLowerCase().endsWith(suffix.toLowerCase()) && name.length > suffix.length
    ? name.slice(0, -suffix.length)
    : name;
}

/**
 * Split a name for middle truncation: the head may be cut with an ellipsis,
 * the tail always stays visible. Names in a folder often share a long prefix
 * ("selective-focus-shot-of-…"), so the end is what tells them apart.
 */
export function splitForMiddleTruncation(text: string, tailLength = 10): [string, string] {
  if (text.length <= tailLength * 2) return [text, ""];
  return [text.slice(0, -tailLength), text.slice(-tailLength)];
}

/** Windows paths with `/` separators; a Mac file name may contain `\\`, so others stay as they are. */
function slashed(path: string): string {
  return /^([a-z]:[\\/]|\\\\)/i.test(path) ? path.replace(/\\/g, "/") : path;
}

/** Return the folder containing a file, preserving paths without a parent. */
export function parentFolder(path: string): string {
  const index = slashed(path).lastIndexOf("/");
  // Keep the separator of a drive root: "C:" alone is not a folder.
  if (/^[a-z]:$/i.test(path.slice(0, index))) return path.slice(0, index + 1);
  return index > 0 ? path.slice(0, index) : path;
}

/** The last part of a path, ignoring trailing separators. */
export function baseName(path: string): string {
  return slashed(path).replace(/\/+$/, "").split("/").pop() || path;
}

/** True when `path` sits below `folder` (not when it is the folder itself). */
export function isInsideFolder(path: string, folder: string): boolean {
  const prefix = `${slashed(folder).replace(/\/+$/, "")}/`;
  return path !== folder && slashed(path).startsWith(prefix);
}
