// Older versions, the words of a day, the finished book, its password, and the end of the guide.
import { hue } from "../cloth.js";
import { appWindow, button, el, icon, shape, words } from "../draw.js";
import { PAGE } from "../story.js";

const BRAVE = ["Nobody ever found out who had sent the key. It lay on the step like a dead fish,", "kicked it into the sea."];
const SAME = ["on a Tuesday, when the ferry was not running. Clara", "It was heavier than it looked."];
const VERSIONS = [
  ["Before the brave idea", "Today, 09:30", ["The key came in an envelope without a stamp,", "turned it over in her palm."]],
  ["First draft", "3 March", ["There was a key, and it came", "did not like it at all."]],
];

export function snapshot({ play, hand, narrow, done }) {
  const { app, view } = appWindow("Write");
  const text = el("p"), head = el("h5"), legend = el("p.legend", {}, el("ins", "Added since"), el("del", "Removed since"));
  const scene = el("span.on", "A key without a door");
  const menu = el("div.menu", {}, el("button", "Rename"), el("button", "Duplicate"), el("button", {}, icon("camera"), "Take snapshot…"), el("button", "Move to trash"));
  const list = VERSIONS.map(([name, when], i) => el("button.version", { click: () => compare(i) }, icon("camera"), el("b", name), el("small", when)));
  const restore = button("rotate-ccw", "Restore this scene", bring, ".main");
  const side = el("div.kept", {}, el("div.chapter", {}, el("p", {}, el("i", "1"), "The Letter"), scene, el("span", "Ruth counts the cost")), menu,
    el("h5", "Kept versions"), ...list);
  view.append(side, el("div.desk", {}, el("div.paper-sheet", {}, el("h4", "A key without a door"), head, text), el("div.under", {}, legend, restore)));
  let chosen = null, state = "";

  const put = (kind, s) => words(s).map((w) => (typeof w === "string" ? w : (w.classList.add(kind), w)));
  /** `shown`: the brave text of today, one of the versions, or both with their differences. */
  function write(shown, version = 0) {
    state = shown;
    const old = VERSIONS[version][2], out = [];
    BRAVE.forEach((brave, i) => {
      if (shown !== "today") out.push(...put("old", old[i]));
      if (shown !== "version") out.push(...put("new", brave));
      out.push(...put("same", SAME[i]));
    });
    text.replaceChildren(...out);
    view.classList.toggle("compares", shown === "both");
  }
  function compare(i) {
    chosen = i;
    list.forEach((b, n) => {
      b.classList.toggle("on", n === i);
      b.setAttribute("aria-pressed", n === i);
    });
    head.textContent = `Today, and “${VERSIONS[i][0]}”`;
    write("both", i);
    text.getAnimations().forEach((a) => a.cancel());
    if (!play.still) for (const w of text.children) if (!w.classList.contains("same")) w.animate([{ opacity: 0 }, { opacity: 1 }], 420);
  }
  /** The words that go fall off the page, those that come back rise from below. */
  async function bring() {
    if (chosen === null || state !== "both") return;
    const version = chosen;
    state = "moving";
    restore.disabled = true;
    await swap(".new", () => write("version", version));
    head.textContent = "Today’s text is kept as a version, too.";
    if (version === 0) done();
    restore.disabled = false;
  }
  async function swap(gone, change) {
    if (!play.still) {
      [...text.querySelectorAll(gone)].forEach((w, i) =>
        w.animate([{ transform: "none", opacity: 1 }, { transform: `translate(${(i % 5) * 9 - 18}px, ${90 + (i % 3) * 30}px) rotate(${(i % 7) * 9 - 27}deg)`, opacity: 0 }],
          { duration: 620, delay: i * 18, easing: "cubic-bezier(.5, 0, .9, .5)", fill: "both" }));
      await play.wait(950);
    }
    const same = () => [...text.querySelectorAll(".same")], before = same().map((w) => w.getBoundingClientRect());
    change();
    if (play.still) return;
    same().forEach((w, i) => {
      const b = w.getBoundingClientRect();
      w.animate([{ transform: `translate(${before[i].left - b.left}px, ${before[i].top - b.top}px)` }, { transform: "none" }], { duration: 480, easing: "cubic-bezier(.4, 0, .1, 1)" });
    });
    [...text.querySelectorAll(gone === ".new" ? ".old" : ".new")].forEach((w, i) =>
      w.animate([{ transform: "translateY(16px)", opacity: 0 }, { transform: "none", opacity: 1 }], { duration: 420, delay: 240 + i * 45, easing: "ease-out", fill: "backwards" }));
    await play.wait(1300);
  }
  write("version");
  list[0].classList.add("waiting");
  return {
    app,
    first: () => list[0],
    ready: () => {
      list[0].classList.remove("waiting");
      write("today");
      head.textContent = "Today";
    },
    steps: [
      async () => {
        await hand.click(scene, () => menu.classList.add("on"));
        await play.wait(300);
        await hand.click(menu.children[2], () => menu.classList.remove("on"));
        view.classList.add("flash");
        await play.wait(300);
        list[0].classList.remove("waiting");
        hand.show(false);
        await play.wait(400);
        view.classList.remove("flash");
      },
      () => swap(".old", () => write("today")),
      async () => {
        await hand.click(list[0]);
        await play.wait(900);
      },
      async () => {
        await hand.click(restore);
        hand.show(false);
        await play.wait(2400);
      },
    ],
  };
}

