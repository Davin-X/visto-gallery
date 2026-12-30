import type { FileDuplicateGroup, FileDuplicateItem } from "../../engine/types/commands";
import { CheckIcon, FolderIcon } from "../../design/components/icons";
import { MiddleTruncate } from "../../design/components/MiddleTruncate";
import { formatBytesSimple } from "../../engine/utils/mediaTypes";
import { isInsideFolder, parentFolder } from "../../engine/utils/fileName";
import { fileManagerName } from "../../engine/utils/shortcut";

/** The row's folder relative to the folder being scanned, so one scan does not
 *  print the same absolute prefix on every line. */
function folderWithin(path: string, scope: string | undefined): string {
  const folder = parentFolder(path);
  if (!scope) return folder;
  const base = scope.replace(/\/+$/, "");
  if (folder === base) return "This folder";
  // A drive root such as `D:\` already ends in its separator.
  if (isInsideFolder(folder, base)) return folder.slice(base.length).replace(/^[\\/]/, "");
  return folder;
}

export function FileGroup({
  group,
  keeperId,
  selected,
  scope,
  busy,
  onToggle,
  onReveal,
  onSelectCopies,
}: {
  group: FileDuplicateGroup;
  keeperId: string | undefined;
  selected: Set<string>;
  scope: string | undefined;
  busy: boolean;
  onToggle: (id: string) => void;
  onReveal: (id: string) => void;
  onSelectCopies: (group: FileDuplicateGroup) => void;
}) {
  const reclaimable = group.items
    .filter((item) => item.id !== keeperId)
    .reduce((sum, item) => sum + item.size, 0);
  const row = (item: FileDuplicateItem) => {
    const isSelected = selected.has(item.id);
    return (
      <li key={item.id} className={`file-duplicate-row${isSelected ? " is-selected" : ""}`}>
        <button
          type="button"
          className="file-duplicate-pick"
          aria-pressed={isSelected}
          aria-label={`${isSelected ? "Deselect" : "Select"} ${item.name} in ${folderWithin(item.path, scope)}`}
          onClick={() => onToggle(item.id)}
        >
          <span className={`file-duplicate-check${isSelected ? " is-on" : ""}`} aria-hidden="true">
            {isSelected ? <CheckIcon size={11} /> : null}
          </span>
        </button>
        <span className="file-duplicate-ext" aria-hidden="true">
          {item.extension || "file"}
        </span>
        <span className="file-duplicate-main">
          <span className="file-duplicate-name" title={item.path}>
            {item.name}
          </span>
          <MiddleTruncate text={folderWithin(item.path, scope)} className="file-duplicate-path" />
        </span>
        <span className="file-duplicate-size">{formatBytesSimple(item.size)}</span>
        {item.keeper ? <span className="file-duplicate-keep">Keep</span> : null}
        <button
          type="button"
          className="duplicate-tile-tool"
          title={`Show in ${fileManagerName()}`}
          aria-label={`Show ${item.name} in ${fileManagerName()}`}
          onClick={() => onReveal(item.id)}
        >
          <FolderIcon size={13} />
        </button>
      </li>
    );
  };
  return (
    <section className="duplicate-group">
      <header className="duplicate-group-head">
        <div className="duplicate-group-copy">
          <span className="duplicate-group-title">{group.items.length} identical copies</span>
          <span className="duplicate-group-sub">
            {formatBytesSimple(group.size)} each · <b>{formatBytesSimple(reclaimable)}</b>{" "}
            reclaimable
          </span>
        </div>
        <div className="duplicate-group-actions">
          <button
            type="button"
            className="quiet-button"
            disabled={busy}
            onClick={() => onSelectCopies(group)}
          >
            Select copies
          </button>
        </div>
      </header>
      <ul className="file-duplicate-rows">{group.items.map(row)}</ul>
    </section>
  );
}
