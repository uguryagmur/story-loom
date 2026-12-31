// Where every point of the opening is at a time: first in a flat cloth, then in an open book.
// One unit is the distance between two rows of the cloth. A point has a side (-1 left, 1 right),
// a distance from the spine measured along the page, and a height from the foot of the page.

export const ROWS = 16;
/** The size of one page, and the distance between two warp threads. */
export const WIDE = 11.6, HIGH = 18, STEP = 0.62;
/** Warp threads on each side of the middle one. */
export const WARPS = 18;
/** When the book lies there; from then on it only breathes. */
export const REST = 6.4;
const WEAVE = 0.75, FOLD = 3.75;

export const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v));
export const mix = (a, b, t) => a + (b - a) * t;
export const smooth = (v) => { const t = clamp(v); return t * t * (3 - 2 * t); };
export const span = (t, from, to) => smooth((t - from) / (to - from));

/** The height of a row on the page; the first one is at the top. */
export const rowAt = (i) => HIGH - 1.5 - i;

// The shuttle starts slowly and finds its rhythm.
const passes = [];
for (let i = 0, at = WEAVE; i < ROWS; i++) {
  const lasts = 0.125 + 0.24 * Math.exp(-i / 3.2);
  passes.push([at, at + lasts]);
  at += lasts;
}
/** How far the shuttle is through a row: below 0 before it, above 1 after it. */
export const pass = (i, t) => (t - passes[i][0]) / (passes[i][1] - passes[i][0]);
export const woven = passes[ROWS - 1][1];

/** What the whole does at a time. */
export function pose(t) {
  const open = span(t, FOLD + 0.25, FOLD + 1.75);
  // The halves rise, and sink again a little slower than they rose.
  const rise = (late) => {
    const at = (t - FOLD - late) / 1.75;
    return at <= 0 || at >= 1 ? 0 : 0.78 * Math.sin(Math.PI * Math.pow(at, 0.72)) ** 1.4;
  };
  const breath = Math.sin(t * 1.15) * span(t, REST - 0.6, REST + 1.5);
  // Below the paper the other sheets come out once it has closed.
  const thick = span(t, 5.2, 5.95);
  return { t, open, rise, breath, thick, tilt: mix(Math.PI / 2, 0.93, span(t, FOLD, FOLD + 1.6)), zoom: mix(1, 1.16, span(t, FOLD + 0.2, FOLD + 1.9)) };
}

const NODES = 40;
const along = Array.from({ length: NODES + 1 }, (_, n) => WIDE * Math.pow(n / NODES, 1.6));

/**
 * The cross-section of a sheet: its distance from the spine and its height, for every distance
 * along the paper. Level 1 is the open page, 0 the lowest sheet on the cover.
 */
export function sheet(p, side, level) {
  const { open, breath } = p;
  level = 1 - (1 - level) * p.thick;
  let x = 0, y = open * mix(0.1, 0.55, level);
  const xs = [0], ys = [y];
  for (let n = 1; n <= NODES; n++) {
    const u = (along[n] + along[n - 1]) / 2 / WIDE;
    // The paper swings up out of the spine, over a hill, and down to its edge.
    const hill = 1.2 * Math.exp(-u / 0.06) + 0.33 * Math.exp(-u / 0.2) - 0.16 * smooth(u / 0.6) + 0.012 * breath * (1 - 2.2 * u);
    const flat = 0.5 * Math.exp(-u / 0.05);
    const angle = p.rise((side < 0 ? 0.05 : 0) + 0.2 * u) + open * mix(flat, hill, level);
    const d = along[n] - along[n - 1];
    x += Math.cos(angle) * d;
    y += Math.sin(angle) * d;
    xs.push(x);
    ys.push(y);
  }
  return { side, xs, ys };
}

function between(list, s) {
  // Beyond the edge it goes on as it was.
  if (s > WIDE) return list[NODES] + ((s - WIDE) * (list[NODES] - list[NODES - 1])) / (along[NODES] - along[NODES - 1]);
  const n = clamp(Math.pow(s / WIDE, 1 / 1.6) * NODES, 0, NODES - 1e-6), i = Math.floor(n);
  return mix(list[i], list[i + 1], (s - along[i]) / (along[i + 1] - along[i]));
}
/** A point of a sheet in space: to the right, up, away from the reader. */
export const onSheet = (sheet, s, z) => [sheet.side * between(sheet.xs, s), between(sheet.ys, s), z];
/** The distances along the paper from a to b at which its curve has to be followed. */
export function steps(a, b) {
  return [a, ...along.filter((s) => s > a + 0.02 && s < b - 0.02), b];
}

/** From space to the canvas: the reader looks down from above, at rest from the front. */
export function camera(p, view) {
  const sin = Math.sin(p.tilt), cos = Math.cos(p.tilt), far = 105;
  const unit = view.unit * p.zoom;
  const low = mix(0, -1.3, p.open) + 3.2 * p.rise(0.1);
  const place = ([x, y, z]) => {
    const up = (z - HIGH / 2) * sin + y * cos, away = (z - HIGH / 2) * cos - y * sin;
    const k = (far / (far + away)) * unit;
    return [view.x + x * k, view.y - up * k + low * view.unit];
  };
  return Object.assign(place, { unit, lying: sin });
}