const NOISE = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz0123456789+/=#%&§";

export function password({ play, hand, narrow, done }) {
  const { app, view } = appWindow("Settings");
  const lines = PAGE.slice(0, narrow ? 4 : 5).map((s) => el("p", s)), plain = lines.map((l) => l.textContent);
  const sheet = el("div.paper-sheet", {}, el("h4", "A key without a door"), ...lines), lock = el("div.lock", {}, icon("lock"));
  const shut = [...plain, "A key without a door"], all = [...lines, sheet.firstChild];
  const field = el("input", { type: "text", id: "secret", autocomplete: "off", autocapitalize: "off", spellcheck: "false", maxlength: 40, input: judge });
  const label = el("label", { for: "secret" }, "New password"), title = el("h4", "Protect this book with a password"), strong = el("p.strong", { "aria-live": "polite" });
  const go = button("lock", "Set password", act, ".main");
  const form = el("form", { submit: (e) => (e.preventDefault(), act()) }, title, label, field, strong, go);
  view.append(el("div.desk", {}, sheet, lock), form);
  let secret = null, busy = false;

  function judge() {
    const n = field.value.length;
    strong.textContent = secret !== null || !n ? "" : n < 8 ? "Easy to guess. Three or four unusual words are better." : n < 14 ? "Not bad. Longer is better." : n < 20 ? "Good" : "Very good";
  }
  /** Turns the letters into noise, or back; every one at a moment of its own. */
  function scramble(on) {
    const when = shut.map((s) => [...s].map((_, i) => (i / s.length) * 0.55 + Math.random() * 0.4));
    return play.run(1500, (t) => {
      all.forEach((l, n) => {
        l.textContent = [...shut[n]].map((c, i) => {
          const noise = on ? t > when[n][i] : t < when[n][i];
          return noise && c !== " " ? NOISE[Math.floor(Math.random() * NOISE.length)] : c;
        }).join("");
      });
    }, (t) => t);
  }
  async function act() {
    if (busy) return;
    if (!field.value) {
      strong.textContent = "Type a password first.";
      return field.focus();
    }
    if (secret !== null && field.value !== secret) {
      strong.textContent = "The password is not right. Try it again.";
      if (!play.still) form.animate([0, -7, 6, -4, 0].map((x) => ({ transform: `translateX(${x}px)` })), 320);
      return;
    }
    busy = true;
    if (secret === null) {
      secret = field.value;
      field.value = "";
      strong.textContent = "";
      view.classList.add("locked");
      sheet.setAttribute("aria-label", "The page is noise now.");
      await scramble(true);
      title.textContent = "This book has a password";
      label.textContent = "Type its password to open it.";
      go.replaceChildren(icon("lock-open"), "Open");
    } else {
      secret = null;
      field.value = "";
      view.classList.add("opens");
      await scramble(false);
      view.classList.remove("locked", "opens");
      title.textContent = "Protect this book with a password";
      label.textContent = "New password";
      go.replaceChildren(icon("lock"), "Set password");
      done();
    }
    busy = false;
  }
  const type = async (text) => {
    await hand.to(field, [0.3, 0.6]);
    await play.run(text.length * 60, (t) => {
      field.value = text.slice(0, Math.round(t * text.length));
      judge();
    }, (t) => t);
  };
  return {
    app,
    first: () => field,
    steps: [
      () => type("eleven waves, then one"),
      async () => {
        await hand.click(go);
        hand.show(false);
        await play.wait(2200);
      },
      async () => {
        await type("eleven waves, then one");
        await hand.click(go);
        hand.show(false);
        await play.wait(1900);
      },
    ],
  };
}

const LINES = "Eleven seconds, and the light came back. It passed over the table, the cold stove, the two chairs and the third one that nobody used. Ruth said nothing. Clara said nothing. Below them, the sea counted.".split(" ");
const GOAL = 500, BEFORE = GOAL - LINES.length;

