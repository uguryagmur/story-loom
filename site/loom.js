// The small loom to try: a made-up trilogy, the same one as in the pictures of the app.
// Without JavaScript the page shows only the picture below it.
(() => {
  const demo = document.querySelector(".loom-demo");
  // [key, name, who that is], from top to bottom as they lie on the loom.
  const PEOPLE = [
    ["e", "Clara Reed", "Mapmaker"],
    ["s", "Ruth Reed", "Her younger sister"],
    ["i", "Amos", "Ferry captain"],
    ["h", "Dr Holt", "Collector of charts"],
    ["f", "Thomas Reed", "The father, gone for eight years"],
    ["m", "Hannah", "Keeper of the archive"],
    ["c", "Grant", "Customs officer"],
    ["n", "Nell", "Amos's daughter"],
    ["a", "Aunt Margaret", "Knows more than she says"],
    ["k", "Owen", "Diver"],
    ["v", "Viola Holt", "Her father's accountant"],
    ["o", "Old Walter", "The last lamp keeper"],
  ];
  const PLOTLINES = [
    ["M", "The missing island"],
    ["S", "The sisters"],
    ["D", "The debt"],
    ["A", "The archive"],
    ["H", "Holt's collection"],
    ["L", "Nell and Owen"],
  ];
  const PLACES = {"l": "The lighthouse", "k": "Redcliff harbour", "o": "Open sea", "a": "The archive", "i": "The island", "h": "Holt House", "d": "The drowned village"};
  const BOOKS = [
    ["The Salt Road", [
      ["The Letter", [["A key without a door", "esa", "l", "MS", 1900], ["Ruth counts the cost", "sea", "l", "SD", 1400], ["The map in the stove", "e", "l", "M", 900]]],
      ["Redcliff", [["The ferry captain", "ein", "k", "M", 2100], ["An offer", "shv", "k", "DH", 1700], ["Papers, please", "sc", "k", "D", 1100]]],
      ["The Archive", [["Hannah opens a drawer", "me", "a", "AM", 1600], ["Two signatures", "emh", "a", "AH", 1800], ["What the father wrote", "fm", "a", "A", 2300]]],
      ["Sisters", [["The quarrel on the stairs", "se", "l", "S", 2000], ["What Ruth burned", "sf", "l", "S", 1200], ["Aunt Margaret's tea", "ase", "l", "SA", 1300]]],
      ["Eleven Waves", [["Clara goes on board", "ei", "o", "M", 1500], ["The big one", "ie", "o", "M", 1900], ["A light behind them", "ihv", "o", "MH", 1000]]],
      ["The Chase", [["Grant makes a call", "ch", "k", "DH", 900], ["Ruth follows", "scn", "k", "DS", 1400], ["Fog", "ei", "o", "M", 1700]]],
      ["Low Tide", [["One hour a day", "eih", "i", "MD", 2200], ["The door", "es", "i", "MS", 1800], ["The room below", "esf", "i", "MSA", 2600]]],
    ]],
    ["The Drowned Map", [
      ["After the Tide", [["Nobody believes them", "esc", "k", "M", 1500], ["Holt sends flowers", "sv", "l", "DH", 1200], ["Nell finds a coin", "ni", "k", "L", 1000]]],
      ["The Diver", [["Owen goes down", "kn", "o", "L", 1900], ["Roofs under water", "kne", "d", "LM", 2400], ["Bad air", "nk", "d", "L", 1300]]],
      ["Holt House", [["Forty clocks", "eh", "h", "H", 2000], ["Viola's ledger", "vs", "h", "HD", 1700], ["The empty frame", "vh", "h", "H", 1100]]],
      ["The Second Archive", [["A shelf that is not there", "mo", "a", "A", 1600], ["Old Walter talks", "om", "l", "A", 2100], ["Hannah lies", "me", "a", "AM", 1200]]],
      ["Paid in Salt", [["Ruth signs", "svh", "h", "DHS", 1500], ["The ferry is sold", "in", "k", "DL", 1800], ["Clara finds out", "es", "l", "SD", 2200]]],
      ["Below", [["The bell in the church", "ken", "d", "ML", 2500], ["What Thomas hid", "fo", "d", "A", 1900], ["The rope", "nk", "d", "L", 1000]]],
      ["Storm Warning", [["Everyone leaves", "ic", "k", "D", 1300], ["Clara stays", "eo", "l", "MS", 1600], ["The lamp goes out", "oea", "l", "MA", 2300]]],
    ]],
    ["The Last Lamp", [
      ["Dark Coast", [["Eleven ships", "ci", "o", "D", 1400], ["Ruth lights a fire", "sa", "l", "S", 1100], ["A name in the log", "eo", "l", "A", 0]]],
      ["The Auction", [["Lot 41", "hve", "h", "HM", 1900], ["Viola raises her hand", "vhs", "h", "HD", 800], ["The wrong map", "eh", "h", "HM", 0]]],
      ["Thomas", [["The man on the pier", "fsea", "k", "SA", 600], ["Eight years", "fe", "l", "SA", 0]]],
      ["The Way Back", [["All in one boat", "iesnk", "o", "MLS", 0], ["The drowned bell rings", "ken", "d", "ML", 0], ["Holt alone", "h", "i", "H", 0]]],
      ["The Last Lamp", [["High water", "esih", "i", "MSDH", 0], ["Light", "seofm", "l", "MSA", 0]]],
    ]],
  ];
  // Scenes by their number: from, to, why.
  const LINKS = [
    [0, 19, "The key"], [4, 33, "The debt comes due"], [10, 44, "The burned letter"], [23, 25, "The coin"],
    [30, 42, "The missing shelf"], [36, 50, "The bell"], [41, 54, "The lamp"],
  ];
  const NOTES = [
    [1, 32, "Ruth lies"], [7, 7, "Who has the map?"], [12, 26, "Winter"], [18, 20, "Check the tide tables"],
    [33, 46, "Viola changes sides"], [37, 37, "Thomas is alive"], [42, 54, "Told backwards?"],
  ];
  const ORDER = "mofesainkvhc";
  const COLORS = {
    e: "#E9C46F", s: "#EB907B", i: "#82B4EA", h: "#C3A0DE", f: "#6CC9A2", m: "#A9C86A",
    c: "#A9B4C0", n: "#EE9DBC", a: "#E3A869", k: "#62C8D2", v: "#D98FE0", o: "#D8D0B4",
    M: "#E9C46F", S: "#EB907B", D: "#82B4EA", A: "#C3A0DE", H: "#A9B4C0", L: "#EE9DBC",
    l: "#E9C46F",
  };
  const PLACE_COLORS = { l: "#B99343", k: "#3F7D9E", o: "#2F6C74", a: "#7A619B", i: "#4C9270", h: "#8D5349", d: "#56638F" };

  const scenes = [], books = [];
  for (const [book, chapters] of BOOKS) {
    books.push({ name: book, from: scenes.length });
    for (const [chapter, list] of chapters) {
      list.forEach(([title, who, place, lines, words], i) => {
        scenes.push({ title, who, place, lines, words, book, chapter, opens: i === 0, begins: i === 0 && chapter === chapters[0][0] });
      });
    }
  }
  const people = Object.fromEntries(PEOPLE.map(([key, name, about]) => [key, { key, name, about, color: COLORS[key], at: [] }]));
  scenes.forEach((s, i) => [...s.who].forEach((key) => people[key].at.push(i)));

  const ROW = 25, NEAR = 11;
  const TOP = 34;
  const LAYERS = [
    { id: "notes", name: "Notes", on: true, paint: notes },
    { id: "plotlines", name: "Plotlines", on: false, paint: plotlines },
    { id: "characters", name: "Characters", on: true, paint: characters },
    { id: "places", name: "Places", on: false, paint: places },
    { id: "links", name: "Cause and effect", on: false, paint: links },
    { id: "rhythm", name: "Rhythm", on: true, paint: rhythm },
  ];

  const svg = demo.querySelector("svg"), scroller = demo.querySelector(".loom-scroll");
  const card = demo.querySelector(".loom-card"), status = demo.querySelector(".loom-status");
  const hint = status.textContent;
  let xs = [], step = 0, width = 0, pinned = null, shown = null;

  function make(parent, name, attributes = {}, text) {
    const e = document.createElementNS("http://www.w3.org/2000/svg", name);
    for (const [key, value] of Object.entries(attributes)) e.setAttribute(key, value);
    if (text) e.textContent = text;
    parent.append(e);
    return e;
  }
  const label = (g, x, y, text, more = {}) => make(g, "text", { x, y, ...more }, text);
  /** Marks what belongs to scenes, so that it can dim with the people who are not in it. */
  const ofScene = (i, more) => ({ "data-who": scenes[i].who, ...more });

  function notes(g) {
    const lanes = [];
    for (const [from, to, title] of NOTES) {
      const x = xs[from], end = Math.max(xs[to], x + 18 + title.length * 6.6);
      let lane = lanes.findIndex((e) => e < x - 8);
      if (lane < 0) lane = lanes.length;
      lanes[lane] = end;
      const y = 8 + lane * 26;
      if (to > from) make(g, "path", { d: `M${x} ${y}H${xs[to]}`, class: "note-span" });
      make(g, "path", { d: `M${x} ${y + 18}V${y}h9l-3 3.5 3 3.5h-9`, class: "note-flag" });
      label(g, x + 13, y + 15, title);
    }
    return lanes.length * 26 + 14;
  }
  function plotlines(g) {
    PLOTLINES.forEach(([key, name], row) => {
      const y = 12 + row * 19, at = scenes.flatMap((s, i) => (s.lines.includes(key) ? [i] : []));
      make(g, "path", { d: `M${xs[at[0]]} ${y}H${xs[at.at(-1)]}`, stroke: COLORS[key], class: "plot" });
      for (const i of at) make(g, "circle", ofScene(i, { cx: xs[i], cy: y, r: 4, fill: COLORS[key] }));
      label(g, xs[at[0]] - 11, y + 4, name, { "text-anchor": "end" });
    });
    return PLOTLINES.length * 19 + 16;
  }
  function characters(g) {
    const home = (key) => 26 + ORDER.indexOf(key) * ROW;
    scenes.forEach((s) => {
      const group = [...s.who].sort((a, b) => home(a) - home(b));
      const half = ((group.length - 1) * NEAR) / 2;
      const mean = group.reduce((sum, key) => sum + home(key), 0) / group.length;
      s.y = Object.fromEntries(group.map((key, n) => [key, mean - half + n * NEAR]));
      s.span = [mean - half, mean + half];
    });
    for (const key of ORDER) {
      const { at, color, name } = people[key];
      const thread = make(g, "g", { class: "thread", "data-key": key, stroke: color });
      const here = at.map((i) => [xs[i], scenes[i].y[key], i]);
      // Close scenes are tied directly; for a long absence the thread goes home, and thin.
      const [x, y] = here[0], bend = Math.max(xs[0] - 14, x - step * 1.3);
      let away = `M${xs[0] - 26} ${home(key)}H${bend}C${(bend + x) / 2} ${home(key)} ${(bend + x) / 2} ${y} ${x} ${y}`;
      let close = `M${x - 1} ${y}H${x}`;
      for (let n = 1; n < here.length; n++) {
        const [[ax, ay, a], [bx, by, b]] = [here[n - 1], here[n]];
        if (b - a <= 3) {
          const m = (ax + bx) / 2;
          close += `C${m} ${ay} ${m} ${by} ${bx} ${by}`;
        } else {
          const y = home(key), r = step * 1.3;
          away += `M${ax} ${ay}C${ax + r / 2} ${ay} ${ax + r / 2} ${y} ${ax + r} ${y}H${bx - r}C${bx - r / 2} ${y} ${bx - r / 2} ${by} ${bx} ${by}`;
          close += `M${bx} ${by}`;
        }
      }
      close += `h${step * 0.4}`;
      make(thread, "path", { d: away, class: "away" });
      make(thread, "path", { d: close, class: "gap" });
      make(thread, "path", { d: close, class: "yarn" });
      label(thread, xs[0] - 34, home(key) + 4, name, { "text-anchor": "end", fill: color });
    }
    scenes.forEach((s, i) => {
      const [from, to] = s.span;
      make(g, "rect", ofScene(i, { x: xs[i] - 3.5, y: from - 5, width: 7, height: to - from + 10, rx: 3.5, class: "knot" }));
    });
    return ORDER.length * ROW + 22;
  }
  function places(g) {
    for (let i = 0; i < scenes.length;) {
      let to = i;
      while (scenes[to + 1]?.place === scenes[i].place && !scenes[to + 1].begins) to++;
      const { place } = scenes[i];
      for (let n = i; n <= to; n++) {
        make(g, "rect", ofScene(n, { x: xs[n] - step / 2 + 1, y: 4, width: n < to ? xs[n + 1] - xs[n] + 1 : step - 2, height: 22, fill: PLACE_COLORS[place] }));
      }
      i = to + 1;
    }
    let x = xs[0] - step / 2 + 1;
    for (const [key, name] of Object.entries(PLACES)) {
      make(g, "rect", { x, y: 36, width: 11, height: 11, rx: 2, fill: PLACE_COLORS[key] });
      label(g, x + 17, 46, name);
      x += 42 + name.length * 6.8;
    }
    return 64;
  }
  function links(g) {
    for (const [from, to, why] of LINKS) {
      const a = xs[from], b = xs[to], deep = 14 + (to - from) * 1.7;
      make(g, "path", { d: `M${a} 4C${a} ${4 + deep * 1.33} ${b} ${4 + deep * 1.33} ${b} 4`, class: "link" });
      make(g, "circle", { cx: a, cy: 4, r: 3, class: "cause" });
      make(g, "path", { d: `M${b - 4} 9L${b} 2L${b + 4} 9`, class: "effect" });
      label(g, (a + b) / 2, 20 + deep, why, { "text-anchor": "middle" });
    }
    return 106;
  }
  function rhythm(g) {
    scenes.forEach((s, i) => {
      const high = Math.max(2, (s.words / 2600) * 46);
      const color = s.words ? people[s.who[0]].color : "#5B7468";
      make(g, "rect", ofScene(i, { x: xs[i] - step * 0.33, y: 52 - high, width: step * 0.66, height: high, rx: 1.5, fill: color }));
    });
    return 58;
  }

  function build() {
    width = Math.max(1080, scroller.clientWidth);
    svg.replaceChildren();
    const start = 134, breaks = scenes.reduce((n, s, i) => n + (i ? (s.begins ? 1.4 : s.opens ? 0.35 : 0) : 0), 0);
    step = (width - start - 26) / (scenes.length - 1 + breaks);
    let x = start;
    xs = scenes.map((s, i) => (i ? (x += step * (1 + (s.begins ? 1.4 : s.opens ? 0.35 : 0))) : x));
    const axis = make(svg, "g", { class: "axis" });
    for (const book of books) {
      const at = xs[book.from] - step * 0.9;
      if (book.from) make(axis, "path", { d: `M${at} 8V2000` });
      label(axis, book.from ? at + 12 : xs[0] - 6, 20, book.name);
    }
    for (const layer of LAYERS) {
      layer.g = make(svg, "g", { class: `layer ${layer.id}` });
      layer.height = layer.paint(layer.g);
    }
    arrange();
    focus(pinned);
  }
  function arrange() {
    let y = TOP;
    for (const layer of LAYERS) {
      layer.y = y;
      layer.g.style.transform = `translateY(${y}px)`;
      layer.g.classList.toggle("off", !layer.on);
      if (layer.on) y += layer.height;
    }
    svg.setAttribute("viewBox", `0 0 ${width} ${y}`);
    svg.style.width = `${width}px`;
    svg.style.height = `${y}px`;
  }

  function focus(key) {
    if (key === shown && key !== pinned) return;
    shown = key;
    svg.classList.toggle("focused", Boolean(key));
    for (const e of svg.querySelectorAll("[data-who]")) e.classList.toggle("lit", Boolean(key) && e.dataset.who.includes(key));
    for (const e of svg.querySelectorAll("[data-key]")) e.classList.toggle("lit", e.dataset.key === key);
    for (const b of names.children) {
      b.classList.toggle("lit", b.dataset.key === key);
      b.setAttribute("aria-pressed", b.dataset.key === pinned);
    }
    if (!key) { status.textContent = hint; return; }
    const { name, about, at } = people[key];
    const [first, last] = [scenes[at[0]], scenes[at.at(-1)]];
    status.textContent = `${name}. ${about}. In ${at.length} of ${scenes.length} scenes, from “${first.title}” to “${last.title}”.`;
  }

  function point(event) {
    const box = svg.getBoundingClientRect(), x = event.clientX - box.left, y = event.clientY - box.top;
    let i = 0;
    xs.forEach((at, n) => { if (Math.abs(at - x) < Math.abs(xs[i] - x)) i = n; });
    if (Math.abs(xs[i] - x) > step || y < TOP) return leave();
    const s = scenes[i], weave = LAYERS.find((l) => l.id === "characters");
    const near = weave.on && [...s.who].find((key) => Math.abs(s.y[key] + weave.y - y) < NEAR / 2 + 1);
    focus(near || pinned);
    const people_ = [...s.who].map((key) => people[key].name).join(", ");
    const lines = [s.title, `${s.book}, ${s.chapter}`, people_, `${PLACES[s.place]}, ${s.words ? `${s.words.toLocaleString("en")} words` : "not written yet"}`];
    card.replaceChildren(...lines.map((text) => Object.assign(document.createElement("span"), { textContent: text })));
    card.hidden = false;
    const wrap = demo.querySelector(".loom-frame").getBoundingClientRect();
    const left = Math.min(Math.max(8, event.clientX - wrap.left + 18), wrap.width - card.offsetWidth - 8);
    const flip = event.clientX - wrap.left + 18 + card.offsetWidth > wrap.width - 8;
    card.style.left = `${flip ? Math.max(8, event.clientX - wrap.left - card.offsetWidth - 18) : left}px`;
    card.style.top = `${Math.min(event.clientY - wrap.top + 16, wrap.height - card.offsetHeight - 8)}px`;
  }
  function leave() {
    card.hidden = true;
    focus(pinned);
  }

  const switches = demo.querySelector(".loom-layers"), names = demo.querySelector(".loom-names");
  function button(parent, text, click) {
    const b = Object.assign(document.createElement("button"), { type: "button", textContent: text });
    b.addEventListener("click", () => click(b));
    parent.append(b);
    return b;
  }
  for (const layer of LAYERS) {
    const b = button(switches, layer.name, () => {
      layer.on = !layer.on;
      b.setAttribute("aria-pressed", layer.on);
      arrange();
    });
    b.setAttribute("aria-pressed", layer.on);
  }
  for (const { key, name, color } of PEOPLE.map(([key]) => people[key])) {
    const b = button(names, name, () => {
      pinned = pinned === key ? null : key;
      focus(pinned);
    });
    b.dataset.key = key;
    b.style.setProperty("--thread", color);
    b.addEventListener("pointerenter", (e) => { if (e.pointerType === "mouse") focus(key); });
    b.addEventListener("pointerleave", () => focus(pinned));
  }
  svg.addEventListener("pointermove", point);
  svg.addEventListener("pointerdown", point);
  svg.addEventListener("pointerleave", leave);
  demo.hidden = false;
  build();
  let last = scroller.clientWidth;
  new ResizeObserver(() => {
    if (scroller.clientWidth !== last) { last = scroller.clientWidth; build(); }
  }).observe(scroller);
})();
