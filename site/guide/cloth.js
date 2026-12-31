// The small cloth beside the lessons: warp threads, and a weft thread for each lesson.
import { shape } from "./draw.js";
import { NIGHT } from "./story.js";

const HUES = Object.values(NIGHT);
export const hue = (i) => HUES[(i * 5) % HUES.length];
const WARP = 15, WIDE = 150, STEP = 7;

export function cloth(names) {
  const x = (i) => 7 + (i * (WIDE - 14)) / (WARP - 1), high = names.length * STEP + 14;
  const e = shape("svg", { viewBox: `0 0 ${WIDE} ${high}`, "aria-hidden": "true" });
  for (let i = 0; i < WARP; i++) e.append(shape("path.warp", { d: `M${x(i)} 0V${high}` }));
  const rows = names.map((name, r) => {
    const y = 7 + (r + 0.5) * STEP;
    const row = shape("g.weft", { style: { "transform-origin": r % 2 ? "100% 0" : "0 0" } },
      shape("path", { d: `M1 ${y}H${WIDE - 1}`, stroke: hue(r) }));
    // Every second warp thread goes over it.
    for (let i = r % 2; i < WARP; i += 2) row.append(shape("path.warp", { d: `M${x(i)} ${y - 3.5}v7` }));
    e.append(row);
    return row;
  });
  return {
    e,
    color: (name) => hue(names.indexOf(name)),
    weave: (woven) => rows.forEach((row, i) => row.classList.toggle("in", woven.has(names[i]))),
  };
}
