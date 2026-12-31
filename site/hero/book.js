// The body of the book: the rods of the loom, which become the golden cover, the pages below and
// the paper itself.
import { WIDE, HIGH, clamp, mix, span, sheet, onSheet, steps } from "./shape.js";
import { PAPER, DEEP, blend } from "./colors.js";
import { RIBBONS, border, closed } from "./cloth.js";

const EDGE = 0.55, SHEETS = 9;

function outline(ctx, points) {
  ctx.beginPath();
  points.forEach(([x, y], i) => (i ? ctx.lineTo(x, y) : ctx.moveTo(x, y)));
  ctx.closePath();
}
function gradient(ctx, from, to, stops) {
  const g = ctx.createLinearGradient(...from, ...to);
  for (const [at, color] of stops) g.addColorStop(clamp(at), color);
  return g;
}

/** Both pages as one line at a height of the page, from edge to edge or a little further. */
function across(scene, sheets, z, out = 0) {
  const points = [];
  for (const [i, page] of sheets.entries()) {
    const half = steps(0, WIDE + out).map((s) => scene.place(onSheet(page, s, z)));
    points.push(...(i ? half : half.reverse()));
  }
  return points;
}

export function shadow({ ctx, pose, view, place }) {
  if (pose.open <= 0) return;
  const [x, y] = place([0, 0, HIGH * 0.36]), r = place.unit * 13.8;
  ctx.save();
  ctx.translate(x, y);
  ctx.scale(1, 0.62);
  const g = ctx.createRadialGradient(0, 0, 0, 0, 0, r);
  for (const [at, alpha] of [[0, 0.75], [0.55, 0.62], [0.8, 0.22], [1, 0]]) g.addColorStop(at, `rgba(4, 16, 11, ${alpha * pose.open})`);
  ctx.fillStyle = g;
  ctx.fillRect(-r, -r, 2 * r, 2 * r);
  ctx.restore();
}

const GOLD = [[0, "#F3D98B"], [0.3, "#DDB454"], [0.5, "#A97B22"], [0.7, "#E0B95C"], [1, "#BE9134"]];

/** Two golden rods hold the warp. They come down to the edges of the page and become the cover. */
export function cover(scene) {
  const { ctx, t, place, pose, top, foot } = scene;
  const boards = [-1, 1].map((side) => {
    const board = sheet(pose, side, 0);
    return { ...board, ys: board.ys.map((y) => y - 0.12 * pose.thick) };
  });
  const out = EDGE * pose.thick, beyond = mix(1.1, 0, pose.open) + out;
  let far = across(scene, boards, top + out, beyond), near = across(scene, boards, foot - out, beyond);
  const gold = gradient(ctx, [near[0][0], 0], [near.at(-1)[0], 0], GOLD);
  ctx.lineCap = ctx.lineJoin = "round";
  const wide = place.unit * 0.34;
  if (pose.thick > 0) {
    outline(ctx, [...far, ...near.slice().reverse()]);
    ctx.fillStyle = ctx.strokeStyle = gold;
    ctx.fill();
    ctx.lineWidth = wide * 0.86;
    ctx.stroke();
  }
  if (t < 0.4) {
    // They grow from the left, and the warp follows.
    const grown = mix(near[0][0], near.at(-1)[0], span(t, -0.1, 0.4));
    [far, near] = [far, near].map((line) => [line[0], [grown, line[0][1]]]);
  }
  for (const [line, thin] of [[far, 0.7], [near, 0]]) {
    const w = wide * (1 - thin * pose.thick);
    for (const [color, width, dy, alpha] of [["#77551A", 1, 0.22, 1], [gold, 0.86, 0, 1], ["#FDF0C4", 0.18, -0.24, 0.75]]) {
      ctx.beginPath();
      line.forEach(([x, y], i) => (i ? ctx.lineTo(x, y + dy * w) : ctx.moveTo(x, y + dy * w)));
      ctx.globalAlpha = alpha;
      ctx.strokeStyle = color;
      ctx.lineWidth = width * w;
      ctx.stroke();
    }
  }
  ctx.globalAlpha = 1;
}

