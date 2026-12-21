import countries from "./countries.json";
import { mapScale, type MapSize, type MapView } from "./geometry";
import { labelsInView, type Box } from "./places";

// Natural Earth 1:50m Admin 0 countries, v5.1.2, public domain.
// Rebuilt by scripts/build-atlas.mjs: rounded to two decimals and simplified to about 2 km.
// https://github.com/nvkelso/natural-earth-vector/tree/v5.1.2/geojson
let land: Path2D | undefined;

function landPath(): Path2D {
  if (land) return land;
  land = new Path2D();
  for (const polygon of countries) {
    for (const ring of polygon) {
      const [[longitude, latitude], ...points] = ring;
      land.moveTo(longitude, -latitude);
      for (const [x, y] of points) land.lineTo(x, -y);
      land.closePath();
    }
  }
  return land;
}

/** `markers` are the photo markers' screen boxes, which labels keep clear of. */
export function drawAtlas(
  canvas: HTMLCanvasElement,
  view: MapView,
  size: MapSize,
  markers: Box[] = [],
) {
  const scale = mapScale(size, view.zoom);
  if (!scale) return;
  const context = canvas.getContext("2d");
  if (!context) return;

  const ratio = window.devicePixelRatio || 1;
  canvas.width = Math.round(size.width * ratio);
  canvas.height = Math.round(size.height * ratio);
  context.scale(ratio, ratio);

  const css = getComputedStyle(canvas);
  context.save();
  context.translate(
    size.width / 2 - view.longitude * scale,
    size.height / 2 + view.latitude * scale,
  );
  context.scale(scale, scale);
  context.lineWidth = 0.7 / scale;
  const shapes = landPath();
  context.fillStyle = css.getPropertyValue("--map-land").trim();
  context.fill(shapes, "evenodd");
  context.strokeStyle = css.getPropertyValue("--map-coast").trim();
  context.stroke(shapes);
  // Antarctica's data stops at the pole; carry it down instead of ending on a ruled line.
  context.fillStyle = css.getPropertyValue("--map-land").trim();
  context.fillRect(-180, 89.5, 360, 180);
  context.restore();
  drawLabels(context, css, view, size, markers);
}

function drawLabels(
  context: CanvasRenderingContext2D,
  css: CSSStyleDeclaration,
  view: MapView,
  size: MapSize,
  markers: Box[],
) {
  const family = css.fontFamily || "system-ui, sans-serif";
  const font = (kind: "country" | "city") =>
    kind === "country" ? `600 10px ${family}` : `500 11px ${family}`;
  const labels = labelsInView(
    view,
    size,
    (text, kind) => {
      context.font = font(kind);
      return context.measureText(kind === "country" ? text.toUpperCase() : text).width;
    },
    markers,
  );
  const ink = css.getPropertyValue("--map-label").trim();
  const halo = css.getPropertyValue("--map-land").trim();
  context.textBaseline = "middle";
  context.lineJoin = "round";
  context.lineWidth = 3;
  context.strokeStyle = halo;
  for (const { text, x, y, kind } of labels) {
    context.font = font(kind);
    context.fillStyle = ink;
    if (kind === "country") {
      context.globalAlpha = 0.7;
      context.textAlign = "center";
      const label = text.toUpperCase();
      context.strokeText(label, x, y);
      context.fillText(label, x, y);
      context.globalAlpha = 1;
    } else {
      context.textAlign = "left";
      context.beginPath();
      context.arc(x, y, 2, 0, Math.PI * 2);
      context.fill();
      context.strokeText(text, x + 5, y);
      context.fillText(text, x + 5, y);
    }
  }
}
