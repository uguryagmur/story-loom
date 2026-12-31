// Excel rows that become people, and the lines between people that change with the story.
import { appWindow, button, chip, el, face, icon, shape, tool } from "../draw.js";
import { COLORS, PEOPLE, SCENES } from "../story.js";

const FIELDS = ["Name", "Age", "Goal", "Secret"];
const ROWS = [
  ["c", "Clara Reed", "31", "Find the island", "Cannot swim"],
  ["r", "Ruth Reed", "26", "Sell the lighthouse", "She burned the last letter"],
  ["a", "Amos", "58", "Pay off the boat", "Knew their father"],
];

export function people({ stage, play, hand, done }) {
  const { app, view } = appWindow("World");
  const rows = ROWS.map(([, ...cells]) => el("tr", {}, ...cells.map((c) => el("td", el("span", c)))));
  const sheet = el("div.sheet", {}, el("p", {}, icon("table"), "Characters.xlsx"),
    el("table", {}, el("tr", {}, ...FIELDS.map((f) => el("th", el("span", f)))), ...rows));
  const go = button("", "Import", bring, ".main");
  const kind = el("p.kind", {}, "What the rows are:", el("b", "Characters"), go);
  const cards = ROWS.map(([key, name, ...values]) => {
    const fields = values.map((v, i) => el("p", {}, el("small", FIELDS[i + 1]), el("span.waiting", v)));
    const e = el("button.person.waiting", { style: { "--thread": COLORS[key] }, "aria-label": `Open the page of ${name}`, click: () => open(key) },
      face(key), el("b.waiting", name), ...fields);
    return { e, name: e.querySelector("b"), values: fields.map((f) => f.lastChild) };
  });
  const hint = el("p.hint", "Every row becomes a page here.");
  const page = el("div.sheet-page");
  page.inert = true;
  view.append(sheet, kind, el("div.people", {}, hint, ...cards.map((c) => c.e)), page);
  let brought = false;

  async function bring() {
    if (brought) return;
    brought = true;
    go.disabled = true;
    hint.classList.add("waiting");
    view.classList.add("brought");
    cards.forEach((c, i) => {
      const cells = [...rows[i].querySelectorAll("span")];
      play.wait(i * 330).then(() => c.e.classList.remove("waiting"));
      [c.name, ...c.values].forEach((to, n) => play.fly(cells[n], to, { ms: 780, after: i * 330 + n * 80, bow: 34 + n * 16 }));
    });
    await play.wait(1900);
    if (go === document.activeElement || document.activeElement === document.body) cards[1].e.focus({ preventScroll: true });
  }
  async function open(key) {
    if (!brought) return;
    const [, name, age, goal, secret] = ROWS.find((r) => r[0] === key), at = SCENES.flatMap((s, i) => (s.who.includes(key) ? [i] : []));
    const from = cards[ROWS.findIndex((r) => r[0] === key)].e;
    const strip = el("div.where", {}, ...SCENES.map((_, i) => el(`i${at.includes(i) ? ".on" : ""}`)));
    page.style.setProperty("--thread", COLORS[key]);
    const close = tool("x", "Close", () => shut(from));
    page.replaceChildren(close, face(key), el("h4", name), el("p.line", PEOPLE[key][1]),
      el("div.facts", {}, ...[["Age", age], ["Goal", goal], ["Secret", secret]].map(([k, v]) => el("p", {}, el("small", k), v))),
      el("small", "Where in the book"), strip, el("p.count", `${at.length} scenes, from “${SCENES[at[0]].title}” to “${SCENES[at.at(-1)].title}”`),
      el("small", "Most often with"), el("div", {}, ...ROWS.filter((r) => r[0] !== key).map((r) => chip(r[0], r[1]))));
    page.inert = false;
    page.classList.add("on");
    if (!stage.inert) close.focus({ preventScroll: true });
    if (!play.still) {
      const [a, b] = [from.getBoundingClientRect(), page.getBoundingClientRect()];
      page.animate([{ transform: `translate(${a.left - b.left}px, ${a.top - b.top}px) scale(${a.width / b.width}, ${a.height / b.height})`, opacity: 0.3 }, { transform: "none", opacity: 1 }],
        { duration: 460, easing: "cubic-bezier(.3, 0, .1, 1)" });
    }
    if (key === "r") done();
  }
  function shut(from) {
    page.classList.remove("on");
    page.inert = true;
    from.focus({ preventScroll: true });
  }
  return {
    app,
    first: () => go,
    keys: (e) => e.key === "Escape" && page.classList.contains("on") && (shut(cards[1].e), true),
    steps: [
      async () => {
        if (!play.still) sheet.animate([{ transform: "translate(30%, 60%) rotate(7deg)", opacity: 0 }, { transform: "none", opacity: 1 }], { duration: 800, easing: "cubic-bezier(.2, .8, .2, 1)" });
        await play.wait(1000);
        await hand.to(rows[0], [0.1, 0.6]);
        await hand.glide(play.point(rows[0], [0.9, 0.6]));
      },
      async () => {
        await hand.click(go);
        await play.wait(2100);
      },
      async () => {
        await hand.click(cards[0].e);
        hand.show(false);
        await play.wait(1200);
      },
    ],
  };
}

