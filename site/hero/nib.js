// The shuttle of this loom is the nib of the logo. It ends as a pen above the last line.
import { ROWS, WIDE, clamp, mix, smooth, span, rowAt, pass, woven, onSheet } from "./shape.js";
import { END } from "./cloth.js";

const LONG = 4.3, FAR = WIDE + 2.4;

/** The row the shuttle is in, and where: x, height, and the way it points (0 is to the right). */
export function flight(t) {
  let row = 0;
  while (row < ROWS - 1 && pass(row, t) >= 1) row++;
  const p = clamp(pass(row, t), -1, 1), way = row % 2 ? -1 : 1;
  const x = way * FAR * (p < 0 ? -1 + p * 0.5 : -Math.cos(Math.PI * p) * mix(1, 0.94, Math.sin(Math.PI * p)));
  // At the end of a row it turns round and sinks to the next one.
  const before = row && p < 0.2 ? smooth((p + 0.2) / 0.4) : 1;
  const after = row < ROWS - 1 && p > 0.8 ? smooth((p - 0.8) / 0.4) : 0;
  const turn = row - 1 + before + after;
  return { row, x, z: rowAt(turn), angle: turn * Math.PI, back: x - way * LONG * 0.42 };
}

/** The place of the nib at any time: in flight, on its way, and as a pen. */
export function nibAt(scene) {
  const { t, place, pages, pose, view } = scene;
  const fly = flight(t), from = place([fly.x, 0, fly.z]);
  const down = place(onSheet(pages[1], END + 0.45, rowAt(ROWS - 1)));
  const go = span(t, woven - 0.02, 5.7);
  // As a pen it is held by its tip: a little above the paper, leaning like a hand would.
  const lean = 0.42, size = mix(1, 1.45, go), half = (LONG * size * view.unit) / 2;
  const bob = 0.5 + 0.16 * pose.breath + 1.6 * (1 - span(t, 5.4, 6.3));
  const pen = [down[0] + Math.sin(lean) * half + bob * 0.3 * view.unit, down[1] - Math.cos(lean) * half - bob * view.unit];
  const arc = Math.sin(Math.PI * go);
  return {
    x: mix(from[0], pen[0], go) + arc * 2.5 * view.unit, y: mix(from[1], pen[1], go) - arc * 7 * view.unit,
    angle: mix(((fly.angle + Math.PI) % (2 * Math.PI)) - Math.PI, Math.PI / 2 + lean, go), size, down, near: span(t, 5.3, 6.3),
  };
}

export function nib({ ctx, view, t }, at) {
  const seen = span(t, 0.35, 0.7);
  if (seen <= 0) return;
  if (at.near > 0) {
    ctx.save();
    ctx.translate(at.down[0] + view.unit * 0.5, at.down[1]);
    ctx.scale(1, 0.35);
    const g = ctx.createRadialGradient(0, 0, 0, 0, 0, view.unit * 1.7);
    g.addColorStop(0, `rgba(60, 42, 12, ${0.4 * at.near})`);
    g.addColorStop(1, "rgba(60, 42, 12, 0)");
    ctx.fillStyle = g;
    ctx.fillRect(-view.unit * 2, -view.unit * 2, view.unit * 4, view.unit * 4);
    ctx.restore();
  }
  const long = LONG * at.size * view.unit, k = long / 286;
  ctx.save();
  ctx.translate(at.x, at.y);
  // The drawing of the logo points down; here an angle of 0 points to the right.
  ctx.rotate(at.angle - Math.PI / 2);
  ctx.scale(k, k);
  ctx.globalAlpha = seen;
  const shape = (dx, dy) => {
    ctx.beginPath();
    ctx.moveTo(dx, -143 + dy);
    ctx.bezierCurveTo(78 + dx, -86 + dy, 78 + dx, 34 + dy, dx, 143 + dy);
    ctx.bezierCurveTo(-78 + dx, 34 + dy, -78 + dx, -86 + dy, dx, -143 + dy);
    ctx.closePath();
  };
  shape(0, 0);
  const g = ctx.createLinearGradient(-60, -120, 60, 120);
  for (const [stop, color] of [[0, "#F8E3A2"], [0.5, "#DDB252"], [1, "#A97B22"]]) g.addColorStop(stop, color);
  ctx.fillStyle = g;
  ctx.fill();
  ctx.strokeStyle = "#8A6219";
  ctx.lineWidth = 3;
  ctx.stroke();
  // The hole and the slit.
  ctx.fillStyle = "#1B2C20";
  ctx.beginPath();
  ctx.arc(0, -20, 18, 0, 7);
  ctx.moveTo(-4.5, -9);
  ctx.lineTo(4.5, -9);
  ctx.lineTo(1.5, 122);
  ctx.lineTo(-1.5, 122);
  ctx.fill();
  ctx.restore();
}
