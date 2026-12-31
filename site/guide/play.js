// Time and the golden hand. Everything that moves by itself runs on this clock, so that it can be
// paused, stops when the lesson changes, and becomes a row of still states for those who want that.

const smooth = (t) => (t < 0.5 ? 4 * t ** 3 : 1 - (2 - 2 * t) ** 3 / 2);
const jobs = new Set();
let last = 0, ticking = false;

function tick(now) {
  const passed = Math.min(now - last, 50);
  last = now;
  for (const job of [...jobs]) {
    if (job.play.paused || !jobs.has(job)) continue;
    job.spent += passed;
    const t = Math.min(job.spent / job.ms, 1);
    if (t === 1) jobs.delete(job);
    job.draw(t);
    if (t === 1) job.end();
  }
  ticking = [...jobs].some((j) => !j.play.paused);
  if (ticking) requestAnimationFrame(tick);
}
function wake() {
  if (ticking) return;
  ticking = true;
  last = performance.now();
  requestAnimationFrame(tick);
}

/** One run of a lesson on `stage`. After `stop` its promises never end, and with them its steps. */
export class Play {
  paused = false;
  stopped = false;
  constructor(stage, still) {
    this.stage = stage;
    this.still = still;
    this.hand = new Hand(this);
  }
  /** Calls `draw` with 0 to 1 over the time. */
  run(ms, draw, ease = smooth) {
    if (this.stopped) return new Promise(() => {});
    if (this.still) return Promise.resolve(draw(1));
    return new Promise((end) => {
      jobs.add({ play: this, ms, spent: 0, draw: (t) => draw(ease(t)), end });
      wake();
    });
  }
  wait(ms) {
    return this.run(ms, () => {});
  }
  pause(on) {
    if (this.paused === on) return;
    this.paused = on;
    for (const a of this.stage.getAnimations({ subtree: true })) on ? a.pause() : a.play();
    if (!on) wake();
  }
  stop() {
    this.stopped = true;
    for (const job of jobs) if (job.play === this) jobs.delete(job);
  }
  /** Where the middle of an element is on the stage; `at` is another point in it, from 0 to 1. */
  point(e, at = [0.5, 0.5]) {
    const box = this.stage.getBoundingClientRect(), r = e.getBoundingClientRect();
    return [r.left - box.left + r.width * at[0], r.top - box.top + r.height * at[1]];
  }
  /** Moves `elements` from where they are to where `change` puts them. */
  async flip(elements, change, { ms = 520, each = 0, scale = false } = {}) {
    const before = elements.map((e) => e.getBoundingClientRect());
    change();
    if (this.still) return;
    elements.forEach((e, i) => {
      const a = before[i], b = e.getBoundingClientRect();
      if (!a.width || !b.width) return;
      const size = scale ? ` scale(${a.width / b.width}, ${a.height / b.height})` : "";
      const from = `translate(${a.left - b.left}px, ${a.top - b.top}px)${size}`;
      e.animate([{ transform: from, transformOrigin: "0 0" }, { transform: "none", transformOrigin: "0 0" }],
        { duration: ms, delay: i * each, easing: "cubic-bezier(.4, 0, .1, 1)", fill: "backwards" });
    });
    await this.wait(ms + elements.length * each);
  }
  /** A copy of `from` flies in a bow to `to`, which shows itself when it is there. */
  async fly(from, to, { ms = 750, after = 0, bow = 60 } = {}) {
    if (!this.still) {
      const [a, b] = [from, to].map((e) => e.getBoundingClientRect()), box = this.stage.getBoundingClientRect();
      const copy = from.cloneNode(true);
      copy.classList.add("flying");
      copy.removeAttribute("id");
      for (const [key, value] of Object.entries({ width: a.width, height: a.height, left: a.left - box.left, top: a.top - box.top })) copy.style[key] = `${value}px`;
      from.classList.add("waiting");
      this.stage.append(copy);
      await this.wait(after);
      const size = Math.min(1, Math.max(0.3, b.height / a.height));
      await this.run(ms, (t) => {
        copy.style.transform = `translate(${(b.left - a.left) * t}px, ${(b.top - a.top) * t - Math.sin(Math.PI * t) * bow}px) scale(${1 + (size - 1) * t})`;
        copy.style.opacity = Math.min(1, 3.2 * (1 - t) + 0.25);
      });
      copy.remove();
    }
    from.classList.add("waiting");
    to.classList.remove("waiting");
  }
  /** Writes a text letter by letter. */
  type(e, text, each = 38) {
    return this.run(text.length * each, (t) => { e.textContent = text.slice(0, Math.round(t * text.length)); }, (t) => t);
  }
}

const TRAIL = 16;

