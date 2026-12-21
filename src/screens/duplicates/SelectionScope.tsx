/** What Move to Trash would actually take, keepers included. */
export function SelectionScope({ total, keepers }: { total: number; keepers: number }) {
  return (
    <span className="duplicate-selection-savings">
      {total.toLocaleString()} selected for Trash
      {keepers > 0 && ` · includes ${keepers.toLocaleString()} keeper${keepers === 1 ? "" : "s"}`}
    </span>
  );
}
