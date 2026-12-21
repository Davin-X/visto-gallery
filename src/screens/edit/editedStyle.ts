import type { EditValues } from "../../engine/types/media";

/** The CSS approximation of a recipe's light and color adjustments. */
export function cssFilter(values: Partial<EditValues>) {
  const warmth = Number(values.warmth || 0);
  return [
    `brightness(${100 + (values.exposure || 0) + (values.shadows || 0) * 0.22 + (values.highlights || 0) * 0.1}%)`,
    `contrast(${100 + (values.contrast || 0) - (values.shadows || 0) * 0.08 + (values.highlights || 0) * 0.12}%)`,
    `saturate(${100 + (values.saturation || 0)}%)`,
    `sepia(${warmth > 0 ? warmth * 0.004 : 0})`,
    `hue-rotate(${warmth < 0 ? warmth * 0.2 : 0}deg)`,
  ].join(" ");
}
