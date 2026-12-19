import { describe, expect, it } from "vitest";
import type { PhotoLocation } from "../../engine/types/commands";
import {
  clustersInView,
  fitView,
  mapScale,
  moveMap,
  project,
  WORLD_VIEW,
  zoomAt,
} from "./geometry";

const size = { width: 720, height: 290 }; // scale at zoom 1 = min(720/360, 290/145) = 2

const photo = (id: string, latitude: number, longitude: number): PhotoLocation => ({
  id,
  name: `${id}.jpg`,
  kind: "photo",
  latitude,
  longitude,
  capturedAt: null,
  modifiedAt: 0,
});

describe("map geometry", () => {
  it("computes scale and returns 0 when canvas is the canvas has no size", () => {
    expect(mapScale({ width: 0, height: 0 }, 1)).toBe(0);
    expect(mapScale({ width: 40, height: 0 }, 4)).toBe(0);
    expect(mapScale(size, 1)).toBe(2);
    expect(mapScale(size, 4)).toBe(8);
  });

  it("keeps the whole width at zoom 1 and clamps panning", () => {
    // Antarctica is below the fold at zoom 1, so there is a little vertical travel.
    expect(moveMap(WORLD_VIEW, 45, -120, size)).toEqual({ latitude: 17.5, longitude: -0, zoom: 1 });

    const zoomed = { latitude: 0, longitude: 0, zoom: 2 };
    // scale = 4: longitudeLimit = 180 - 360/4 = 90, latitudeLimit = 90 - 145/4 = 53.75
    expect(moveMap(zoomed, 80, -150, size)).toEqual({
      latitude: 53.75,
      longitude: -90,
      zoom: 2,
    });
    expect(moveMap(zoomed, 0, 0, size)).toBe(zoomed);
  });

  it("projects coordinates around the viewport center", () => {
    expect(project(0, 0, WORLD_VIEW, size)).toEqual({ x: 360, y: 170 });
    expect(project(10, -20, WORLD_VIEW, size)).toEqual({ x: 320, y: 150 });
  });

  it("returns no clusters for a 0-size canvas", () => {
    const photos = [photo("a", 0, 0)];
    expect(clustersInView(photos, WORLD_VIEW, { width: 0, height: 0 })).toEqual([]);
  });

  it("filters out-of-viewport markers with edge padding and averages cluster centroids", () => {
    const zoomed = { latitude: 0, longitude: 0, zoom: 2 }; // scale = 4, center = (360, 145)
    const photos = [
      // Same 72px cell (5:2): (360, 145) and (362, 149) -> centroid (361, 147)
      photo("c1", 0, 0),
      photo("c2", -1, 0.5),
      // Just outside left edge by 12px (within 16px pad): lon = -93 -> x = 360 - 372 = -12
      photo("edge-in", 0, -93),
      // Far outside left edge: lon = -110 -> x = 360 - 440 = -80
      photo("edge-out", 0, -110),
    ];

    const clusters = clustersInView(photos, zoomed, size);
    expect(clusters).toHaveLength(2);
    expect(clusters[0]).toEqual({
      x: 361,
      y: 147,
      photos: [photos[0], photos[1]],
    });
    expect(clusters[1]).toEqual({
      x: -12,
      y: 145,
      photos: [photos[2]],
    });
  });

  it("zooms around the pointer and clamps to the zoom range", () => {
    // scale 2 -> 4: the point 100px right of center (lon 50) stays under the pointer
    const next = zoomAt(WORLD_VIEW, 2, { x: 460, y: 145 }, size);
    expect(next).toEqual({ latitude: 12.5, longitude: 25, zoom: 2 });
    expect(project(0, 50, next, size).x).toBe(460);
    expect(zoomAt(WORLD_VIEW, 0.5, { x: 0, y: 0 }, size)).toBe(WORLD_VIEW);
  });

  it("fits photos, capping the zoom for a single place", () => {
    expect(fitView([], size)).toBe(WORLD_VIEW);
    expect(fitView([photo("a", 48.8, 2.3)], size)).toEqual({
      latitude: 48.8,
      longitude: 2.3,
      zoom: 16,
    });
    // spans 40° x 20°: zoom = min(600 / 80, 170 / 40) = 4.25
    expect(fitView([photo("a", 0, 0), photo("b", 20, 40)], size)).toEqual({
      latitude: 10,
      longitude: 20,
      zoom: 4.25,
    });
  });
});
