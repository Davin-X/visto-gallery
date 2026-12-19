import React from "react";
import { CachedThumbnail } from "../../design/components/CachedThumbnail";
import { tauri } from "../../engine/commands/tauri";
import { buildBatchRequest, useBatchStore } from "../../engine/stores/useBatchStore";
import type { BatchPreviewRow } from "../../engine/types/commands";
import type { MediaItem } from "../../engine/types/media";
import { formatBytesSimple } from "../../engine/utils/mediaTypes";

/** New names, and on request what each file will weigh, carry or fail with. */
export function BatchOutputPreview({
  items,
  config,
  nameOf,
}: {
  items: MediaItem[];
  config: ReturnType<typeof useBatchStore.getState>;
  nameOf: (item: MediaItem, index: number) => string;
}) {
  const key = JSON.stringify([
    items.map((item) => item.id),
    config.pattern,
    config.format,
    config.quality,
    config.stripMetadata,
    config.removeLocation,
    config.maxDimension,
    config.preset?.id,
  ]);
  // Results carry the settings they were made with, so a changed setting hides them.
  const [preview, setPreview] = React.useState<{
    key: string;
    rows?: BatchPreviewRow[];
    error?: string;
  }>();
  const [busy, setBusy] = React.useState(false);
  const current = preview?.key === key ? preview : undefined;
  const rows = new Map((current?.rows ?? []).map((row) => [row.id, row]));
  const shown = items.slice(0, 6);
  const shownIds = new Set(shown.map((item) => item.id));
  const otherFailures = (current?.rows ?? []).filter((row) => row.error && !shownIds.has(row.id));

  const sampled = items.filter((item) => rows.get(item.id)?.outputSize != null);
  const sampledSource = sampled.reduce((sum, item) => sum + (item.size || 0), 0);
  const sampledOutput = sampled.reduce((sum, item) => sum + rows.get(item.id)!.outputSize!, 0);
  // shortcut: the total is scaled from the sampled files, so mixed selections drift.
  const estimate = sampledSource
    ? (sampledOutput / sampledSource) * items.reduce((sum, item) => sum + (item.size || 0), 0)
    : null;

  const run = async () => {
    setBusy(true);
    try {
      setPreview({ key, rows: await tauri.batch.preview(buildBatchRequest(config, items)) });
    } catch (e) {
      setPreview({ key, error: String(e) });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="batch-summary-preview">
      <div className="batch-preview-head">
        <b>File names</b>
        <small>{items.length > 6 ? `first 6 of ${items.length}` : "in order"}</small>
      </div>
      {items.length === 0 ? (
        <div className="batch-preview-empty">
          <b>Nothing to preview</b>
          <small>Select files in the Library to see their new names.</small>
        </div>
      ) : (
        <>
          {shown.map((item, index) => {
            const row = rows.get(item.id);
            return (
              <div key={item.id} className="batch-preview-row">
                <span className="batch-preview-thumb">
                  {item.kind === "photo" ? (
                    <CachedThumbnail itemId={item.id} name={item.name} size={128} />
                  ) : (
                    <span>{item.kind === "raw" ? "RAW" : "VID"}</span>
                  )}
                </span>
                <span className="batch-preview-name">
                  <small title={item.name}>{item.name}</small>
                  <b title={nameOf(item, index)}>{nameOf(item, index)}</b>
                  {row && !row.error && (
                    <em>
                      {formatBytesSimple(item.size || 0)} → {formatBytesSimple(row.outputSize ?? 0)}
                      {row.changes.length > 0 && ` · ${row.changes.join(" · ")}`}
                    </em>
                  )}
                  {row?.error && <em className="batch-preview-fail">{row.error}</em>}
                </span>
              </div>
            );
          })}
          {otherFailures.map((row) => (
            <p key={row.id} className="batch-error">
              {items.find((item) => item.id === row.id)?.name ?? "A file"}: {row.error}
            </p>
          ))}
          {estimate != null && (
            <p className="batch-hint" role="status">
              Estimated output: ≈ {formatBytesSimple(estimate)}
            </p>
          )}
          {current?.error && <p className="batch-error">{current.error}</p>}
          <button type="button" className="batch-warning-action" onClick={run} disabled={busy}>
            {busy ? "Checking…" : "Preview sizes and metadata"}
          </button>
        </>
      )}
    </div>
  );
}
