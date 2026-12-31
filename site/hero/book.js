// What the threads are, where they come from, and the sheets of the book on which they come to rest.
// One unit is the width of a page. The fold is at 0, x goes to the right, y up, z to the reader.
import { EDGE, GOLD, INK, PAPER, THREADS, parts } from "./colors.js";

/** The seconds until the last thread lies in its place. */
export const REST = 7.2;
/** What the threads of a group become; the shaders know the same numbers. */
export const KIND = { page: 0, foot: 1, writing: 2, shadow: 3 };
const LEAVES = 24, LINES = 14, BOARD = 7, HALF_HEIGHT = 0.68;

// A sheet seen from its foot: a curve that leaves the fold, bends twice and ends at the edge.
const TOP = [[0.03, 0.30], [0.42, 0.33], [1.0, 0.13]];
const LOWEST = [[0.03, 0.03], [0.35, 0.045], [1.03, 0.02]];
const COVER = [[0.05, -0.01], [0.4, -0.012], [1.09, 0]];

const mix = (a, b, t) => a + (b - a) * t;

/** The curves of all sheets at a moment: the book breathes. */
export function sheets(clock) {
  const breath = Math.sin(clock * 0.8) * 0.009;
  const top = TOP.map(([x, y], i) => [x, y + breath * (i ? 1 : 0.4)]);
  const list = { top, cover: COVER };
  for (let i = 0; i < LEAVES; i++) {
    const t = i / (LEAVES - 1);
    list["leaf" + i] = LOWEST.map(([x, y], k) => [mix(x, top[k][0], t), mix(y, top[k][1], t) - 0.004]);
  }
  for (let i = 0; i < BOARD; i++) list["board" + i] = COVER.map(([x, y]) => [x, y - 0.006 * (i + 1)]);
  for (const name in list) list[name] = new Float32Array(list[name].flat());
  return list;
}

/** Groups of threads, in the order in which they are drawn. Eight numbers for each thread. */
export function threads() {
  // The same chance every time, so that the still picture shows the same book.
  let last = 7;
  const chance = () => (last = (last * 16807) % 2147483647) / 2147483647;
  const groups = [];
  const add = (sheet, side, count, look) => {
    const { kind = KIND.page, from, spread, stay = 0, gold, row, loose = 0.3 } = look;
    const data = new Float32Array(count * 8), shift = chance();
    for (let i = 0; i < count; i++) {
      // By the golden ratio, so that the first threads of a group alone fill the sheet evenly, too.
      const at = row ? row(i) : (i * 0.618034 + shift) % 1;
      const current = Math.floor((at * 0.86 + chance() * 0.14) * 8.99);
      // Every current has its colour, and a few threads of the next.
      const tone = (current * 3 + (side > 0 ? 2 : 6) + (chance() < 0.22 ? 3 : 0)) % THREADS.length;
      const color = parts(chance() < gold ? GOLD : THREADS[tone]);
      const stays = at < 0.55 && chance() < stay;
      data.set([at, chance(), side > 0 ? current : 9 + current, stays ? 1 : 0, ...color, from + spread * mix(at, chance(), loose)], i * 8);
    }
    groups.push({ sheet, side, data, count, kind, points: 64, high: HALF_HEIGHT, ...look, color: parts(look.color) });
  };
  for (const side of [-1, 1]) {
    add("cover", side, 320, { from: -1.9, spread: 1.0, loose: 0.16, gold: 0.75, color: GOLD, high: 0.75, thick: 0.0045, drain: 1, points: 100, fewer: true });
    for (let i = 0; i < BOARD; i++) {
      add("board" + i, side, 2, { kind: KIND.foot, points: 240, from: -1.0, spread: 0.5, gold: 1, color: GOLD, high: 0.75, thick: 0.0042, drain: 1, row: () => 1 - i / BOARD });
    }
    for (let i = 0; i < LEAVES; i++) {
      add("leaf" + i, side, 2, { kind: KIND.foot, points: 240, from: -1.6 + i * 0.07, spread: 1.2, gold: 0.3, color: EDGE, thick: 0.0056, drain: 0.9, row: () => i / (LEAVES - 1) });
    }
    add("top", side, 900, { from: -2.9, spread: 3.1, stay: 0.5, gold: 0.24, color: PAPER, thick: 0.0019, drain: 0.82, fewer: true });
    add("top", side, LINES, { kind: KIND.writing, from: 0.8, spread: 1.3, gold: 0.5, color: INK, thick: 0, drain: 1, points: 700, row: (i) => 0.1 + i * 0.062 });
  }
  // Last the shadows that the threads in the air throw on the pages.
  for (const pages of groups.filter((g) => g.sheet === "top" && g.kind === KIND.page)) groups.push({ ...pages, kind: KIND.shadow, points: 40 });
  return groups;
}

/** The 18 currents: where they come from, and over what they sweep into the fold. `left` and `right` are the edges of the screen. */
export function currents(left, right) {
  const from = [], over = [], down = [];
  for (let i = 0; i < 18; i++) {
    // Those from the left become the right page and the other way round: they cross in the fold.
    const edge = i < 9 ? left : right, side = Math.sign(edge), k = (i % 9) / 8;
    // With little room beside the book the threads rise like wings, with much room they come from afar.
    const afar = Math.min(1, Math.max(0, (Math.abs(edge) - 1.6) / 1.4));
    from.push(edge * 1.15 + side * 0.7, mix(mix(2.3, 0.2, k), mix(1.0, -1.3, k), afar), mix(-0.8, 0.5, k));
    over.push(edge * mix(0.95, 0.6, afar), mix(mix(2.5, 1.3, k), mix(1.4, 0.1, k), afar), mix(-0.3, 0.5, k));
    down.push(side * mix(0.42, 0.68, k), mix(1.85, 1.15, k), mix(-0.5, 0.6, k));
  }
  return { from: new Float32Array(from), over: new Float32Array(over), down: new Float32Array(down) };
}
