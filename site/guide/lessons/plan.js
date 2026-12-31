// The board, and the timeline with its two orders.
import { appWindow, button, el, face, icon, shape } from "../draw.js";
import { drag, within } from "../play.js";
import { CHAPTERS, COLORS, PEOPLE, SCENES } from "../story.js";

export function board({ stage, play, hand, narrow, done }) {
  const { app, view } = appWindow("Board");
  const chapters = CHAPTERS.slice(0, 3).map(([name, scenes]) => ({ name, scenes: scenes.slice(0, 3) }));
  if (narrow) chapters[1].scenes.pop();
  const said = el("p.unseen", { "aria-live": "polite" });
  const things = {};
  for (const title of chapters.flatMap((c) => c.scenes)) {
    const s = SCENES.find((s) => s.title === title), who = s.who[0];
    const card = el("button.card", { style: { "--thread": COLORS[who] }, keydown: (e) => steer(e, title) },
      el("b", title), el("span", {}, face(who), el("em", PEOPLE[who][0])), el("small", `${s.words.toLocaleString("en")} words`));
    const part = el("div.part", { style: { "--thread": COLORS[who] } }, el("b", title), el("i"), el("i"), el("i"));
    things[title] = { card, part };
    drag(card, stage, {
      start: () => lift(title, true),
      move: (x, y, dx, dy) => {
        const home = things[title].home;
        // The card may have changed its place in the meantime: it stays under the finger.
        const now = place(card);
        card.style.transform = `translate(${home[0] + dx - now[0]}px, ${home[1] + dy - now[1]}px) rotate(2deg)`;
        const at = slot(title, x, y);
        if (at) move(title, ...at);
      },
      end: () => lift(title, false),
    });
  }
  const rows = chapters.map((c, i) => el("div.row", {}, el("h4", {}, el("i", `${i + 1}`), c.name), el("div.cards")));
  const parts = chapters.map((c, i) => el("div.text", {}, el("h5", `${i + 1} ${c.name}`)));
  view.append(el("div.rows", {}, ...rows), el("div.manuscript", {}, el("h5.head", "Your manuscript"), ...parts), said);
  fill();

  function place(card) {
    const box = view.getBoundingClientRect(), old = card.style.transform;
    card.style.transform = "none";
    const r = card.getBoundingClientRect();
    card.style.transform = old;
    return [r.left - box.left, r.top - box.top];
  }
  function fill() {
    chapters.forEach((c, i) => {
      rows[i].lastChild.append(...c.scenes.map((s) => things[s].card));
      parts[i].append(...c.scenes.map((s) => things[s].part));
    });
  }
  const chapterOf = (title) => chapters.findIndex((c) => c.scenes.includes(title));
  function slot(title, x, y) {
    const to = rows.findIndex((r) => within(stage, r, x, y));
    if (to < 0) return null;
    const others = chapters[to].scenes.filter((s) => s !== title);
    const before = others.findIndex((s) => x < play.point(things[s].card)[0]);
    return [to, before < 0 ? others.length : before];
  }
  function move(title, to, at) {
    const from = chapterOf(title), old = chapters[from].scenes.indexOf(title);
    if (from === to && old === at) return false;
    const others = Object.entries(things).filter(([t]) => t !== title).map(([, o]) => o.card);
    play.flip([...others, ...Object.values(things).map((o) => o.part)], () => {
      chapters[from].scenes.splice(old, 1);
      chapters[to].scenes.splice(at, 0, title);
      fill();
    }, { ms: 340 });
    return true;
  }
  let from = 0;
  function lift(title, on) {
    const { card, part } = things[title];
    part.classList.toggle("lit", on);
    if (on) {
      from = chapterOf(title);
      things[title].home = place(card);
      card.classList.add("held");
      return;
    }
    play.flip([card], () => {
      card.style.transform = "";
      card.classList.remove("held");
    }, { ms: 260 });
    if (chapterOf(title) !== from) arrived(title);
  }
  function arrived(title) {
    const { part } = things[title];
    part.classList.add("came");
    said.textContent = `${title} is in chapter ${chapters[chapterOf(title)].name} now.`;
    done();
  }
  async function steer(e, title) {
    const by = { ArrowUp: [-1, 0], ArrowDown: [1, 0], ArrowLeft: [0, -1], ArrowRight: [0, 1] }[e.key];
    if (!by) return;
    e.preventDefault();
    const c = chapterOf(title), to = c + by[0], at = chapters[c].scenes.indexOf(title) + by[1];
    if (!chapters[to] || at < 0 || at > chapters[to].scenes.length - (by[0] ? 0 : 1)) return;
    const { card } = things[title];
    const moved = play.flip([card], () => move(title, to, Math.min(at, chapters[to].scenes.length)), { ms: 420 });
    card.focus({ preventScroll: true });
    if (by[0]) arrived(title);
    await moved;
  }
  const offer = things["An offer"], first = things[chapters[0].scenes[1]];
  return {
    app,
    first: () => offer.card,
    steps: [
      async () => {
        await hand.to(rows[0].firstChild, [0.2, 0.7]);
        await hand.to(first.card);
      },
      async () => {
        await hand.drag(offer.card, first.card, [0.2, 0.6]);
        hand.show(false);
      },
      async () => {
        offer.part.classList.add("lit");
        await play.wait(1500);
        offer.part.classList.remove("lit");
      },
    ],
  };
}

