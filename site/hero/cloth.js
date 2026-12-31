// The threads: the warp from top to bottom, the weft from left to right, over and under each
// other. When the cloth becomes a book, the warp closes to paper and parts the weft into words.
import { ROWS, WIDE, HIGH, STEP, WARPS, clamp, mix, smooth, span, rowAt, pass, onSheet, steps } from "./shape.js";
import { THREADS, WARP, PAPER, INK, GOLD, DEEP, blend, lighter, darker } from "./colors.js";

const WARP_WIDTH = 0.34, WEFT_WIDTH = 0.6, LINE_WIDTH = 0.21;
/** The colours of the three threads in the middle, which stay as ribbons. */
export const RIBBONS = [THREADS[1], THREADS[0], THREADS[2]];
export const isOver = (row, warp) => (row + warp) % 2 !== 0;

/** When the threads at a distance from the spine have become lines, from 0 to 1. */
export const calm = (t, s) => span(t, 4.75 + 0.05 * s, 5.45 + 0.05 * s);
/** The warp closes to paper just before. */
export const closed = (t, s) => span(t, 4.25 + 0.035 * s, 4.85 + 0.035 * s);

// The words of both pages. A gap between two words is where a warp thread lay over the weft.
const random = (() => { let seed = 11; return () => (seed = (seed * 48271) % 2147483647) / 2147483647; })();
const LAST = ROWS - 1, INNER = 1.7, OUTER = WIDE - 1.05, INDENT = 1.4;
// From where to where the lines go that are not full. The left page ends one paragraph and begins
// two, the right one opens a chapter: a title, and some room above and below it.
const LINES = {
  "-1": { 4: [5.6, OUTER], 5: [INNER, OUTER - INDENT], 10: [7.4, OUTER], 11: [INNER, OUTER - INDENT] },
  1: { 0: null, 1: [4.2, 8.2], 2: null, 3: null, 9: [INNER, 5.9], 10: [INNER + INDENT, OUTER], 15: [INNER, 7.6] },
};
export const words = [];
for (let row = 0; row < ROWS; row++) {
  for (const side of [-1, 1]) {
    const line = LINES[side][row] === undefined ? [INNER, OUTER] : LINES[side][row];
    const title = row === 1 && side > 0, last = row === LAST && side > 0;
    const edges = [line?.[0] ?? 0];
    for (let n = 1; line && !title && n < WARPS; n++) {
      const s = n * STEP;
      // Most gaps close again, so that the words are of different lengths.
      const long = s - edges.at(-1);
      if (isOver(row, n) && long > 0.8 && line[1] - s > 0.8 && (long > 2.6 || random() > 0.45)) edges.push(s);
    }
    edges.push(line?.[1] ?? 0);
    for (let i = 0; i + 1 < edges.length; i++) {
      const first = i === 0, end = i === edges.length - 2;
      words.push({
        row, side, title, last, gone: !line,
        a: edges[i], b: edges[i + 1], first, end,
        color: THREADS[(row * 7) % THREADS.length], calmed: title || last || random() > 0.9 ? GOLD : INK,
      });
    }
  }
}
/** Where the pen stops: behind the last word. */
export const END = Math.max(...words.filter((w) => w.last).map((w) => w.b));

function trace(ctx, points) {
  points.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)));
}
function stroke(ctx, lines, color, width, alpha = 1, dx = 0, dy = 0) {
  if (!lines.length || alpha <= 0) return;
  ctx.beginPath();
  for (const line of lines) trace(ctx, dx || dy ? line.map(([x, y]) => [x + dx, y + dy]) : line);
  ctx.globalAlpha = alpha;
  ctx.strokeStyle = color;
  ctx.lineWidth = width;
  ctx.stroke();
  ctx.globalAlpha = 1;
}
/** The four edges of a page. */
export function border({ place }, page) {
  const all = steps(0, WIDE);
  return [...all.map((s) => place(onSheet(page, s, HIGH))), ...all.reverse().map((s) => place(onSheet(page, s, 0)))];
}
/** Yarn: a round thread with light from above on the left, lying down makes it one flat line. */
function yarn(ctx, lines, color, width, round, across, base = lines) {
  const [dx, dy] = across ? [0, 1] : [1, 0];
  stroke(ctx, base, round > 0 ? darker(color, 0.42 * round) : color, width);
  if (round <= 0) return;
  stroke(ctx, lines, color, width * 0.74, round, -dx * width * 0.07, -dy * width * 0.07);
  stroke(ctx, lines, lighter(color, 0.5), width * 0.2, 0.62 * round, -dx * width * 0.2, -dy * width * 0.2);
}

