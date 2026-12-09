// Rebuilds src/screens/map/countries.json from Natural Earth 1:50m countries (v5.1.2, public domain).
// Usage: node scripts/build-atlas.mjs <ne_50m_admin_0_countries.geojson>
// https://github.com/nvkelso/natural-earth-vector/blob/v5.1.2/geojson/ne_50m_admin_0_countries.geojson
import { readFileSync, writeFileSync } from "node:fs";

const round = (n) => Math.round(n * 100) / 100;
// Douglas-Peucker: keeps the drawing fast when zoomed out; 0.02 degrees is about 2 km.
const TOLERANCE = 0.02;
function simplify(points) {
  const [a, b] = [points[0], points[points.length - 1]];
  const [dx, dy] = [b[0] - a[0], b[1] - a[1]];
  const length = Math.hypot(dx, dy);
  let [far, index] = [0, 0];
  for (let i = 1; i < points.length - 1; i++) {
    const [px, py] = [points[i][0] - a[0], points[i][1] - a[1]];
    const d = length ? Math.abs(px * dy - py * dx) / length : Math.hypot(px, py);
    if (d > far) [far, index] = [d, i];
  }
  if (far <= TOLERANCE) return [a, b];
  return [...simplify(points.slice(0, index + 1)).slice(0, -1), ...simplify(points.slice(index))];
}
const polygons = [];
for (const { geometry } of JSON.parse(readFileSync(process.argv[2], "utf8")).features) {
  const parts = geometry.type === "Polygon" ? [geometry.coordinates] : geometry.coordinates;
  for (const part of parts) {
    const rings = part.map((ring) => simplify(ring.map(([x, y]) => [round(x), round(y)])));
    polygons.push(rings.filter((ring) => ring.length >= 4));
  }
}
writeFileSync(
  new URL("../src/screens/map/countries.json", import.meta.url),
  JSON.stringify(polygons),
);
console.log(`${polygons.length} polygons`);