/** The sheets below the open pages, seen at the foot and at both sides. */
export function stack({ ctx, pose, place }) {
  if (pose.thick <= 0) return;
  const scene = { place };
  for (let n = 0; n < SHEETS; n++) {
    const sheets = [-1, 1].map((side) => sheet(pose, side, n / SHEETS));
    outline(ctx, [...across(scene, sheets, HIGH), ...across(scene, sheets, 0).reverse()]);
    ctx.fillStyle = blend("#CDBB92", "#EFE4C9", n / SHEETS);
    ctx.fill();
    ctx.strokeStyle = "#A8925F";
    ctx.lineWidth = place.unit * 0.045;
    ctx.stroke();
  }
}

/** The paper of the two open pages; it closes from the spine to the edges. */
export function paper(scene) {
  const { ctx, t, place, pages } = scene;
  for (const page of pages) {
    const shut = [0, 0.25, 0.5, 0.75, 1].map((u) => [u, closed(t - 0.05, u * WIDE)]);
    if (shut[0][1] <= 0) continue;
    const from = place(onSheet(page, 0, 0)), to = place(onSheet(page, WIDE, 0));
    outline(ctx, border(scene, page));
    ctx.fillStyle = shut.every(([, v]) => v >= 1) ? PAPER : gradient(ctx, [from[0], 0], [to[0], 0], shut.map(([u, v]) => [u, `rgba(247, 240, 223, ${v})`]));
    ctx.fill();
  }
}

/** Light from above on the left: what turns away from it lies in the shade. */
export function shade(scene) {
  const { ctx, place, pages, pose } = scene;
  if (pose.tilt >= Math.PI / 2) return;
  // Only on the threads, not on what is seen between them.
  ctx.globalCompositeOperation = "source-atop";
  for (const page of pages) {
    const stops = [], end = page.xs.at(-1);
    let last = 0;
    for (let n = 0; n < page.xs.length - 1; n++) {
      const angle = Math.atan2(page.ys[n + 1] - page.ys[n], page.xs[n + 1] - page.xs[n]);
      const light = Math.cos(angle) * 0.93 + page.side * Math.sin(angle) * 0.37;
      const deep = 0.34 * pose.open * Math.exp(-page.xs[n] / 0.55);
      last = Math.max(last, page.xs[n] / end);
      stops.push([last, `rgba(74, 52, 18, ${clamp((0.985 - light) * 0.62 + deep, 0, 0.72).toFixed(3)})`]);
    }
    const middle = place([0, 0, HIGH / 2])[0], edge = place(onSheet(page, WIDE, HIGH / 2))[0];
    outline(ctx, border(scene, page));
    ctx.fillStyle = gradient(ctx, [middle, 0], [edge, 0], stops);
    ctx.fill();
  }
  ctx.globalCompositeOperation = "source-over";
}

/** The three threads of the middle stay in the book and hang out at its foot. */
export function ribbons(scene) {
  const { ctx, t, place, pages, pose } = scene;
  const out = span(t, 4.3, 5.8);
  if (out <= 0) return;
  const unit = place.unit, sway = pose.breath;
  ctx.lineCap = "round";
  RIBBONS.forEach((color, i) => {
    const s = 0.62 * (i - 1), page = pages[s < 0 ? 0 : 1];
    // From their place in the cloth into the fold, side by side.
    const at = (z) => { const [x, y] = onSheet(page, Math.abs(s), z); return place([mix(x, 0.27 * (i - 1), out), mix(y, page.ys[0] + 0.1, out), z]); };
    const start = at(HIGH), [x, y] = at(0);
    const long = out * [2.9, 3.6, 2.3][i] * unit, aside = ([-1.5, 0.35, 1.3][i] + 0.14 * sway) * unit * out;
    const line = (dx) => {
      ctx.beginPath();
      ctx.moveTo(start[0] + dx, start[1]);
      ctx.lineTo(x + dx, y);
      ctx.bezierCurveTo(x + dx, y + long * 0.45, x + aside * 1.6 + dx, y + long * 0.4, x + aside + dx, y + long);
      ctx.stroke();
    };
    for (const [c, width, alpha, dx] of [[DEEP, 0.42, 0.22, 0.06], [blend(color, DEEP, 0.4), 0.3, 1, 0], [color, 0.22, 1, -0.02], ["#FFFFFF", 0.07, 0.4, -0.07]]) {
      ctx.strokeStyle = c;
      ctx.lineWidth = width * unit;
      ctx.globalAlpha = alpha * clamp(out * 4);
      line(dx * unit);
    }
  });
  ctx.globalAlpha = 1;
}