class Hand {
  x = 0;
  y = 0;
  constructor(play) {
    this.play = play;
    this.e = play.stage.querySelector(".hand");
    this.path = play.stage.querySelector(".trail path");
    this.points = [];
    this.show(false);
  }
  show(on) {
    this.e.classList.toggle("on", on);
    if (on) return;
    this.path.setAttribute("d", "");
    this.away = true;
  }
  place(x, y, draws = true) {
    [this.x, this.y] = [x, y];
    this.e.style.transform = `translate(${x}px, ${y}px)`;
    if (!draws || this.play.still) return;
    this.points.push([x, y]);
    if (this.points.length > TRAIL) this.points.shift();
    this.path.setAttribute("d", `M${this.points.map((p) => p.map(Math.round)).join("L")}`);
  }
  /** The golden thread behind the hand follows it. */
  gather() {
    const left = this.points;
    this.points = [];
    this.play.run(260, (t) => {
      const rest = left.slice(Math.floor(t * left.length));
      this.path.setAttribute("d", rest.length > 1 && t < 1 ? `M${rest.map((p) => p.map(Math.round)).join("L")}` : "");
    });
  }
  async to(target, at) {
    const goal = Array.isArray(target) ? target : this.play.point(target, at);
    if (this.away) {
      this.away = false;
      this.place(goal[0] + 90, goal[1] + 150, false);
      this.show(true);
    }
    await this.glide(goal);
    this.gather();
  }
  glide([x, y], moved = () => {}, slow = 1) {
    const [a, b] = [this.x, this.y], far = Math.hypot(x - a, y - b);
    const bow = Math.min(46, far * 0.16);
    return this.play.run(Math.min(1050, 340 + far * 1.3) * slow, (t) => {
      const side = Math.sin(Math.PI * t) * bow;
      this.place(a + (x - a) * t + side * ((y - b) / (far || 1)), b + (y - b) * t - side * ((x - a) / (far || 1)));
      moved(this.x, this.y);
    });
  }
  press(on) {
    this.e.classList.toggle("down", on);
  }
  /** Goes there and presses; `act` instead of a click where a click alone would not do. */
  async click(target, act = () => target.click(), at) {
    await this.to(target, at);
    await this.play.wait(130);
    this.press(true);
    await this.play.wait(170);
    this.press(false);
    act();
    await this.play.wait(120);
  }
  /** Drags something that was made with `drag` below. */
  async drag(handle, goal, at) {
    await this.to(handle);
    this.press(true);
    await this.play.wait(200);
    const acts = drags.get(handle), from = [this.x, this.y];
    acts.start(...from);
    await this.glide(Array.isArray(goal) ? goal : this.play.point(goal, at), (x, y) => acts.move(x, y, x - from[0], y - from[1]), 1.35);
    await this.play.wait(180);
    this.press(false);
    this.gather();
    acts.end(this.x, this.y);
  }
}

const drags = new WeakMap();
/** Lets the visitor drag `handle` with mouse or finger, and the hand, too. Points are those of the stage. */
export function drag(handle, stage, { start = () => {}, move, end, tap = () => {} }) {
  drags.set(handle, { start, move, end });
  handle.classList.add("grab");
  handle.addEventListener("pointerdown", (down) => {
    if (down.button || !down.isPrimary) return;
    const box = stage.getBoundingClientRect(), from = [down.clientX - box.left, down.clientY - box.top];
    let moving = false;
    const on = (e) => {
      if (e.pointerId !== down.pointerId) return;
      const box = stage.getBoundingClientRect(), [x, y] = [e.clientX - box.left, e.clientY - box.top];
      if (!moving && Math.hypot(x - from[0], y - from[1]) < 5) return;
      if (!moving) start(...from);
      moving = true;
      move(x, y, x - from[0], y - from[1]);
    };
    const off = (e) => {
      if (e.pointerId !== down.pointerId) return;
      for (const [kind, act] of kinds) document.removeEventListener(kind, act);
      const box = stage.getBoundingClientRect();
      if (moving) end(e.clientX - box.left, e.clientY - box.top, e.type === "pointercancel");
      else if (e.type === "pointerup") tap();
    };
    // On the document: a card that changes its row on the way would lose a captured pointer.
    const kinds = [["pointermove", on], ["pointerup", off], ["pointercancel", off]];
    for (const [kind, act] of kinds) document.addEventListener(kind, act);
  });
  return handle;
}
/** Whether a point of the stage lies in an element. */
export function within(stage, e, x, y, more = 0) {
  const box = stage.getBoundingClientRect(), r = e.getBoundingClientRect();
  return x > r.left - box.left - more && x < r.right - box.left + more && y > r.top - box.top - more && y < r.bottom - box.top + more;
}
