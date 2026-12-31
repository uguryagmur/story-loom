// The workshop: the thread of lessons, the stage, and how a lesson goes: the hand shows its steps,
// then it is the visitor's turn. The words of all lessons stand in guide.html.
import { el, icon, shape } from "./draw.js";
import { Play } from "./play.js";
import { cloth } from "./cloth.js";

// A lesson is an article with an id in guide.html, a link in the thread there, and a function with
// that name in one of these files. It gives { app, steps, ready }: the window, a function for each
// step of the article, and what prepares the visitor's turn. It calls `done` when it is done.
const FILES = {
  write: ["word", "write", "extras", "editor"], plan: ["board", "timeline"], loom: ["loom"], people: ["people", "relations"], map: ["map"],
  finish: ["snapshot", "goals", "publish", "password", "book"], languages: ["languages"],
};
const file = Object.fromEntries(Object.entries(FILES).flatMap(([name, ids]) => ids.map((id) => [id, name])));
const load = (id) => import(`./lessons/${file[id]}.js`);

const $ = (s, from = document) => from.querySelector(s);
const table = $("#table"), thread = $(".thread");
const links = [...thread.querySelectorAll("a")];
const NAMES = links.map((a) => a.hash.slice(1));
const still = matchMedia("(prefers-reduced-motion: reduce)");
const mac = /Mac|iPhone|iPad/.test(navigator.platform);
const woven = new Set((history.state?.woven || []).filter((id) => NAMES.includes(id)));
let run = null, inSight = false, held = false;

for (const e of document.querySelectorAll("kbd")) {
  const keys = e.textContent.split("+"), last = keys.pop();
  // On a Mac the signs stand in this order in every menu.
  const signs = [["Alt", "⌥"], ["Shift", "⇧"], ["Cmd", "⌘"]].filter(([k]) => keys.includes(k)).map(([, s]) => s).join("");
  e.textContent = mac ? signs + last : [...keys, last].join("+").replace("Cmd", "Ctrl");
}

const stage = el("div.stage", { role: "region", tabindex: "-1" });
const said = el("p.unseen", { "aria-live": "polite" });
const pause = el("button.act", { click: () => hold(!held) });
const again = el("button.act", { click: () => show(run.id) }, icon("rotate-ccw"), "Show it again");
const skip = el("button.act", { click: () => run.scene && turn(true) }, "Let me try");
const onward = el("button.act", { click: () => run.go?.() }, "Next step", icon("arrow-right"));
const next = el("a.button");
const controls = el("div.controls", { role: "group", "aria-label": "Lesson" }, pause, onward, again, skip, next);
const hand = shape("svg.hand", { viewBox: "0 0 30 32", "aria-hidden": "true" },
  shape("circle", { cx: 8, cy: 4, r: 7 }),
  shape("path", { d: "M6 15.5V5a2.4 2.4 0 0 1 4.8 0v5.6a2.3 2.3 0 0 1 4.3-.5 2.3 2.3 0 0 1 4 1.1 2.3 2.3 0 0 1 4 1.6V18a9 9 0 0 1-9 9h-1.6c-3 0-5-1-6.6-2.7L1.7 20a2.2 2.2 0 0 1 3.1-3.1z" }),
  shape("path", { d: "M10.8 11v4.5M15.1 11.5v4M19.1 12.8v3" }));
const trail = shape("svg.trail", { "aria-hidden": "true" }, shape("path"));
const weaving = cloth(NAMES);
const bookLink = el("a.cloth", { href: "#book" }, weaving.e, el("span"));
thread.append(bookLink);
table.append(stage, controls, said);
$(".begin").hidden = false;

const words = (e) => e.textContent.trim().replace(/\s+/g, " ");
const article = (id) => document.getElementById(id);

/** Opens a lesson, and lets the hand begin as soon as it can be seen. */
async function show(id, { asked = true } = {}) {
  run?.play?.stop();
  for (const a of table.querySelectorAll("article")) a.classList.toggle("now", a.id === id);
  for (const a of [...links, bookLink]) {
    if (a.hash === `#${id}`) a.setAttribute("aria-current", "step");
    else a.removeAttribute("aria-current");
  }
  const steps = [...article(id).querySelectorAll(".steps > li")];
  steps.forEach((s, i) => (s.className = i === steps.length - 1 ? "turn" : ""));
  article(id).querySelector(".well")?.classList.remove("on");
  run = { id, steps, asked, turn: false, done: false };
  held = false;
  const at = NAMES.indexOf(id), after = NAMES[at + 1] || "book";
  next.href = `#${after}`;
  next.replaceChildren(after === "book" ? "Your book" : `Next: ${words(links[at + 1])}`, icon("arrow-right"));
  next.hidden = id === "book";
  draw();
  const me = run;
  me.build = (await load(id))[id];
  if (me !== run) return;
  set();
  if (id === "book") return run.scene.ready();
  demo(run);
  load(after);
}

/** Puts a fresh scene on the stage. */
function set() {
  const me = run;
  const { id } = me;
  stage.replaceChildren(trail, hand);
  stage.className = `stage at-${id}`;
  stage.setAttribute("aria-label", article(id).dataset.stage);
  me.play = new Play(stage, still.matches);
  me.play.pause(held || !inSight);
  const narrow = table.clientWidth < 640;
  const c = { stage, narrow, play: me.play, hand: me.play.hand, woven, names: NAMES, done: () => me === run && done() };
  me.scene = me.build(c);
  stage.prepend(me.scene.app);
  me.scene.placed?.();
  if (!still.matches) me.scene.app.animate([{ opacity: 0 }, { opacity: 1 }], 260);
}

