// Rebuilds src/screens/map/places.json (city and country labels) from Natural Earth 1:50m (v5.1.2, public domain).
// Usage: node scripts/build-places.mjs <ne_50m_admin_0_countries.geojson> <ne_50m_populated_places_simple.geojson>
// https://github.com/nvkelso/natural-earth-vector/tree/v5.1.2/geojson
import { readFileSync, writeFileSync } from "node:fs";

const read = (path) => JSON.parse(readFileSync(path, "utf8")).features;
const round = (n, places = 2) => Number(n.toFixed(places));

// Each row: [name, country, latitude, longitude, minZoom]. minZoom is Natural Earth's label zoom.
const places = read(process.argv[3])
  .map(({ properties: p }) => [
    p.name,
    p.adm0name,
    round(p.latitude),
    round(p.longitude),
    round(p.min_zoom, 1),
  ])
  .sort((a, b) => a[4] - b[4]);
// Each row: [name, latitude, longitude, minZoom, maxZoom].
const countries = read(process.argv[2])
  .filter(({ properties: p }) => p.LABEL_X != null && p.MIN_LABEL != null)
  .map(({ properties: p }) => [
    p.NAME,
    round(p.LABEL_Y),
    round(p.LABEL_X),
    round(p.MIN_LABEL, 1),
    round(p.MAX_LABEL, 1),
  ]);

writeFileSync(
  new URL("../src/screens/map/places.json", import.meta.url),
  JSON.stringify({ places, countries }),
);
console.log(`${places.length} places, ${countries.length} countries`);
