import data from "./places.json";
import { mapScale, project, type MapSize, type MapView } from "./geometry";

// Natural Earth 1:50m populated places and Admin 0 label points, v5.1.2, public domain.
// Rebuilt by scripts/build-places.mjs.
type Place = [name: string, country: string, latitude: number, longitude: number, minZoom: number];
type CountryLabel = [name: string, latitude: number, longitude: number, min: number, max: number];

const places = data.places as Place[];
const countries = data.countries as CountryLabel[];

export interface MapLabel {
  text: string;
  x: number;
  y: number;
  kind: "country" | "city";
}

/** Natural Earth's label zoom, which is the web-map zoom level where the world is 256 * 2^z pixels wide. */
function labelZoom(view: MapView, size: MapSize): number {
  const scale = mapScale(size, view.zoom);
  return scale ? Math.log2((360 * scale) / 256) : 0;
}

const EARTH_KM = 6371;
function distanceKm(lat1: number, lon1: number, lat2: number, lon2: number): number {
  const rad = Math.PI / 180;
  const a =
    Math.sin(((lat2 - lat1) * rad) / 2) ** 2 +
    Math.cos(lat1 * rad) * Math.cos(lat2 * rad) * Math.sin(((lon2 - lon1) * rad) / 2) ** 2;
  return 2 * EARTH_KM * Math.asin(Math.sqrt(a));
}

/** "Lisbon, Portugal", "Near Lisbon, Portugal" or null when no listed place is within 400 km. */
export function nearestPlace(latitude: number, longitude: number): string | null {
  let best: Place | undefined;
  let bestKm = Infinity;
  for (const place of places) {
    const km = distanceKm(latitude, longitude, place[2], place[3]);
    if (km < bestKm) [best, bestKm] = [place, km];
  }
  if (!best || bestKm > 400) return null;
  return `${bestKm > 60 ? "Near " : ""}${best[0]}, ${best[1]}`;
}

export type Box = { left: number; right: number; top: number; bottom: number };

/** The screen rectangle a label takes. City labels sit right of their dot; country labels are centered. */
export function labelBox(
  label: MapLabel,
  width: (text: string, kind: MapLabel["kind"]) => number,
): Box {
  const w = width(label.text, label.kind);
  const left = label.kind === "city" ? label.x - 4 : label.x - w / 2;
  return { left, right: left + w + 8, top: label.y - 8, bottom: label.y + 8 };
}

export const boxesOverlap = (a: Box, b: Box) =>
  a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;

/**
 * Labels worth drawing at this view: countries first, then cities, skipping any
 * that would run off the map or overlap a `taken` box (photo markers) or a label
 * already placed. `width` measures a label in pixels.
 */
export function labelsInView(
  view: MapView,
  size: MapSize,
  width: (text: string, kind: MapLabel["kind"]) => number,
  taken: Box[] = [],
): MapLabel[] {
  const zoom = labelZoom(view, size);
  const candidates: MapLabel[] = [];
  const add = (text: string, kind: MapLabel["kind"], latitude: number, longitude: number) => {
    const { x, y } = project(latitude, longitude, view, size);
    if (x < 0 || y < 0 || x > size.width || y > size.height) return;
    candidates.push({ text, kind, x, y });
  };
  for (const [name, latitude, longitude, min, max] of countries) {
    if (zoom >= min && zoom <= max) add(name, "country", latitude, longitude);
  }
  for (const [name, , latitude, longitude, min] of places) {
    if (zoom >= min) add(name, "city", latitude, longitude);
  }
  const placed: Box[] = [...taken];
  const labels: MapLabel[] = [];
  for (const label of candidates) {
    const box = labelBox(label, width);
    const clipped =
      box.left < 0 || box.top < 0 || box.right > size.width || box.bottom > size.height;
    if (clipped || placed.some((p) => boxesOverlap(box, p))) {
      continue;
    }
    placed.push(box);
    labels.push(label);
    if (labels.length >= 120) break;
  }
  return labels;
}

const placeNames = new Map<string, string>();

/** Photos under the name of their nearest place, in the order given. */
export function groupByPlace<T extends { latitude: number; longitude: number }>(
  photos: T[],
): [place: string, photos: T[]][] {
  const groups = new Map<string, T[]>();
  for (const photo of photos) {
    // To about 1 km, so a burst from one spot searches the place list once.
    const key = `${photo.latitude.toFixed(2)},${photo.longitude.toFixed(2)}`;
    let name = placeNames.get(key);
    if (name === undefined) {
      name = nearestPlace(photo.latitude, photo.longitude)?.replace(/^Near /, "") ?? "Elsewhere";
      placeNames.set(key, name);
    }
    const group = groups.get(name);
    if (group) group.push(photo);
    else groups.set(name, [photo]);
  }
  return [...groups];
}