/** Warp thread n at time t: how far it has come down, and how it still trembles. */
function warpLine(scene, n) {
  const { t, place, pages, top, foot } = scene;
  const begun = t - 0.14 - ((n + WARPS) / (2 * WARPS)) * 0.55;
  if (begun <= 0) return null;
  const down = 1 - Math.pow(1 - clamp(begun / 0.32), 3);
  const tremble = 0.34 * Math.exp(-begun * 6) * Math.sin(begun * 46);
  const page = pages[n < 0 ? 0 : 1], s = Math.abs(n) * STEP;
  const end = mix(top, foot, down), count = begun < 1.2 ? 14 : 1, line = [];
  for (let i = 0; i <= count; i++) {
    const point = onSheet(page, s, mix(top, end, i / count));
    point[0] += tremble * Math.sin((Math.PI * i) / count);
    line.push(place(point));
  }
  return line;
}

/** Short pieces lie on top, on a thread that is there already. */
function warp(scene, parts, short = false) {
  const { ctx, place, t, pages } = scene;
  // Threads that close at the same time are drawn in one go.
  const groups = new Map();
  for (let n = -WARPS; n <= WARPS; n++) {
    const s = Math.abs(n) * STEP, line = parts(n);
    if (!line?.length) continue;
    // Where the thread below stays in one piece, the gap closes from both sides.
    const ribbon = Math.abs(n) <= 1, shut = closed(t, s), healed = short ? span(calm(t, s), 0.25, 0.7) : 0;
    if (healed >= 1) continue;
    const key = ribbon ? `r${n}` : (shut > 0 && shut < 1) || healed > 0 ? s : shut;
    if (!groups.has(key)) groups.set(key, { lines: [], healed, shut: ribbon ? 0 : shut, color: ribbon ? RIBBONS[n + 1] : blend(WARP, PAPER, shut) });
    groups.get(key).lines.push(...line);
  }
  ctx.save();
  // As paper they end exactly where the page does.
  if (closed(t, 0) > 0) { ctx.beginPath(); pages.forEach((page) => trace(ctx, border(scene, page))); ctx.clip(); }
  ctx.lineCap = "butt";
  for (const { lines, shut, healed, color } of groups.values()) {
    // The dark edge ends a little earlier, so that no line shows where a piece begins.
    const base = short ? lines.map(([a, b]) => [[mix(a[0], b[0], 0.06), mix(a[1], b[1], 0.06)], [mix(a[0], b[0], 0.94), mix(a[1], b[1], 0.94)]]) : lines;
    yarn(ctx, lines, color, mix(WARP_WIDTH, STEP * 1.04, shut) * (1 - healed) * place.unit, 1 - shut, false, base);
  }
  ctx.restore();
}

/** How a row lies: it comes in loosely below its place and is beaten up to the others. */
function beaten(row, t) {
  const after = pass(row, t) - 0.75;
  return after <= 0 ? -0.5 : -0.5 * Math.exp(-after * 4) * Math.cos(after * 5);
}

/** The thickness on its way from thread to line. */
const wideAt = (w, q) => (w.gone ? 1 - q : 1) * mix(WEFT_WIDTH, w.title ? 0.34 : LINE_WIDTH, q);

/** The part of a word that is there, as a line on the page. */
function wordLine(scene, w, reach) {
  const { t, pages, place } = scene;
  const q = calm(t, (w.a + w.b) / 2);
  const parted = span(q, 0, 0.3), gap = 0.08 + wideAt(w, q) / 2;
  // A thread without words goes back into the spine.
  const back = w.gone ? Math.min(1, q * 1.7) : q;
  let a = w.first ? mix(0, w.a, q) : w.a + gap * parted;
  let b = w.end ? mix(WIDE + 0.5, w.b, back) : w.b - gap * parted;
  if (reach) {
    // The thread comes behind the shuttle, from the side where it started.
    const [low, high] = reach.map((x) => x * w.side).sort((x, y) => x - y);
    a = Math.max(a, low);
    b = Math.min(b, high);
  }
  const ends = w.side < 0 ? scene.left : scene.right;
  if (w.first) ends[w.row] = [a, b];
  else ends[w.row][1] = b;
  if (b - a < 0.01) return null;
  const z = rowAt(w.row) + beaten(w.row, t), page = pages[w.side < 0 ? 0 : 1];
  return { q, points: steps(a, b).map((s) => place(onSheet(page, s, z))) };
}