async function demo(me) {
  stage.inert = true;
  for (const [i, step] of me.scene.steps.entries()) {
    const text = words(me.steps[i]);
    mark(i);
    if (me.asked || i) said.textContent = `Step ${i + 1} of ${me.scene.steps.length}. ${text}`;
    const bar = me.steps[i];
    // A little time to read before something moves, and enough of it afterwards.
    const reading = me.play.run(900 + text.length * 34, (t) => bar.style.setProperty("--done", t), (t) => t);
    const shown = me.play.wait(i ? 420 : 700).then(step);
    if (still.matches) {
      await shown;
      await new Promise((go) => (me.go = go));
    } else await Promise.all([reading, shown]);
  }
  weave(me.id);
  await me.play.wait(500);
  if (me === run) turn();
}

function turn(asked) {
  run.play.stop();
  const inside = controls.contains(document.activeElement);
  set();
  run.turn = true;
  stage.inert = false;
  run.scene.ready?.();
  mark(run.steps.length - 1);
  said.textContent = `Your turn. ${words(run.steps.at(-1))}`;
  draw();
  if (inside && asked) (run.scene.first?.() || stage).focus({ preventScroll: true });
}

function done() {
  if (!run.turn || run.done) return;
  run.done = true;
  const { id } = run, well = article(id).querySelector(".well");
  well.classList.add("on");
  run.steps.at(-1).classList.add("did");
  said.textContent = `Done. ${words(well)}`;
  stage.classList.add("glad");
  weave(id, true);
  draw();
}

function mark(i) {
  run.steps.forEach((s, n) => {
    s.classList.toggle("now", n === i);
    s.classList.toggle("past", n < i);
    s.style.setProperty("--done", n < i ? 1 : 0);
  });
}
/** Weaves the thread of a lesson into the cloth; it flies there from the stage. */
function weave(id, did = false) {
  const first = !woven.has(id);
  woven.add(id);
  history.replaceState({ woven: [...woven] }, "");
  if (did) links[NAMES.indexOf(id)].classList.add("did");
  if (first && !still.matches) throwThread(id);
  draw();
}
function throwThread(id) {
  const box = table.getBoundingClientRect();
  const from = stage.getBoundingClientRect(), to = bookLink.getBoundingClientRect();
  const [a, b] = [from.left - box.left + from.width * 0.5, from.top - box.top + from.height * 0.5];
  const [x, y] = [to.left - box.left + to.width / 2, to.top - box.top + 30];
  const line = shape("path", { d: `M${a} ${b}C${a - 60} ${b - 260} ${(a + x) / 2} ${y + 200} ${x} ${y}`, pathLength: 1, stroke: weaving.color(id) });
  const over = shape("svg.thrown", { "aria-hidden": "true" }, line);
  table.append(over);
  line.animate([{ strokeDashoffset: 0.36 }, { strokeDashoffset: -1.02 }], { duration: 1150, easing: "cubic-bezier(.5, 0, .3, 1)" })
    .finished.then(() => over.remove());
}

function hold(on) {
  held = on;
  look();
  draw();
}
/** Brings buttons, thread and cloth to the state of things. */
function draw() {
  const showing = !run.turn && run.id !== "book";
  pause.hidden = !showing || still.matches;
  onward.hidden = !showing || !still.matches;
  skip.hidden = !showing;
  again.hidden = run.id === "book";
  pause.replaceChildren(icon(held ? "play" : "pause"), held ? "Go on" : "Pause");
  next.classList.toggle("quiet", !run.done);
  for (const a of links) a.classList.toggle("woven", woven.has(a.hash.slice(1)));
  weaving.weave(woven);
  const n = woven.size;
  bookLink.lastChild.textContent = n === NAMES.length ? "Your book is ready" : `${n} of ${NAMES.length} threads`;
  bookLink.classList.toggle("ready", n === NAMES.length);
}

/** The lesson of an address, or none. */
const asked = () => (Object.hasOwn(file, location.hash.slice(1)) ? location.hash.slice(1) : null);
function go(id) {
  show(id);
  table.scrollIntoView({ behavior: still.matches ? "auto" : "smooth" });
}
document.addEventListener("click", (e) => {
  const a = e.target.closest("a[href^='#']");
  const id = a?.hash.slice(1);
  if (!a || !Object.hasOwn(file, id) || e.ctrlKey || e.metaKey || e.shiftKey) return;
  e.preventDefault();
  if (id !== asked()) history.pushState({ woven: [...woven] }, "", a.hash);
  go(id);
  const title = article(id).querySelector("h2");
  title.tabIndex = -1;
  title.focus({ preventScroll: true });
});
addEventListener("popstate", () => {
  history.replaceState({ woven: [...woven] }, "");
  if (asked() && asked() !== run.id) go(asked());
});
addEventListener("keydown", (e) => {
  if (run.turn && run.scene.keys?.(e)) e.preventDefault();
});
// What is out of sight stands still.
const look = () => run?.play?.pause(held || !inSight);
let seen = false;
const see = () => {
  inSight = seen && !document.hidden;
  look();
};
new IntersectionObserver(([e]) => {
  seen = e.isIntersecting;
  see();
}, { threshold: 0.35 }).observe(stage);
document.addEventListener("visibilitychange", see);
let width = table.clientWidth;
new ResizeObserver(() => {
  if (table.clientWidth === width) return;
  width = table.clientWidth;
  // What was drawn for another width is drawn anew; a turn stays a turn.
  if (run.turn) turn();
  else show(run.id, { asked: false });
}).observe(table);

show(asked() || NAMES[0], { asked: Boolean(asked()) });
if (asked()) table.scrollIntoView({ behavior: "auto" });
