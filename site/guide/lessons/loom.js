// The loom: the whole series on one line, with layers, one person to follow, and a zoom.
import { appWindow, el, shape, tool } from "../draw.js";
import { NIGHT, PEOPLE, PLACES, PLOTLINES, SCENES, VOLUMES } from "../story.js";

const ORDER = "whtcradngmvo".split("").filter((k) => PEOPLE[k]);
const NOTES = [[1, 32, "Ruth lies"], [36, 47, "Thomas is alive"], [49, 54, "Told backwards?"]];
const LINKS = [[0, 19], [4, 33], [10, 44], [30, 42], [41, 54]];
const NEAR = 7;

export function loom({ play, hand, narrow, done }) {
  const { app, view } = appWindow("Loom");
  app.classList.add("night");
  const layers = [
    { name: "Notes", high: 24, paint: notes }, { name: "Plotlines", high: 62, paint: plotlines }, { name: "Characters", on: true, paint: characters },
    { name: "Places", high: 20, paint: places }, { name: "Cause and effect", high: 44, paint: links }, { name: "Rhythm", high: 38, paint: rhythm, on: true },
  ];
  for (const l of layers) l.part = l.on ? 1 : 0;
  // A scene's place on the line, with some air between the books.
  const u = SCENES.map((_, i) => i + VOLUMES.filter((v) => v.from && v.from <= i).length * 1.4), end = u.at(-1);
  let from = -1, to = end + 1, who = null, wide = 0, high = 0, touching = new Map();
  const x = (i) => ((u[i] - from) / (to - from)) * wide;
  const step = () => wide / (to - from);
  const svg = shape("svg", { role: "img", "aria-label": "The threads of the characters through three books" });
  const card = el("div.scene-card");
  const frame = el("div.frame", { tabindex: "0", role: "group", "aria-label": "The loom. Plus and minus zoom, the arrows move along the story.", keydown: steer }, svg, card);
  const switches = layers.map((l) => el("button", { click: () => flip(l), "aria-pressed": Boolean(l.on) }, l.name));
  const names = Object.keys(PEOPLE).map((k) => el("button", { style: { "--thread": NIGHT[k] }, click: () => follow(who === k ? null : k), "aria-pressed": "false" }, PEOPLE[k][0]));
  const nearer = tool("plus", "Zoom in", () => zoom(0.4)), farther = tool("minus", "Zoom out", () => zoom(2.5));
  view.append(el("div.layers", { role: "group", "aria-label": "Layers" }, ...switches), el("div.zoom", {}, farther, nearer), frame,
    el("div.names", { role: "group", "aria-label": "Characters" }, ...names));

  // Everything is made once; `paint` only moves it.
  const axis = VOLUMES.map((v) => svg.appendChild(shape("g.book", {}, shape("path"), shape("text", {}, v.name))));
  const titles = SCENES.map((s) => svg.appendChild(shape("text.title", {}, s.title)));
  for (const l of layers) {
    l.g = svg.appendChild(shape("g"));
    l.parts = {};
  }
  /** The part of a layer with this name, made when it is needed first. */
  const part = (l, key, make) => (l.parts[key] ??= l.g.appendChild(make()));
  const sets = (e, attributes) => { for (const [k, v] of Object.entries(attributes)) e.setAttribute(k, typeof v === "number" ? v.toFixed(1) : v); };
  const has = (i) => (!who || SCENES[i].who.includes(who) ? "" : "dim");

  function paint() {
    let y = 26;
    const rest = high - y - 6 - layers.reduce((sum, l) => sum + (l.high || 0) * l.part, 0);
    axis.forEach((g, n) => {
      const at = x(VOLUMES[n].from) - step() * 1.1;
      sets(g.firstChild, { d: n ? `M${at} 4V${high}` : "" });
      sets(g.lastChild, { x: Math.max(8, at + 9), y: 17 });
      g.classList.toggle("off", at > wide || (VOLUMES[n + 1] ? x(VOLUMES[n + 1].from) : wide + 200) < 130);
    });
    for (const l of layers) {
      const h = l.high || rest;
      l.g.setAttribute("opacity", l.part);
      l.g.setAttribute("transform", `translate(0 ${y})`);
      if (l.part) l.paint(l, h);
      if (l.name === "Characters") title(y, h);
      y += h * l.part;
    }
  }
  function title(y, h) {
    const near = Math.min(1, Math.max(0, (step() - 60) / 50));
    titles.forEach((t, i) => {
      sets(t, { x: x(i), y: y + h - 6, opacity: near * (has(i) ? 0.3 : 1) });
    });
  }
  function characters(l, h) {
    const row = (h - 26) / ORDER.length, home = (k) => 12 + ORDER.indexOf(k) * row;
    const heights = SCENES.map((s) => {
      const group = [...s.who].sort((a, b) => home(a) - home(b)), near = Math.min(NEAR, row * 0.62);
      const mean = group.reduce((sum, k) => sum + home(k), 0) / group.length;
      return Object.fromEntries(group.map((k, n) => [k, mean + (n - (group.length - 1) / 2) * near]));
    });
    for (const k of ORDER) {
      const g = part(l, k, () => shape("g.thread", { stroke: NIGHT[k] }, shape("path.away"), shape("path.gap"), shape("path.yarn")));
      const at = SCENES.flatMap((s, i) => (s.who.includes(k) ? [i] : []));
      const r = step() * 1.3, y0 = home(k), first = x(at[0]);
      let away = `M${x(0) - step()} ${y0}H${first - r}C${first - r / 2} ${y0} ${first - r / 2} ${heights[at[0]][k]} ${first} ${heights[at[0]][k]}`, close = `M${first} ${heights[at[0]][k]}`;
      for (let n = 1; n < at.length; n++) {
        const [ax, ay, bx, by] = [x(at[n - 1]), heights[at[n - 1]][k], x(at[n]), heights[at[n]][k]].map((v) => +v.toFixed(1));
        if (at[n] - at[n - 1] <= 3) close += `C${(ax + bx) / 2} ${ay} ${(ax + bx) / 2} ${by} ${bx} ${by}`;
        else {
          away += `M${ax} ${ay}C${ax + r / 2} ${ay} ${ax + r / 2} ${y0} ${ax + r} ${y0}H${bx - r}C${bx - r / 2} ${y0} ${bx - r / 2} ${by} ${bx} ${by}`;
          close += `M${bx} ${by}`;
        }
      }
      g.children[0].setAttribute("d", away);
      g.children[1].setAttribute("d", close);
      g.children[2].setAttribute("d", `${close}h${step() * 0.4}`);
      g.classList.toggle("dim", Boolean(who) && who !== k);
    }
    SCENES.forEach((s, i) => {
      const ys = Object.values(heights[i]), a = Math.min(...ys), b = Math.max(...ys), w = Math.min(4.5, 2 + step() * 0.16);
      const knot = part(l, i, () => shape("rect.knot", { rx: 4, pointerenter: () => tell(i), click: () => tell(i) }));
      sets(knot, { x: x(i) - w, y: a - 5, width: w * 2, height: b - a + 10 });
      knot.classList.toggle("dim", Boolean(has(i)));
      s.y = a;
    });
  }
  function dots(l, key, i, make, attributes) {
    const e = part(l, `${key}${i}`, make);
    sets(e, attributes);
    e.classList.toggle("dim", Boolean(has(i)));
  }
  function notes(l) {
    NOTES.forEach(([a, b, text], n) => {
      const g = part(l, n, () => shape("g.note", {}, shape("path.span"), shape("path.flag"), shape("text", {}, text)));
      sets(g.children[0], { d: `M${x(a)} 3H${x(b)}` });
      sets(g.children[1], { d: `M${x(a)} 20V3h9l-3 3.5 3 3.5h-9` });
      sets(g.children[2], { x: x(a) + 13, y: 17 });
    });
  }
  function plotlines(l) {
    Object.entries(PLOTLINES).forEach(([k, color], row) => {
      const at = SCENES.flatMap((s, i) => (s.lines.includes(k) ? [i] : [])), y = 6 + row * 9.6;
      sets(part(l, k, () => shape("path.plot", { stroke: color })), { d: `M${x(at[0])} ${y}H${x(at.at(-1))}` });
      for (const i of at) dots(l, k, i, () => shape("circle", { r: 3.2, fill: color }), { cx: x(i), cy: y });
    });
  }
  function places(l) {
    SCENES.forEach((s, i) => dots(l, "p", i, () => shape("rect", { y: 2, height: 13, fill: PLACES[s.place][1] }), { x: x(i) - step() / 2 + 0.5, width: Math.max(1, step() - 1) }));
  }
  function links(l) {
    LINKS.forEach(([a, b], n) => {
      const deep = 12 + (b - a) * 0.75;
      sets(part(l, n, () => shape("path.cause")), { d: `M${x(a)} 2C${x(a)} ${deep * 1.3} ${x(b)} ${deep * 1.3} ${x(b)} 3m-4 6l4 -7l4 7` });
    });
  }
  function rhythm(l) {
    SCENES.forEach((s, i) => {
      const h = Math.max(1.5, s.words / 80);
      dots(l, "r", i, () => shape("rect", { rx: 1.5, fill: s.words ? NIGHT[s.who[0]] : "#5b7468" }), { x: x(i) - step() * 0.32, width: step() * 0.64, y: 36 - h, height: h });
    });
  }

  async function flip(l) {
    l.on = !l.on;
    switches[layers.indexOf(l)].setAttribute("aria-pressed", l.on);
    const part = l.part;
    await play.run(420, (t) => {
      l.part = part + ((l.on ? 1 : 0) - part) * t;
      paint();
    });
  }
  function follow(k) {
    who = k;
    names.forEach((b, i) => b.setAttribute("aria-pressed", Object.keys(PEOPLE)[i] === k));
    svg.classList.toggle("follows", Boolean(k));
    card.classList.remove("on");
    paint();
    check();
  }
  /** Shows the scenes from `a` to `b`, never beyond the ends. */
  function window_(a, b) {
    const size = Math.min(Math.max(b - a, narrow ? 2.2 : 4.4), end + 2);
    from = Math.min(Math.max(a + (b - a - size) / 2, -1), end + 1 - size);
    to = from + size;
    if (step() < 60) card.classList.remove("on");
    paint();
    check();
  }
  let aim = null;
  function zoom(by, at = null) {
    // While it still glides, the next press goes on from where the last one leads.
    const [a, b] = aim || [from, to];
    let middle = at ?? (a + b) / 2, scene = null;
    if (at === null && who) {
      const own = SCENES.flatMap((s, i) => (s.who.includes(who) ? [i] : []));
      scene = own.reduce((m, i) => (Math.abs(u[i] - middle) < Math.abs(u[m] - middle) ? i : m));
      middle = u[scene];
    }
    aim = [middle - (middle - a) * by, middle + (b - middle) * by];
    return glide(...aim).then(() => {
      aim = null;
      if (scene !== null && step() > 62) tell(scene);
    });
  }
  let gliding = 0;
  function glide(a, b, ms = 520) {
    const [f, t0] = [from, to], mine = ++gliding, k = (b - a) / (t0 - f);
    // The size changes by the same factor in every moment, as when one comes nearer.
    return play.run(ms, (t) => {
      if (mine !== gliding) return;
      const size = (t0 - f) * k ** t, part = Math.abs(k - 1) < 0.01 ? t : (k ** t - 1) / (k - 1);
      const start = f + (a - f) * part;
      window_(start, start + size);
    });
  }
  function tell(i) {
    if (step() < 26 || has(i)) return;
    const s = SCENES[i];
    card.replaceChildren(el("b", s.title), el("span", `${s.book}, ${s.chapter}`), el("span", [...s.who].map((k) => PEOPLE[k][0]).join(", ")),
      el("span", `${PLACES[s.place][0]}, ${s.words ? `${s.words.toLocaleString("en")} words` : "not written yet"}`));
    card.classList.add("on");
    const left = Math.min(Math.max(8, x(i) + 14), wide - card.offsetWidth - 8);
    card.style.transform = `translate(${left}px, ${high * 0.42}px)`;
  }
  const check = () => who && step() > 62 && done();
  function steer(e) {
    const size = to - from;
    if (e.key === "+" || e.key === "=") zoom(0.4);
    else if (e.key === "-") zoom(2.5);
    else if (e.key === "ArrowRight") glide(from + size * 0.4, to + size * 0.4, 300);
    else if (e.key === "ArrowLeft") glide(from - size * 0.4, to - size * 0.4, 300);
    else return;
    e.preventDefault();
  }
  const under = (e) => from + ((e.clientX - frame.getBoundingClientRect().left) / wide) * (to - from);
  frame.addEventListener("wheel", (e) => {
    if (!e.ctrlKey && !e.metaKey) return;
    e.preventDefault();
    gliding++;
    const by = Math.exp(Math.max(-60, Math.min(60, e.deltaY)) * 0.008), at = under(e);
    window_(at - (at - from) * by, at + (to - at) * by);
  }, { passive: false });
  // One finger moves along, two zoom.
  const lift = (e) => touching.delete(e.pointerId);
  frame.addEventListener("pointerdown", (e) => touching.set(e.pointerId, e.clientX));
  for (const over of ["pointerup", "pointercancel", "pointerleave"]) frame.addEventListener(over, lift);
  frame.addEventListener("pointermove", (e) => {
    if (!touching.has(e.pointerId)) return;
    const left = frame.getBoundingClientRect().left, old = [...touching.values()];
    touching.set(e.pointerId, e.clientX);
    const now = [...touching.values()], at = (px) => from + ((px - left) / wide) * (to - from);
    if (now.length === 1) return window_(from + at(old[0]) - at(now[0]), to + at(old[0]) - at(now[0]));
    const [a, b] = old.map(at), by = Math.abs(old[1] - old[0]) / Math.max(12, Math.abs(now[1] - now[0]));
    const middle = (a + b) / 2, shown = at((now[0] + now[1]) / 2);
    window_(middle - (shown - from) * by, middle + (to - shown) * by);
  });

  const person = names[Object.keys(PEOPLE).indexOf("c")];
  return {
    app,
    placed: () => {
      [wide, high] = [frame.clientWidth, frame.clientHeight];
      svg.setAttribute("viewBox", `0 0 ${wide} ${high}`);
      paint();
    },
    first: () => person,
    steps: [
      async () => {
        await hand.to(frame, [0.12, 0.45]);
        await hand.glide(play.point(frame, [0.9, 0.5]), () => {}, 1.9);
      },
      async () => {
        await hand.click(switches[1]);
        await hand.click(switches[3]);
        await play.wait(700);
        await hand.click(switches[1]);
        await hand.click(switches[3]);
      },
      async () => {
        await hand.click(person);
        await play.wait(900);
      },
      async () => {
        const at = 13;
        await hand.to(frame, [0.27, 0.4]);
        const size = narrow ? 2.6 : 5.2;
        await glide(u[at] - size * 0.42, u[at] + size * 0.58, 2300);
        tell(at);
        await play.wait(1500);
        hand.show(false);
      },
    ],
  };
}
