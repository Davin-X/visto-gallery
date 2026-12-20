import type { CSSProperties } from "react";

/** Labeled range slider row with live percentage fill and formatted value readout. */
export function SettingsSliderRow({
  label,
  description,
  value,
  min,
  max,
  step,
  unit,
  defaultValue,
  ariaLabel,
  onChange,
}: {
  label: string;
  description: string;
  value: number;
  min: number;
  max: number;
  step: number;
  unit: string;
  defaultValue: number;
  ariaLabel: string;
  onChange: (value: number) => void;
}) {
  const progress = max > min ? `${((value - min) / (max - min)) * 100}%` : "0%";
  return (
    <div className="settings-row">
      <div className="settings-row-label">
        <b>{label}</b>
        <span className="settings-row-desc">{description}</span>
      </div>
      <div className="settings-row-control" style={{ alignItems: "center" }}>
        <input
          type="range"
          className="settings-slider"
          style={{ "--slider-progress": progress } as CSSProperties}
          min={min}
          max={max}
          step={step}
          value={value}
          onChange={(e) => onChange(Number(e.target.value))}
          aria-label={ariaLabel}
        />
        <span className="settings-slider-value">
          {/* Commits on blur or Enter, so a half-typed number is not clamped. */}
          <input
            key={value}
            type="number"
            className="settings-slider-number"
            aria-label={`${ariaLabel} value`}
            min={min}
            max={max}
            step={step}
            defaultValue={value}
            onBlur={(e) => {
              const typed = e.target.value === "" ? value : Number(e.target.value);
              const next = Math.min(max, Math.max(min, typed));
              e.target.value = String(next);
              if (next !== value) onChange(next);
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter") e.currentTarget.blur();
            }}
          />
          {unit}
        </span>
        <button
          type="button"
          className="quiet-button"
          aria-label={`Reset ${ariaLabel}`}
          disabled={value === defaultValue}
          onClick={() => onChange(defaultValue)}
        >
          Reset
        </button>
      </div>
    </div>
  );
}
