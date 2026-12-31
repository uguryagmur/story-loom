// The map: places get a pin, and somebody's way through the story is drawn between them.
import { appWindow, el, face, icon, shape, tool } from "../draw.js";
import { drag, within } from "../play.js";
import { COLORS, PEOPLE, PLACES, SCENES } from "../story.js";

const WIDE = 640, HIGH = 420;
const COASTS = [
  [[92, 92], [150, 58], [214, 84], [262, 74], [330, 104], [372, 160], [352, 218], [300, 236], [268, 290], [206, 300], [170, 262], [112, 254], [70, 196], [84, 142]],
  [[430, 62], [486, 40], [548, 62], [570, 108], [528, 142], [470, 132], [424, 106]],
  [[520, 300], [556, 284], [584, 306], [572, 340], [534, 344], [512, 324]],
  [[388, 330], [410, 322], [420, 340], [402, 352], [386, 346]],
];
const SPOTS = { l: [118, 130], k: [212, 266], a: [286, 158], h: [500, 92], d: [380, 256], o: [446, 196], i: [546, 314] };
const PEAKS = [[160, 112], [182, 124], [206, 108], [500, 60]], TREES = [[270, 200], [284, 208], [256, 210], [300, 196], [130, 210], [144, 218], [118, 220], [540, 118]];
const JOURNEYS = ["c", "r", "a"];

/** A closed line that bends softly through its points. */
function coast(points) {
  const n = points.length, p = (i) => points[(i + n) % n];
  let d = `M${p(0)}`;
  for (let i = 0; i < n; i++) {
    const [a, b, c, e] = [p(i - 1), p(i), p(i + 1), p(i + 2)];
    d += `C${b[0] + (c[0] - a[0]) / 6} ${b[1] + (c[1] - a[1]) / 6} ${c[0] - (e[0] - b[0]) / 6} ${c[1] - (e[1] - b[1]) / 6} ${c}`;
  }
  return `${d}Z`;
}

