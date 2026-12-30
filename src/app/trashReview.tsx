import { isWindowsPlatform, trashName } from "../engine/utils/shortcut";

export { trashName };

export function trashingNotice(): string {
  return isWindowsPlatform()
    ? "The selected copies are being moved to the Recycle Bin. You can restore them there."
    : "The selected copies are being moved to Finder Trash. You can use Put Back in Finder if needed.";
}
/** Every file a cleanup is about to move to the Trash. */
export function ReviewList({ paths }: { paths: string[] }) {
  return (
    <ul
      className="delete-review-list"
      aria-label={`Files that will move to ${trashName()}`}
      tabIndex={0}
    >
      {paths.map((path) => (
        <li key={path}>{path}</li>
      ))}
    </ul>
  );
}

/**
 * What the Move to Trash dialog calls the items: the name for one, up to
 * three names, or two names and "N more". Falls back to the count when the
 * items aren't loaded.
 */
export function describeTrashTargets(count: number, names: string[]): string {
  const known = names.filter(Boolean);
  if (known.length === 0 || known.length < Math.min(count, 2)) {
    return count === 1 ? "1 item" : `${count.toLocaleString()} items`;
  }
  const quoted = known.map((name) => `“${name}”`);
  if (count === 1) return quoted[0];
  if (count <= 3 && known.length === count) {
    return `${quoted.slice(0, -1).join(", ")} and ${quoted[quoted.length - 1]}`;
  }
  return `${quoted.slice(0, 2).join(", ")} and ${(count - 2).toLocaleString()} more`;
}
