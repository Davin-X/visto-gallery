import { describe, expect, it } from "vitest";
import { WORLD_VIEW } from "./geometry";
import { boxesOverlap, labelBox, labelsInView, groupByPlace, nearestPlace } from "./places";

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

  it("drops labels that would run off the map", () => {
    const europe = labelsInView({ latitude: 48, longitude: 10, zoom: 12 }, size, width);
    for (const label of europe) {
      const box = labelBox(label, width);
      expect(box.left).toBeGreaterThanOrEqual(0);
      expect(box.top).toBeGreaterThanOrEqual(0);
      expect(box.right).toBeLessThanOrEqual(size.width);
      expect(box.bottom).toBeLessThanOrEqual(size.height);
    }
  });

  it("keeps labels clear of photo markers", () => {
    const view = { latitude: 48, longitude: 10, zoom: 12 };
    const [first] = labelsInView(view, size, width);
    const marker = {
      left: first.x - 26,
      right: first.x + 26,
      top: first.y - 26,
      bottom: first.y + 26,
    };
    const labels = labelsInView(view, size, width, [marker]);
    expect(labels).not.toContainEqual(first);
    for (const label of labels) {
      expect(boxesOverlap(labelBox(label, width), marker)).toBe(false);
    }
  });
});

describe("groupByPlace", () => {
  it("keeps photos in order under their nearest place", () => {
    const paris = { latitude: 48.8566, longitude: 2.3522 };
    const sea = { latitude: -45, longitude: -120 };
    expect(groupByPlace([paris, sea, paris])).toEqual([
      ["Paris, France", [paris, paris]],
      ["Elsewhere", [sea]],
    ]);
  });
});
