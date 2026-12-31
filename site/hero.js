// The first screen: thousands of threads stream together and become an open book.
// What they are is in hero/book.js, how they move and shine in hero/shaders.js; here is only when they are drawn.
import { REST, currents, sheets, threads } from "./hero/book.js";
import { make_stage } from "./hero/stage.js";

const hero = document.querySelector(".hero"), canvas = hero.querySelector("canvas"), header = hero.querySelector("header");
const place = hero.querySelector(".hero-book"), again = place.querySelector("button");
const still = matchMedia("(prefers-reduced-motion: reduce)");
const mouse = { x: 0, y: 0, force: 0, wanted: 0 };
/** The seconds in which the threads run back before they are woven again. */
const UNDO = 1.7;
/** `time` is the time of the weaving; `clock` never runs back, so that the currents flow on. */
let time = 0, clock = 0, before = 0, undone = 0, picture = 0, odd = false, visible = false;
let stage, view, sharp = 2, share = 1, wanted = 1, slow = 0;

/** Leans the book towards the reader and turns it a little. */
function turn(lean, side) {
  const [a, b, c, d] = [Math.cos(lean), Math.sin(lean), Math.cos(side), Math.sin(side)];
  return [c, d * b, -d * a, 0, a, b, d, -c * b, c * a];
}
function measure() {
  const all = hero.getBoundingClientRect(), book = place.getBoundingClientRect();
  const words = [...hero.querySelectorAll(".hero-text > *")].map((one) => one.getBoundingClientRect());
  const dots = Math.min(sharp, devicePixelRatio || 1), unit = book.width / 2.75;
  const middle = [book.left - all.left + book.width / 2, book.top - all.top + book.height * 0.62];
  view = {
    size: [all.width, all.height], sharp: dots, unit, middle, head: header.offsetHeight,
    text: [Math.min(...words.map((r) => r.left)), words[0].top - all.top, Math.max(...words.map((r) => r.right)), words.at(-1).bottom - all.top],
    ...currents(-middle[0] / unit, (all.width - middle[0]) / unit),
  };
  stage.resize(Math.round(all.width * dots), Math.round(all.height * dots));
}
function show() {
  const woven = Math.min(1, time / REST), glow = Math.sin(Math.min(1, time / 5) * Math.PI) * 0.6 + woven * 0.4;
  stage.draw({
    ...view, time, clock, warmth: glow, shadow: Math.min(1, time / 4.5),
    turn: turn(0.52, Math.sin(clock * 0.3) * 0.025), pointer: [mouse.x, mouse.y, mouse.force],
  }, sheets(clock), share);
}
/** Draws less when the pictures come too slowly: first fewer pixels, then fewer threads. */
function keep_smooth(passed) {
  slow = Math.max(0, slow + (passed > 0.024 ? 1 : -0.5));
  if (slow > 24) {
    slow = 0;
    if (Math.min(sharp, devicePixelRatio) > 1.25) { sharp = 1.25; measure(); } else wanted = Math.max(0.3, wanted * 0.7);
  }
  share += (wanted - share) * 0.05;
}
function frame(now) {
  picture = 0;
  next();
  // At rest every second picture is enough.
  odd = !odd;
  if (odd && time > REST && !undone && Math.abs(mouse.wanted - mouse.force) < 0.01) return;
  // After a pause it goes on where it was.
  const passed = before ? Math.min(0.05, (now - before) / 1000) : 0;
  before = now;
  clock += passed;
  if (undone) {
    undone = Math.min(1, undone + passed / UNDO);
    time = REST * (1 - undone * undone * (3 - 2 * undone));
    if (undone === 1) undone = 0;
  } else time += passed;
  if (time < REST) keep_smooth(passed);
  mouse.force += (mouse.wanted - mouse.force) * 0.08;
  again.hidden = time < REST || undone > 0;
  show();
}
function next() {
  if (visible && stage && !still.matches) picture ||= requestAnimationFrame(frame);
}
function stop() {
  cancelAnimationFrame(picture);
  picture = before = 0;
}
function restart() {
  if (!stage) return;
  measure();
  if (still.matches) {
    stop();
    [time, clock, mouse.force, again.hidden] = [REST, 0, 0, true];
  }
  show();
  next();
}
/** Without a stage the still picture is seen, at once. */
function set_stage(made) {
  stage = made;
  document.documentElement.classList.toggle("woven", Boolean(made));
  document.documentElement.classList.toggle("bare", !made);
}
function open_stage() {
  set_stage(make_stage(canvas));
  stage?.fill(threads());
}

addEventListener("pointermove", (e) => {
  if (e.pointerType !== "mouse" || !visible) return;
  const box = canvas.getBoundingClientRect(), x = e.clientX - box.left, y = e.clientY - box.top;
  mouse.wanted = x > 0 && y > 0 && x < box.width && y < box.height ? 1 : 0;
  if (mouse.wanted) Object.assign(mouse, { x, y });
});
document.documentElement.addEventListener("pointerleave", () => { mouse.wanted = 0; });
again.addEventListener("click", () => { time = REST; undone = 1e-6; again.hidden = true; });
canvas.addEventListener("webglcontextlost", (e) => {
  e.preventDefault();
  stop();
  set_stage(null);
  again.hidden = true;
});
canvas.addEventListener("webglcontextrestored", () => { open_stage(); restart(); });
new IntersectionObserver(([e]) => {
  visible = e.isIntersecting;
  if (visible) next(); else stop();
}).observe(canvas);
still.addEventListener("change", restart);

if (matchMedia("(max-width: 620px)").matches) share = wanted = 0.55;
open_stage();
new ResizeObserver(restart).observe(hero);
