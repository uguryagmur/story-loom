/** Threads of the people in the loom further down the page; the rows of the cloth take turns. */
export const THREADS = ["#E9C46F", "#EB907B", "#82B4EA", "#C3A0DE", "#6CC9A2", "#A9C86A", "#EE9DBC", "#62C8D2", "#E3A869", "#D98FE0"];
export const WARP = "#EADFC4", PAPER = "#F7F0DF", INK = "#46564D", GOLD = "#B98A35", DEEP = "#071a13";

const parse = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));
/** From one colour to another. */
export function blend(a, b, t) {
  if (t <= 0) return a;
  if (t >= 1) return b;
  const [from, to] = [parse(a), parse(b)];
  return "#" + from.map((v, i) => Math.round(v + (to[i] - v) * t).toString(16).padStart(2, "0")).join("");
}
export const lighter = (color, t) => blend(color, "#FFFFFF", t);
export const darker = (color, t) => blend(color, DEEP, t);