const LANES = ["c", "r", "t", "a"];
const TOLD = [
  ["A key without a door", "c"], ["Ruth counts the cost", "r"], ["The ferry captain", "c", "a"], ["What the father wrote", "t"],
  ["The quarrel on the stairs", "r", "c"], ["What Ruth burned", "r"], ["The big one", "a", "c"], ["The room below", "c", "r"],
];
const CAUSE = 5, EFFECT = 4;

export function timeline({ stage, play, hand, narrow, done }) {
  const { app, view } = appWindow("Timeline");
  const reading = TOLD.map((_, i) => i);
  let story = [3, 0, 1, 2, 4, 5, 6, 7], order = "reading", linked = false, held = null, at = reading.map((i) => i);
  const said = el("p.unseen", { "aria-live": "polite" });
  const lanes = LANES.map((k) => el("div.lane", { style: { "--thread": COLORS[k] } }, face(k), el("b", PEOPLE[k][0])));
  const line = shape("path"), tip = shape("path"), ink = shape("svg.links", {}, line, tip);
  const label = el("span.why", "The burned letter");
  const field = el("div.field", {}, ink);
  const columns = TOLD.map(([title, ...who], i) => {
    const card = el("button.scene", { style: { "--thread": COLORS[who[0]] }, "aria-label": title, keydown: (e) => steer(e, i) }, face(who[0]));
    const e = el("div.column", {}, el("span.name", title), ...LANES.map((k) => el("div.cell", {}, k === who[0] ? card : who.includes(k) ? el("i.also", { style: { "--thread": COLORS[k] } }) : "")));
    drag(card, stage, {
      start: () => {
        held = { i, from: at[i], x: at[i] };
        e.classList.add("held");
      },
      move: (x, y, dx) => {
        held.x = Math.max(0, Math.min(TOLD.length - 1, held.from + dx / wide()));
        if (order === "story") settle(story.filter((s) => s !== i).toSpliced(Math.round(held.x), 0, i));
        paint();
      },
      end: () => {
        held = null;
        e.classList.remove("held");
        glide();
        check();
      },
    });
    e.card = card;
    return e;
  });
  field.append(...columns, label);
  const buttons = ["Story order", "Reading order"].map((name, i) =>
    el("button", { click: () => set(i ? "reading" : "story") }, name));
  const warn = el("p.warn", {}, icon("triangle-alert"), "1 link to check: the effect happens before its cause.");
  view.append(el("div.tools", {}, el("span.act.on", {}, icon("users"), "Characters"), el("span.act", {}, icon("spool"), "Plotlines"), el("span.act", {}, icon("landmark"), "Places")),
    el("div.lanes", {}, el("div.names", {}, el("span"), ...lanes), field),
    el("div.under", {}, el("div.switch", { role: "group", "aria-label": "Order of the scenes" }, ...buttons), warn), said);

  const wide = () => field.clientWidth / TOLD.length;
  const rank = () => {
    const now = order === "story" ? story : reading;
    return TOLD.map((_, i) => now.indexOf(i));
  };
  const wrong = () => story.indexOf(CAUSE) > story.indexOf(EFFECT);
  /** Draws every column where it is at this moment, and the link between two of them. */
  function paint() {
    const w = wide();
    columns.forEach((c, i) => {
      const x = held?.i === i ? held.x : at[i];
      c.style.transform = `translateX(${x * w}px)`;
    });
    if (!linked) return;
    const box = field.getBoundingClientRect(), cell = columns[CAUSE].card.getBoundingClientRect();
    const [a, b] = [CAUSE, EFFECT].map((i) => ((held?.i === i ? held.x : at[i]) + 0.5) * w);
    const y = cell.top - box.top, up = y - 15 - Math.abs(a - b) * 0.13;
    line.setAttribute("d", `M${a} ${y}C${a} ${up - 8} ${b} ${up - 8} ${b} ${y - 3}`);
    tip.setAttribute("d", `M${b - 5} ${y - 9}L${b} ${y - 1}L${b + 5} ${y - 9}`);
    label.style.transform = `translate(calc(${Math.min(Math.max((a + b) / 2, 62), field.clientWidth - 62)}px - 50%), ${up - 17}px)`;
  }
  async function glide(ms = 900) {
    const from = [...at], to = rank();
    // The scenes with the longest way go above the others.
    columns.forEach((c, i) => c.classList.toggle("far", Math.abs(to[i] - from[i]) > 1));
    glide.turn = (glide.turn || 0) + 1;
    const mine = glide.turn;
    await play.run(ms, (t) => {
      if (mine !== glide.turn) return;
      at = from.map((x, i) => x + (to[i] - x) * t);
      paint();
    });
    if (mine === glide.turn) columns.forEach((c) => c.classList.remove("far"));
  }
  function settle(next) {
    if (next.join() === story.join()) return;
    story = next;
    signs();
    glide(260);
  }
  function signs() {
    buttons.forEach((b, i) => {
      const on = order === (i ? "reading" : "story");
      b.classList.toggle("on", on);
      b.setAttribute("aria-pressed", on);
    });
    const bad = linked && wrong();
    warn.classList.toggle("on", bad);
    view.classList.toggle("wrong", bad);
    view.classList.toggle("linked", linked);
  }
  function set(to) {
    order = to;
    signs();
    return glide();
  }
  function check() {
    if (linked && order === "story" && !wrong()) done();
  }
  function steer(e, i) {
    const by = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (!by) return;
    e.preventDefault();
    if (order !== "story") return void (said.textContent = "Choose story order first.");
    const to = story.indexOf(i) + by;
    if (to < 0 || to >= story.length) return;
    settle(story.filter((s) => s !== i).toSpliced(to, 0, i));
    said.textContent = `${TOLD[i][0]}: scene ${to + 1} of ${story.length} in story order. ${warn.classList.contains("on") ? warn.textContent : ""}`;
    check();
  }
  function link() {
    linked = true;
    signs();
    paint();
  }
  return {
    app,
    placed: () => (signs(), paint()),
    first: () => columns[CAUSE].card,
    ready: () => {
      order = "story";
      link();
      at = rank();
      paint();
    },
    steps: [
      async () => {
        await hand.to(columns[0].card);
        await hand.glide(play.point(columns[7].card), () => {}, 1.6);
      },
      async () => {
        await hand.click(buttons[0]);
        await play.wait(1100);
      },
      async () => {
        await hand.to(columns[CAUSE].card);
        hand.press(true);
        await hand.glide(play.point(columns[EFFECT].card));
        hand.press(false);
        link();
        await play.wait(900);
      },
      async () => {
        await hand.drag(columns[CAUSE].card, [play.point(columns[EFFECT].card)[0] - wide() * 0.6, play.point(columns[CAUSE].card)[1]]);
        hand.show(false);
        await play.wait(700);
      },
    ],
  };
}
