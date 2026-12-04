import { useEffect, useState, type FormEvent } from "react";
import { tauri } from "../../engine/commands/tauri";
import { describeError } from "../../app/utils/describeError";
import type { EditPreset, EditValues } from "../../engine/types/media";

// Presets are a look: crop, rotation and flip belong to one photo and stay put.
const LOOK_KEYS = [
  "exposure",
  "contrast",
  "warmth",
  "shadows",
  "highlights",
  "saturation",
] as const;

function withLook(base: EditValues, look: Partial<EditValues>): EditValues {
  const next = { ...base };
  for (const key of LOOK_KEYS) next[key] = Number(look[key]) || 0;
  return next;
}

interface EditPresetsProps {
  values: EditValues;
  onApply: (values: EditValues) => void;
  onNotice: (text: string) => void;
}

export function EditPresets({ values, onApply, onNotice }: EditPresetsProps) {
  const [presets, setPresets] = useState<EditPreset[]>([]);
  const [name, setName] = useState("");
  const [saving, setSaving] = useState(false);
  const [deletingId, setDeletingId] = useState<string | null>(null);
  const hasLook = LOOK_KEYS.some((key) => values[key]);

  const reload = () =>
    tauri.edit.listPresets().then(setPresets, (error) => {
      onNotice(`Could not load presets: ${describeError(error)}`);
    });

  useEffect(() => {
    void reload();
    // Load once per mount; saves and deletes reload explicitly.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const save = async (event: FormEvent) => {
    event.preventDefault();
    const trimmed = name.trim();
    if (!trimmed || !hasLook || saving) return;
    setSaving(true);
    try {
      // Saving under an existing name updates that preset instead of adding a twin.
      const id = presets.find((preset) => preset.name === trimmed)?.id;
      await tauri.edit.savePreset({
        id,
        name: trimmed,
        edits: withLook({ ...values, rotation: 0, flip: false }, values),
      });
      setName("");
      await reload();
      onNotice(`${id ? "Updated" : "Saved"} preset “${trimmed}”`);
    } catch (error) {
      onNotice(`Could not save preset: ${describeError(error)}`);
    } finally {
      setSaving(false);
    }
  };

  const remove = async (preset: EditPreset) => {
    if (deletingId !== preset.id) {
      setDeletingId(preset.id);
      return;
    }
    setDeletingId(null);
    try {
      await tauri.edit.deletePreset(preset.id);
      await reload();
    } catch (error) {
      onNotice(`Could not delete preset: ${describeError(error)}`);
    }
  };

  return (
    <section className="edit-adjustment-group edit-presets" aria-label="Presets">
      <h3>Presets</h3>
      {presets.length > 0 && (
        <ul className="edit-preset-list">
          {presets.map((preset) => (
            <li key={preset.id}>
              <button
                type="button"
                className="quiet-button edit-preset-apply"
                title={`Apply ${preset.name}`}
                onClick={() => onApply(withLook(values, preset.edits))}
              >
                {preset.name}
              </button>
              <button
                type="button"
                className="quiet-button"
                aria-label={`${deletingId === preset.id ? "Confirm delete" : "Delete"} preset ${preset.name}`}
                onClick={() => void remove(preset)}
                onBlur={() => setDeletingId(null)}
              >
                {deletingId === preset.id ? "Delete?" : "×"}
              </button>
            </li>
          ))}
        </ul>
      )}
      <form className="edit-preset-form" onSubmit={save}>
        <input
          type="text"
          value={name}
          maxLength={60}
          placeholder="Preset name"
          aria-label="Preset name"
          onChange={(event) => setName(event.target.value)}
        />
        <button
          type="submit"
          className="quiet-button"
          disabled={!name.trim() || !hasLook || saving}
          title={hasLook ? "Save these adjustments" : "Make an adjustment first"}
        >
          Save preset
        </button>
      </form>
    </section>
  );
}