/** Draws all rows. The shuttle has laid row `now` from its start to `x`. */
export function cloth(scene, now, x) {
  const { ctx, t, place, pages, mouse } = scene;
  const thick = place.unit * mix(1, place.lying, 0.8);
  const paper = closed(t, WIDE) >= 1;
  if (!paper) warp(scene, (n) => { const line = warpLine(scene, n); return line && [line]; });

  const rows = Array.from({ length: ROWS }, () => []);
  for (const w of words) {
    if (w.row > now) continue;
    const start = (w.row % 2 ? 1 : -1) * (WIDE + 0.5);
    const line = wordLine(scene, w, w.row === now ? [start, x] : null);
    if (line) rows[w.row].push({ ...w, ...line });
  }
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  for (const row of rows) {
    if (!row.length) continue;
    const loose = row.filter((w) => w.q <= 0).map((w) => w.points);
    if (loose.length) {
      stroke(ctx, loose, DEEP, thick * WEFT_WIDTH * 1.15, 0.32, 0, thick * 0.1);
      yarn(ctx, loose, row[0].color, thick * WEFT_WIDTH, 1, true);
    }
    for (const w of row) {
      if (w.q <= 0) continue;
      let color = blend(w.color, w.calmed, w.q), wide = wideAt(w, w.q);
      if (mouse?.force > 0.01) {
        const [mx, my] = w.points[w.points.length >> 1];
        const near = mouse.force * smooth(1.25 - Math.hypot(mx - mouse.x, my - mouse.y) / (place.unit * 5.5)) * w.q;
        color = blend(color, darker(w.color, 0.12), near);
        wide += 0.1 * near;
      }
      yarn(ctx, [w.points], color, thick * wide, 1 - w.q, true);
    }
  }
  if (span(calm(t, WIDE), 0.25, 0.7) >= 1) return;

  // Every other crossing the warp lies on top, with a soft shadow on the weft beside it.
  const over = (n) => {
    const s = Math.abs(n) * STEP, page = pages[n < 0 ? 0 : 1], parts = [];
    if (paper && Math.abs(n) <= 1) return parts;
    for (let row = 0; row <= Math.min(now, LAST); row++) {
      if (!isOver(row, Math.abs(n))) continue;
      if (row === now && (row % 2 ? n * STEP < x : n * STEP > x)) continue;
      // Where a thread has drawn back already there is nothing to lie over.
      const [from, to] = (n < 0 ? scene.left : scene.right)[row];
      if (calm(t, 0) > 0 && (s < from - 0.35 || s > to - 0.35)) continue;
      const z = rowAt(row) + beaten(row, t);
      parts.push([place(onSheet(page, s, z + 0.5)), place(onSheet(page, s, z - 0.5))]);
    }
    return parts;
  };
  const shadows = [];
  for (let n = -WARPS; n <= WARPS; n++) if (closed(t, Math.abs(n) * STEP) < 0.6) shadows.push(...over(n));
  ctx.lineCap = "butt";
  stroke(ctx, shadows, DEEP, WARP_WIDTH * place.unit * 1.7, 0.3, place.unit * 0.05);
  warp(scene, over, true);
}

/** The warp threads that lie over the shuttle in this row, between two places. */
export function shed(scene, row, from, to) {
  const near = (n) => {
    if (!isOver(row, Math.abs(n)) || n * STEP < from || n * STEP > to) return null;
    const page = scene.pages[n < 0 ? 0 : 1], z = rowAt(row);
    return [[scene.place(onSheet(page, Math.abs(n) * STEP, z + 0.5)), scene.place(onSheet(page, Math.abs(n) * STEP, Math.max(scene.foot, z - 1.9)))]];
  };
  warp(scene, near, true);
}
