import { useEffect, useState } from "react";
import { tauri } from "../../engine/commands/tauri";
import type { LibraryFolder, SmartRule } from "../../engine/types/commands";

const MAX_RULES = 20;
/** What one typed unit is in the stored value. */
const UNIT = { size: 1024 * 1024, duration: 1000, source: 1 } as const;

export function isRuleComplete(rule: SmartRule): boolean {
  if (rule.field === "source") return Boolean(rule.path);
  const min = rule.min ?? 0;
  const max = rule.max ?? Number.MAX_SAFE_INTEGER;
  return (rule.min != null || rule.max != null) && min >= 0 && max >= min;
}

interface SmartRulesEditorProps {
  rules: SmartRule[];
  match: "all" | "any";
  onChange: (rules: SmartRule[], match: "all" | "any") => void;
  disabled: boolean;
}

export function SmartRulesEditor({ rules, match, onChange, disabled }: SmartRulesEditorProps) {
  const [folders, setFolders] = useState<LibraryFolder[]>([]);
  const needsFolders = rules.some((rule) => rule.field === "source");

  useEffect(() => {
    if (!needsFolders) return;
    let live = true;
    tauri.library
      .getFolders()
      .then((next) => live && setFolders(next))
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [needsFolders]);

  const replace = (index: number, next: SmartRule) =>
    onChange(
      rules.map((rule, at) => (at === index ? next : rule)),
      match,
    );

  const bound = (index: number, rule: SmartRule, key: "min" | "max", label: string) => (
    <input
      type="number"
      min={0}
      step="any"
      placeholder={key}
      aria-label={label}
      value={rule[key] == null ? "" : (rule[key] as number) / UNIT[rule.field]}
      onChange={(e) =>
        replace(index, {
          ...rule,
          [key]: Number.isNaN(e.target.valueAsNumber)
            ? undefined
            : Math.round(e.target.valueAsNumber * UNIT[rule.field]),
        })
      }
      disabled={disabled}
    />
  );

  return (
    <div className="filter-section" role="group" aria-label="Rules">
      <div className="filter-section-heading">
        <span className="filter-section-label">Rules</span>
        <span className="filter-section-hint">AND / OR / NOT</span>
      </div>
      {rules.length > 1 && (
        <div className="filter-chip-row" role="group" aria-label="Rule matching">
          {(["all", "any"] as const).map((value) => (
            <button
              key={value}
              type="button"
              className={`quick-filter${match === value ? " active" : ""}`}
              aria-pressed={match === value}
              onClick={() => onChange(rules, value)}
              disabled={disabled}
            >
              {value === "all" ? "All rules (AND)" : "Any rule (OR)"}
            </button>
          ))}
        </div>
      )}
      {rules.map((rule, index) => {
        const name = `Rule ${index + 1}`;
        return (
          <div className="smart-rule" key={index}>
            <select
              aria-label={`${name} field`}
              value={rule.field}
              onChange={(e) =>
                replace(index, {
                  field: e.target.value as SmartRule["field"],
                  negate: rule.negate,
                })
              }
              disabled={disabled}
            >
              <option value="source">Source</option>
              <option value="size">Size (MB)</option>
              <option value="duration">Video length (s)</option>
            </select>
            <select
              aria-label={`${name} condition`}
              value={rule.negate ? "not" : "is"}
              onChange={(e) => replace(index, { ...rule, negate: e.target.value === "not" })}
              disabled={disabled}
            >
              <option value="is">is</option>
              <option value="not">is not</option>
            </select>
            {rule.field === "source" ? (
              <select
                className="smart-rule-source"
                aria-label={`${name} source folder`}
                value={rule.path ?? ""}
                onChange={(e) => replace(index, { ...rule, path: e.target.value })}
                disabled={disabled}
              >
                <option value="">Choose a source…</option>
                {/* Keep a saved source that is no longer listed. */}
                {rule.path && !folders.some((folder) => folder.path === rule.path) && (
                  <option value={rule.path}>{rule.path}</option>
                )}
                {folders.map((folder) => {
                  const duplicate = folders.some(
                    (other) => other.path !== folder.path && other.name === folder.name,
                  );
                  return (
                    <option key={folder.path} value={folder.path}>
                      {duplicate ? `${folder.name} — ${folder.path}` : folder.name}
                    </option>
                  );
                })}
              </select>
            ) : (
              <>
                {bound(index, rule, "min", `${name} minimum`)}
                <span>to</span>
                {bound(index, rule, "max", `${name} maximum`)}
              </>
            )}
            <button
              type="button"
              className="quiet-button"
              aria-label={`Remove ${name.toLowerCase()}`}
              onClick={() =>
                onChange(
                  rules.filter((_, at) => at !== index),
                  match,
                )
              }
              disabled={disabled}
            >
              Remove
            </button>
          </div>
        );
      })}
      <button
        type="button"
        className="quiet-button"
        onClick={() => onChange([...rules, { field: "size", negate: false }], match)}
        disabled={disabled || rules.length >= MAX_RULES}
      >
        Add rule
      </button>
    </div>
  );
}
