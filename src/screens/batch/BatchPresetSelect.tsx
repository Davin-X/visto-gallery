import { useEffect, useState } from "react";
import { describeError } from "../../app/utils/describeError";
import { tauri } from "../../engine/commands/tauri";
import type { EditPreset } from "../../engine/types/media";

interface BatchPresetSelectProps {
  preset: EditPreset | null;
  onChange: (preset: EditPreset | null) => void;
}

export function BatchPresetSelect({ preset, onChange }: BatchPresetSelectProps) {
  const [presets, setPresets] = useState<EditPreset[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    tauri.edit.listPresets().then(
      (loaded) => {
        setPresets(loaded);
        // The preset may have been changed or deleted in Edit since it was picked.
        if (preset) onChange(loaded.find((p) => p.id === preset.id) ?? null);
      },
      (reason) => setError(`Could not load presets: ${describeError(reason)}`),
    );
    // Load once per mount.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <div className="batch-field">
      <span className="batch-field-label">
        <span>Edit preset</span>
      </span>
      <select
        className="batch-select"
        value={preset?.id ?? ""}
        onChange={(event) => onChange(presets.find((p) => p.id === event.target.value) ?? null)}
        aria-label="Edit preset"
      >
        <option value="">None</option>
        {presets.map((p) => (
          <option key={p.id} value={p.id}>
            {p.name}
          </option>
        ))}
      </select>
      <small className="batch-help">
        {error ??
          (presets.length
            ? "Applies the preset’s light and color adjustments to the exported copies. Thumbnails here do not preview it."
            : "Save a preset in Edit to apply it to many photos here.")}
      </small>
    </div>
  );
}