export function goals({ play, hand, narrow, done }) {
  const { app, view } = appWindow("Progress");
  const text = el("p"), caret = el("i.caret");
  const paper = el("div.paper-sheet", { role: "button", tabindex: "0", "aria-label": "The page. Every key writes a few words.", click: () => write(3), keydown: typed }, el("p.before", "Outside, the lamp began its round. Clara counted the seconds until it came back, as she had done as a child."), text);
  text.append(caret);
  const count = el("b", String(BEFORE)), share = el("span", "93 % of the goal");
  const ring = shape("circle.full", { cx: 60, cy: 60, r: 50, pathLength: 1 });
  const today = el("div.today", {}, shape("svg", { viewBox: "0 0 120 120", "aria-hidden": "true" }, shape("circle", { cx: 60, cy: 60, r: 50 }), ring), el("div", {}, el("small", "Today"), count, el("small", "words")), share);
  const said = el("p.unseen", { "aria-live": "polite" });
  const weeks = narrow ? 26 : 46, year = shape("svg.year", { viewBox: `0 0 ${weeks * 14 + 2} 104`, "aria-hidden": "true" });
  const days = [];
  for (let i = 0; i < weeks * 7 - 2; i++) {
    // Made up, but like a real year: with good weeks, and with rests.
    const wave = Math.sin(i / 23) + Math.sin(i * 12.9898) * 1.3 + 0.7, level = Math.max(0, Math.min(4, Math.round(wave + 1)));
    const day = shape(`rect.l${level}`, { x: Math.floor(i / 7) * 14 + 2, y: (i % 7) * 14 + 4, width: 12, height: 12, rx: 2.5 });
    days.push(day);
    year.append(day);
  }
  days.at(-1).setAttribute("class", "now");
  view.append(el("div.desk", {}, paper), today, el("div.cloth-year", {}, el("h5", "Every day you write is woven in here"), year), said);
  let n = 0;

  function write(more) {
    if (n >= LINES.length) return;
    const next = LINES.slice(n, n + more);
    n += next.length;
    for (const w of next) {
      const e = el("span.word", w);
      caret.before(e, " ");
      if (!play.still) e.animate([{ opacity: 0, transform: "translateY(7px)", color: "#b98a1e" }, { opacity: 1, transform: "none", color: "#b98a1e", offset: 0.4 }, { opacity: 1, transform: "none" }], 900);
    }
    count.textContent = BEFORE + n;
    share.textContent = n < LINES.length ? `${Math.floor(((BEFORE + n) / GOAL) * 100)} % of the goal` : "your goal for the day is done";
    ring.style.setProperty("--full", (BEFORE + n - GOAL * 0.84) / (GOAL * 0.16));
    if (n === LINES.length) reached();
  }
  function reached() {
    view.classList.add("reached");
    days.at(-1).setAttribute("class", "l4 now");
    said.textContent = "500 of 500 words.";
    // A shine runs through the cloth, from today back to the first week.
    if (!play.still) days.forEach((d, i) => d.animate([{ opacity: 1 }, { opacity: 0.25 }, { opacity: 1 }], { duration: 520, delay: (weeks - Math.floor(i / 7)) * 22 + (i % 7) * 14 }));
    done();
  }
  function typed(e) {
    if (e.key === "Tab" || e.key === "Escape" || e.metaKey || e.ctrlKey || e.altKey || e.key === "Shift") return;
    e.preventDefault();
    write(e.repeat ? 1 : 3);
  }
  ring.style.setProperty("--full", (BEFORE - GOAL * 0.84) / (GOAL * 0.16));
  /** Writes so many words, one after the other. */
  async function slowly(words) {
    for (let i = 0; i < words; i++) {
      write(1);
      await play.wait(110);
    }
  }
  return {
    app,
    first: () => paper,
    steps: [
      async () => {
        await hand.click(paper, () => {}, [0.4, 0.6]);
        await slowly(24);
      },
      async () => {
        await slowly(12);
        hand.show(false);
        await play.wait(700);
      },
      async () => {
        await hand.to(year, [0.99, 0.6]);
        await play.wait(300);
        await hand.glide(play.point(year, [0.15, 0.6]), () => {}, 1.5);
        hand.show(false);
      },
    ],
  };
}

const FORMS = [
  ["word", "Word manuscript", "for agents and editors", "file-text", "Save Word document…"],
  ["read", "Word document", "for reading", "book-open", "Save Word document…"],
  ["epub", "E-book (EPUB)", "for Kindle, Kobo, Apple Books", "library", "Save e-book…"],
  ["pdf", "Print book (PDF)", "ready for the printer", "printer", "Save PDF…"],
  ["md", "Markdown", "for websites and other apps", "hash", "Save Markdown…"],
  ["txt", "Plain text", "only the words", "align-left", "Save text…"],
];
const TEXT = PAGE.slice(0, 4);

