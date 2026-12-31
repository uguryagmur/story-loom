// The first screen: threads are woven into a cloth, and the cloth becomes an open book.
// What it looks like at a time is in hero/draw.js; here is only when it is drawn.
import { draw } from "./hero/draw.js";
import { REST } from "./hero/shape.js";

const place = document.querySelector(".hero-book");
const canvas = place.querySelector("canvas"), again = place.querySelector("button");
const ctx = canvas.getContext("2d");
const still = matchMedia("(prefers-reduced-motion: reduce)");
const mouse = { x: 0, y: 0, force: 0, wanted: 0 };
/** At rest the book breathes so slowly that a few pictures a second are enough. */
const SLOW = 1000 / 16;
let time = 0, before = 0, visible = false, picture = 0, pause = 0, view;

function measure() {
  const { width, height } = canvas.getBoundingClientRect();
  const sharp = Math.min(2, devicePixelRatio || 1);
  canvas.width = Math.round(width * sharp);
  canvas.height = Math.round(height * sharp);
  ctx.setTransform(sharp, 0, 0, sharp, 0, 0);
  view = { width, height, x: width / 2, y: height / 2, unit: Math.min(width / 32.5, height / 24.5) };
}
function show() {
  ctx.clearRect(0, 0, view.width, view.height);
  draw(ctx, time, view, mouse);
}
function frame(now) {
  picture = 0;
  // After a pause it goes on where it was.
  if (before) time += Math.min(0.05 + SLOW / 1000, (now - before) / 1000);
  before = now;
  mouse.force += (mouse.wanted - mouse.force) * 0.14;
  again.hidden = time < REST;
  show();
  next();
}
function stop() {
  cancelAnimationFrame(picture);
  clearTimeout(pause);
  picture = pause = 0;
}
/** Asks for the next picture; `now` when there is something new to see. */
function next(now) {
  if (!visible || still.matches || picture) return;
  const calm = time > REST + 1.5 && Math.abs(mouse.wanted - mouse.force) < 0.01;
  if (calm && !now) pause ||= setTimeout(() => { pause = 0; picture = requestAnimationFrame(frame); }, SLOW);
  else { stop(); picture = requestAnimationFrame(frame); }
}
function restart() {
  measure();
  if (still.matches) { time = REST + 1; again.hidden = true; }
  show();
  next();
}

addEventListener("pointermove", (e) => {
  if (e.pointerType !== "mouse" || !visible) return;
  const box = canvas.getBoundingClientRect(), x = e.clientX - box.left, y = e.clientY - box.top;
  const inside = x > 0 && y > 0 && x < box.width && y < box.height;
  if (inside) Object.assign(mouse, { x, y });
  mouse.wanted = inside ? 1 : 0;
  if (inside || mouse.force > 0.01) next(true);
});
again.addEventListener("click", async () => {
  const gone = canvas.animate({ opacity: 0 }, { duration: 320, easing: "ease-in", fill: "forwards" });
  await gone.finished;
  time = before = 0;
  show();
  gone.cancel();
  next(true);
});
new IntersectionObserver(([e]) => {
  visible = e.isIntersecting;
  if (!visible) { stop(); before = 0; }
  next();
}, { threshold: 0.2 }).observe(canvas);
new ResizeObserver(restart).observe(canvas);
still.addEventListener("change", restart);
document.documentElement.classList.add("woven");
