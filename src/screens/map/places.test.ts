import { describe, expect, it } from "vitest";
import { WORLD_VIEW } from "./geometry";
import { boxesOverlap, labelBox, labelsInView, nearestPlace } from "./places";

const size = { width: 900, height: 500 };
const width = (text: string) => text.length * 6;

describe("nearestPlace", () => {
  it("names a place, qualifies a distant one, and gives up in open ocean", () => {
    expect(nearestPlace(38.72, -9.15)).toBe("Lisbon, Portugal");
    expect(nearestPlace(38.0, -9.15)).toMatch(/^Near /);
    expect(nearestPlace(-45, -130)).toBeNull();
  });
});

describe("labelsInView", () => {
  it("shows countries zoomed out and adds cities, without overlaps, as you zoom in", () => {
    const world = labelsInView(WORLD_VIEW, size, width);
    expect(world.some((label) => label.kind === "country")).toBe(true);
    const europe = labelsInView({ latitude: 48, longitude: 10, zoom: 12 }, size, width);
    expect(europe.filter((label) => label.kind === "city").length).toBeGreaterThan(5);
    for (const [i, a] of europe.entries()) {
      for (const b of europe.slice(i + 1)) {
        expect(boxesOverlap(labelBox(a, width), labelBox(b, width))).toBe(false);
      }
    }
  });
});