export function publish({ play, hand, narrow, done }) {
  const { app, view } = appWindow("Publish");
  const split = (s) => s.split(" ").flatMap((w) => [el("span.word", w), " "]);
  const head = el("p.head", ...split("The Letter")), lines = TEXT.map((s) => el("p", {}, ...split(s)));
  const top = el("small.top"), foot = el("small.foot"), ground = el("div.ground"), sheet = el("div.leaf", {}, ground, top, head, ...lines, foot);
  const all = [...sheet.querySelectorAll(".word")];
  const save = el("span.act.main"), saved = el("p.unseen", { "aria-live": "polite" });
  const cards = FORMS.map(([key, name, about, sign]) => el("button.form", { click: () => take(key), "aria-pressed": "false" }, icon(sign), el("b", name), el("small", about)));
  view.append(el("div.forms", { role: "group", "aria-label": "Forms of the book" }, ...cards), el("div.desk", {}, sheet), save, saved);
  let form = "word";
  const seen = new Set(["word"]);

  function dress(key) {
    form = key;
    sheet.className = `leaf ${key}`;
    top.textContent = { word: "Hart / THE SALT ROAD / 1", pdf: "" }[key] || "";
    foot.textContent = { epub: "Page 1 of 312 · 0 %", pdf: "7" }[key] || "";
    const i = FORMS.findIndex((f) => f[0] === key);
    save.textContent = FORMS[i][4];
    cards.forEach((c, n) => {
      c.classList.toggle("on", n === i);
      c.setAttribute("aria-pressed", n === i);
    });
  }
  /** Every word flies from its place in the old form to the one in the new form. */
  async function take(key) {
    if (key === form) return;
    seen.add(key);
    const size = parseFloat(getComputedStyle(sheet).fontSize);
    const moved = play.flip([ground], () => {
      const before = all.map((w) => w.getBoundingClientRect());
      dress(key);
      if (play.still) return;
      const scale = size / parseFloat(getComputedStyle(sheet).fontSize);
      all.forEach((w, i) => {
        const a = before[i], b = w.getBoundingClientRect();
        w.animate([{ transform: `translate(${a.left - b.left}px, ${a.top - b.top}px) scale(${scale})`, transformOrigin: "0 0" }, { transform: "none", transformOrigin: "0 0" }],
          { duration: 760, delay: i * 7, easing: "cubic-bezier(.5, 0, .1, 1)", fill: "backwards" });
      });
    }, { ms: 700, scale: true });
    saved.textContent = `${FORMS.find((f) => f[0] === key)[1]} is shown.`;
    await moved;
    if (!play.still) await play.wait(500);
    if (seen.has("epub") && seen.has("pdf")) done();
  }
  dress("word");
  return {
    app,
    first: () => cards[2],
    steps: [
      async () => {
        await hand.to(cards[0]);
        await play.wait(300);
        await hand.to(sheet, [0.6, 0.4]);
      },
      async () => {
        await hand.click(cards[2]);
        await play.wait(1700);
      },
      async () => {
        await hand.click(cards[3]);
        hand.show(false);
        await play.wait(1700);
      },
    ],
  };
}

/** The cloth with a thread for every lesson folds into a book. */
export function book({ play, woven, names }) {
  const all = woven.size === names.length;
  const half = (side) => el(`div.half.${side}`, {}, el("div.cover"), el("div.leaves"), ...names.map((name, i) => {
    // The thread parts into words; the last line of a page is short.
    const words = [3, 5, 2, 4, 6, 3].map((n, w) => el("i", { style: { "flex-grow": n + ((i * 5 + w * 3 + (side === "left" ? 1 : 4)) % 4) } }));
    return el(`p${woven.has(name) ? ".in" : ""}`, { style: { "--thread": hue(i), "--n": i } }, ...words.slice(0, i === names.length - 1 && side === "right" ? 3 : 6));
  }));
  const tome = el("div.tome", { "aria-hidden": "true" }, half("left"), half("right"));
  const words = el("div.closing", {}, el("p.big", all ? "Fifteen threads, one book." : `${woven.size} of ${names.length} threads are woven.`),
    el("p", all ? "That was the guide. The next one is yours." : "Play the lessons that are missing, and the cloth becomes a book."),
    all ? el("a.button", { href: "index.html#download" }, "Begin your book")
      : el("a.button", { href: `#${names.find((n) => !woven.has(n))}` }, "To the next thread", icon("arrow-right")));
  // Drawn by the first page: there its threads end in the same book.
  const bound = all ? el("img.bound", { src: "images/book.webp", width: 1560, height: 1176, alt: "" }) : "";
  const app = el("div.finale", {}, tome, bound, words);
  return {
    app,
    steps: [],
    ready: async () => {
      await play.wait(500);
      app.classList.add("woven");
      if (!all) return;
      await play.wait(1900);
      app.classList.add("folds");
      await play.wait(2300);
      app.classList.add("bookish");
    },
  };
}