export function map({ stage, play, hand, done }) {
  const { app, view } = appWindow("Map");
  const lands = COASTS.map(coast).join("");
  const svg = shape("svg", { viewBox: `0 0 ${WIDE} ${HIGH}`, preserveAspectRatio: "xMidYMid slice", role: "img", "aria-label": "The father’s chart" },
    shape("rect.sea", { width: WIDE, height: HIGH }), ...[26, 17, 9].map((w) => shape("path.shore", { d: lands, "stroke-width": w })), shape("path.land", { d: lands }));
  for (const [x, y] of PEAKS) svg.append(shape("path.peak", { d: `M${x - 13} ${y + 10}L${x} ${y - 10}L${x + 13} ${y + 10}M${x} ${y - 10}l3 8-3 5` }));
  for (const [x, y] of TREES) svg.append(shape("path.tree", { d: `M${x} ${y + 7}v-5m-5-1a5.5 5.5 0 1 1 10 0z` }));
  for (const [x, y] of [[60, 330], [330, 40], [610, 200], [420, 390], [180, 350]]) svg.append(shape("path.wave", { d: `M${x - 14} ${y}q3.5-5 7 0t7 0 7 0 7 0` }));
  svg.append(shape("g.rose", { transform: "translate(82 352)" }, shape("circle", { r: 30 }), shape("path", { d: "M0-40L6-6 40 0 6 6 0 40-6 6-40 0-6-6z" }), shape("path.half", { d: "M0-40V0L6-6zM40 0H0l6 6zM0 40V0l-6 6zM-40 0H0l-6-6z" })));
  const way = shape("path.way", { pathLength: 1 }), sail = shape("g.sail", {}, shape("path", { d: "M-13 3h26l-5 8H-8zM-1 1V-19L-12 1zM2 1V-15L11 1z" }));
  svg.append(way, sail);
  const pins = {}, waiting = {}, spots = structuredClone(SPOTS);
  let who = null, moving = null;
  const said = el("p.unseen", { "aria-live": "polite" });
  const side = el("div.side", {}, el("h5", "Not on the map yet"), ...["i", "o"].map((k) => {
    const b = el("button.place", { style: { "--thread": PLACES[k][1] }, keydown: (e) => steer(e, k), click: (e) => e.detail === 0 && take(k) }, icon("landmark"), PLACES[k][0]);
    drag(b, stage, {
      start: () => b.classList.add("held"),
      move: (x, y, dx, dy) => (b.style.transform = `translate(${dx}px, ${dy}px)`),
      end: (x, y, gone) => {
        b.classList.remove("held");
        b.style.transform = "";
        if (!gone && within(stage, frame, x, y)) land(k, toMap(x, y));
      },
      tap: () => take(k),
    });
    return (waiting[k] = b);
  }), el("h5", "Journeys"), ...JOURNEYS.map((k) => el("button.journey", { style: { "--thread": COLORS[k] }, "aria-pressed": "false", click: (e) => follow(k, e.currentTarget) }, face(k), PEOPLE[k][0])));
  const start = tool("play", "Play", () => travel(5200), ".gold"), name = el("b", "The whole story");
  const frame = el("div.chart", { click: (e) => {
    if (!moving) return;
    const box = stage.getBoundingClientRect();
    land(moving, toMap(e.clientX - box.left, e.clientY - box.top));
  } }, svg);
  view.append(side, frame, el("div.player", {}, start, name), said);
  for (const k of ["l", "k", "a", "h", "d"]) pin(k, false);

  function toMap(x, y) {
    const box = stage.getBoundingClientRect(), p = new DOMPoint(x + box.left, y + box.top).matrixTransform(svg.getScreenCTM().inverse());
    return [Math.min(Math.max(p.x, 24), WIDE - 24), Math.min(Math.max(p.y, 30), HIGH - 24)];
  }
  function pin(k, lands) {
    const inner = shape("g", {}, shape("circle", { r: 13 }), shape("circle.dot", { r: 4 }), shape("text", k === "d" ? { x: 20, y: 5, class: "right" } : { y: 30 }, PLACES[k][0]));
    pins[k] = svg.appendChild(shape(lands ? "g.pin.lands" : "g.pin", { fill: PLACES[k][1], transform: `translate(${spots[k]})` }, shape("circle.ring", { r: 13 }), inner));
  }
  /** Puts a place on the map; the journey bends towards it. */
  async function land(k, at) {
    if (pins[k]) return;
    moving = null;
    stop();
    spots[k] = at;
    pin(k, true);
    waiting[k].classList.add("set");
    waiting[k].classList.remove("chosen");
    waiting[k].disabled = true;
    if (!waiting.i.disabled || !waiting.o.disabled) side.firstChild.textContent = "Not on the map yet";
    else side.firstChild.textContent = "Everything has its spot";
    said.textContent = `${PLACES[k][0]} is on the map.`;
    await play.wait(500);
    if (who) await travel(2600);
    if (k === "i") done();
  }
  /** With the keyboard: the pin hangs over the map until Enter sets it down. */
  let ghost = null;
  function take(k) {
    if (pins[k]) return;
    stop();
    moving = k;
    waiting[k].classList.add("chosen");
    spots[k] = [470, 300];
    ghost = svg.appendChild(shape("g.pin.ghost", { fill: PLACES[k][1], transform: `translate(${spots[k]})` }, shape("circle", { r: 13 }), shape("circle.dot", { r: 4 })));
    said.textContent = "Move the pin with the arrow keys and press Enter, or click the map.";
  }
  function stop() {
    ghost?.remove();
    ghost = null;
    for (const b of Object.values(waiting)) b.classList.remove("chosen");
  }
  function steer(e, k) {
    if (moving !== k) return;
    const by = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key];
    if (e.key === "Escape") stop(), (moving = null);
    else if (e.key === "Enter") land(k, spots[k]);
    else if (by) {
      spots[k] = spots[k].map((v, i) => Math.min(Math.max(v + by[i] * 14, 24), [WIDE, HIGH][i] - 24));
      ghost.setAttribute("transform", `translate(${spots[k]})`);
    } else return;
    e.preventDefault();
  }
  function stops() {
    const at = SCENES.slice(0, 27).filter((s) => s.who.includes(who) && pins[s.place]).map((s) => s.place);
    return at.filter((p, i) => p !== at[i - 1]);
  }
  function draw() {
    let d = "", last = null;
    stops().forEach((p, i) => {
      const [x, y] = spots[p];
      if (!last) d = `M${x} ${y}`;
      else {
        const [a, b] = last, side = i % 2 ? 0.16 : -0.16;
        d += `Q${(a + x) / 2 - (y - b) * side} ${(b + y) / 2 + (x - a) * side} ${x} ${y}`;
      }
      last = [x, y];
    });
    way.setAttribute("d", d);
    way.setAttribute("stroke", COLORS[who]);
  }
  function follow(k, b) {
    who = k;
    for (const j of side.querySelectorAll(".journey")) j.setAttribute("aria-pressed", j === b);
    name.textContent = PEOPLE[k][0];
    return travel(2300);
  }
  let trip = 0;
  /** Draws the way, with the boat at its end. */
  async function travel(ms) {
    if (!who) who = "c", side.querySelector(".journey").setAttribute("aria-pressed", "true"), (name.textContent = PEOPLE.c[0]);
    draw();
    const mine = ++trip, far = way.getTotalLength(), list = stops();
    if (!far) return;
    sail.classList.add("on");
    await play.run(ms, (t) => {
      if (mine !== trip) return;
      const p = way.getPointAtLength(far * t);
      way.style.strokeDashoffset = 1 - t;
      sail.setAttribute("transform", `translate(${p.x.toFixed(1)} ${(p.y - 4).toFixed(1)})`);
      for (const k of list) if (Math.hypot(spots[k][0] - p.x, spots[k][1] - p.y) < 12) pins[k].classList.add("met");
    }, (t) => t * t * (3 - 2 * t));
  }
  return {
    app,
    first: () => waiting.i,
    ready: () => {
      follow("c", side.querySelector(".journey"));
    },
    steps: [
      async () => {
        const p = new DOMPoint(...SPOTS.o).matrixTransform(svg.getScreenCTM()), box = stage.getBoundingClientRect();
        await hand.drag(waiting.o, [p.x - box.left, p.y - box.top]);
        await play.wait(500);
      },
      async () => {
        await hand.click(side.querySelector(".journey"));
        await play.wait(2300);
      },
      async () => {
        await hand.click(start);
        hand.show(false);
        await play.wait(5200);
      },
    ],
  };
}
