import type { EditValues } from "../types/media";

// Presets are a look: crop, rotation and flip belong to one photo and stay put.
export const LOOK_KEYS = [
  "exposure",
  "contrast",
  "warmth",
  "shadows",
  "highlights",
  "saturation",
] as const;

export function withLook(base: EditValues, look: Partial<EditValues>): EditValues {
  const next = { ...base };
  for (const key of LOOK_KEYS) next[key] = Number(look[key]) || 0;
  return next;
}

/** A complete, geometry-free set of edit values for a saved look. */
export function lookOf(look: Partial<EditValues>): EditValues {
  return withLook({ rotation: 0, flip: false } as EditValues, look);
}