const PLACE = { t: [0.5, 0.13], c: [0.36, 0.45], r: [0.12, 0.3], a: [0.64, 0.45], d: [0.14, 0.82], n: [0.87, 0.28], o: [0.86, 0.8] };
// From, to, kind, label, and the first and last scene in which it holds, as the reader counts them.
const TIES = [
  ["t", "c", "family", "father"], ["t", "r", "family", "father"], ["c", "r", "family", "sisters", 1, 9], ["c", "r", "rival", "not speaking", 10, 19],
  ["c", "r", "family", "sisters", 20], ["a", "n", "family", "daughter"], ["c", "a", "friend", "trust", 4, 42], ["c", "a", "love", "in one boat", 43],
  ["r", "d", "other", "owes money", 5, 34], ["d", "c", "rival", "wants the map", 15], ["n", "o", "love", "in love", 25],
];
const KINDS = { family: ["Family", "home"], love: ["Love", "heart"], friend: ["Friend", "handshake"], rival: ["Rival", "swords"], other: ["Other", ""] };

export function relations({ stage, play, hand, narrow, done }) {
  const { app, view } = appWindow("Relations");
  const svg = shape("svg", { "aria-hidden": "true" }), signs = el("div.signs");
  const chart = el("div.chart", {}, svg, signs), news = chart.appendChild(el("div.news", { "aria-live": "off" }));
  const folk = Object.keys(PLACE).map((k) => el("div.who", { style: { "--thread": COLORS[k] } }, face(k), el("b", narrow ? PEOPLE[k][0].split(" ")[k === "d" ? 1 : 0] : PEOPLE[k][0])));
  signs.append(...folk);
  const ties = TIES.map(([a, b, kind, label, from = 1, to = SCENES.length]) => {
    const lines = shape(`g.tie.${kind}`, {}, shape("path"), kind === "family" ? shape("path") : "");
    const sign = el(`span.sign.${kind}`, {}, KINDS[kind][1] ? icon(KINDS[kind][1]) : "", label);
    svg.append(lines);
    signs.prepend(sign);
    return { a, b, kind, label, from, to, lines, sign };
  });
  const range = el("input", { type: "range", min: 1, max: SCENES.length, value: 1, "aria-label": "Moment of the story", input: () => (stop(), at(+range.value)) });
  const name = el("b"), start = tool("play", "Play", () => (playing ? stop() : go()), ".gold");
  const player = el("div.player", {}, tool("skip-back", "Previous scene", () => (stop(), at(now - 1))), start, tool("skip-forward", "Next scene", () => (stop(), at(now + 1))), range, name);
  view.append(chart, el("div.legend", { "aria-hidden": "true" }, ...Object.entries(KINDS).map(([k, [n, sign]]) => el(`span.${k}`, {}, sign ? icon(sign) : "", n))), player);
  let now = 1, playing = 0;

  function placed() {
    const [w, h] = [chart.clientWidth, chart.clientHeight];
    svg.setAttribute("viewBox", `0 0 ${w} ${h}`);
    const near = narrow ? { t: [0.52, 0.1], r: [0.12, 0.23], c: [0.3, 0.47], a: [0.7, 0.5], n: [0.86, 0.2], d: [0.14, 0.72], o: [0.86, 0.7] } : {};
    const spot = (k) => (([x, y]) => [x * w, y * h])(near[k] || PLACE[k]);
    Object.keys(PLACE).forEach((k, i) => (folk[i].style.transform = `translate(${spot(k)[0]}px, ${spot(k)[1]}px) translate(-50%, -19px)`));
    for (const t of ties) {
      const [[ax, ay], [bx, by]] = [spot(t.a), spot(t.b)], far = Math.hypot(bx - ax, by - ay), [dx, dy] = [(bx - ax) / far, (by - ay) / far];
      const point = (along, side) => `${(ax + dx * along - dy * side).toFixed(1)} ${(ay + dy * along + dx * side).toFixed(1)}`;
      const R = 25, [one, two] = t.lines.children;
      if (t.kind === "rival") {
        let d = `M${point(R, 0)}`;
        for (let s = R + 4; s < far - R; s += 4) d += `L${point(s, 3.2 * Math.sin((s - R) / 2.7))}`;
        one.setAttribute("d", d);
      } else {
        one.setAttribute("d", `M${point(R, two ? 2 : 0)}L${point(far - R, two ? 2 : 0)}`);
        two?.setAttribute("d", `M${point(R, -2)}L${point(far - R, -2)}`);
      }
      t.sign.style.transform = `translate(${(ax + bx) / 2}px, ${(ay + by) / 2}px) translate(-50%, -50%)`;
    }
    at(now);
  }
  function at(scene) {
    const before = now;
    now = Math.min(Math.max(scene, 1), SCENES.length);
    range.value = now;
    range.style.setProperty("--at", `${((now - 1) / (SCENES.length - 1)) * 100}%`);
    range.setAttribute("aria-valuetext", `Scene ${now}, ${SCENES[now - 1].title}`);
    name.textContent = `${now} · ${SCENES[now - 1].title}`;
    const said = [];
    for (const t of ties) {
      const on = now >= t.from && now <= t.to, was = before >= t.from && before <= t.to;
      t.lines.classList.toggle("on", on);
      t.sign.classList.toggle("on", on);
      if (on !== was) said.push(el(`p${on ? "" : ".over"}`, {}, el("small", on ? "New" : "Over"), `${PEOPLE[t.a][0]} and ${PEOPLE[t.b][0]}: ${t.label}`));
    }
    if (said.length) news.replaceChildren(...said);
    news.classList.toggle("on", said.length > 0 || (news.childElementCount > 0 && Math.abs(now - before) < 3));
    Object.keys(PLACE).forEach((k, i) => folk[i].classList.toggle("here", SCENES[now - 1].who.includes(k)));
    chart.classList.toggle("boat", now >= 43);
    if (now >= 43) done();
  }
  const face_ = (playing_) => start.replaceChildren(icon(playing_ ? "pause" : "play"));
  function stop() {
    playing = 0;
    face_(false);
    start.setAttribute("aria-label", "Play");
  }
  async function go(until = SCENES.length, each = 140) {
    if (now >= SCENES.length) at(1);
    const mine = (playing = Date.now() + Math.random());
    face_(true);
    start.setAttribute("aria-label", "Pause");
    while (playing === mine && now < until) {
      await play.wait(each);
      if (playing !== mine) return;
      // The news can be read: the story rests for a moment where something turns.
      at(now + 1);
      if (TIES.some((t) => t[4] === now)) await play.wait(700);
    }
    if (playing === mine) stop();
  }
  const trust = ties.find((t) => t.label === "trust");
  return {
    app,
    placed,
    first: () => start,
    keys: (e) => {
      if (!stage.contains(document.activeElement) || e.metaKey || e.ctrlKey) return false;
      if (e.key === " " && document.activeElement?.tagName !== "BUTTON") return start.click(), true;
      const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
      if (by && document.activeElement !== range) return stop(), at(now + by), true;
    },
    steps: [
      async () => {
        const [a, b] = [folk[1], folk[3]].map((e) => e.firstChild);
        await hand.to(a);
        hand.press(true);
        await hand.glide(play.point(b), () => {}, 1.3);
        hand.press(false);
        trust.lines.classList.add("on");
        trust.sign.classList.add("on");
        await play.wait(700);
      },
      async () => {
        await hand.click(start, () => go(10, 230));
        await play.wait(3300);
      },
      async () => {
        await go(20, 150);
        await go(43, 85);
        await play.wait(1000);
        hand.show(false);
      },
    ],
  };
}
