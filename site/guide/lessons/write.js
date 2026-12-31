// The page: how a Word file comes in, the screen to write on, what a page can hold besides sentences,
// and the comments and changes beside it.
import { appWindow, binder, button, chip, el, face, icon, tool, wait, words } from "../draw.js";
import { drag, within } from "../play.js";
import { CHAPTERS, PAGE } from "../story.js";

export function word({ stage, play, hand, done }) {
  const { app, view } = appWindow("Write");
  const found = [...CHAPTERS.slice(0, 4), ["Old notes, do not read", []]];
  const list = binder(CHAPTERS.slice(0, 4), -1);
  const places = [...list.children].map(wait);
  const zone = el("div.zone", icon("arrow-up-from-line"), el("b", "Drop a file here"), el("span", "Word, Excel, Markdown or text"));
  const out = new Set();
  const rows = found.map(([name, scenes], i) => {
    const leave = tool("x", `Leave this chapter out: ${name}`, () => {
      if (out.has(i)) out.delete(i);
      else out.add(i);
      row.classList.toggle("out", out.has(i));
    });
    const row = el("div.found", {}, el("i", `${i + 1}`), el("b", name), el("span", scenes.length ? `${scenes.length} scenes` : "8 words"), leave);
    row.leave = leave;
    return wait(row);
  });
  const go = button("", "Import", bring, ".main");
  const report = el("div.report", {}, el("h4", "This is what was found"), ...rows, go);
  report.inert = true;
  view.append(list, el("div.desk", {}, zone, report));
  const doc = el("button.document", { "aria-label": "The Salt Road.docx. Enter drops it onto the window.", click: (e) => e.detail || open() },
    el("i"), el("i"), el("i"), el("i"), el("b", "The Salt Road.docx"));
  let state = "waiting";
  drag(doc, stage, {
    move: (x, y, dx, dy) => {
      doc.style.transform = `translate(${dx}px, ${dy}px) rotate(${Math.max(-8, 5 - Math.abs(dx) / 14)}deg)`;
      zone.classList.toggle("over", within(stage, view, x, y));
    },
    end: (x, y, gone) => {
      if (!gone && within(stage, view, x, y)) return open();
      zone.classList.remove("over");
      doc.style.transform = "";
    },
    tap: open,
  });
  stage.append(doc);

  async function open() {
    if (state !== "waiting") return;
    state = "open";
    zone.classList.add("over");
    await play.flip([doc], () => {
      doc.style.transform = "";
      doc.classList.add("landed");
    }, { ms: 380 });
    report.classList.add("on");
    // The chapters come out of the document one after the other.
    const strip = [...doc.querySelectorAll("i")];
    rows.forEach((row, i) => play.fly(strip[i % 4], row, { ms: 620, after: i * 130, bow: 40 + i * 14 }));
    doc.classList.add("empty");
    await play.wait(620 + rows.length * 130);
    report.inert = false;
    if (doc === document.activeElement) go.focus({ preventScroll: true });
    doc.disabled = true;
  }
  async function bring() {
    if (state !== "open") return;
    state = "done";
    doc.classList.add("gone");
    const kept = rows.filter((_, i) => !out.has(i) && i < 4);
    rows.forEach((row, i) => out.has(i) && row.classList.add("waiting"));
    kept.forEach((row, i) => play.fly(row, places[rows.indexOf(row)], { ms: 900, after: i * 170, bow: 110 }));
    report.classList.add("sent");
    await play.wait(900 + kept.length * 170);
    zone.classList.remove("over");
    zone.replaceChildren(icon("check"), el("b", "It is in your book"), el("span", "If something is not right, one undo takes the whole import back."));
    report.classList.remove("on");
    done();
  }
  return {
    app,
    first: () => doc,
    steps: [
      async () => {
        await hand.drag(doc, view, [0.62, 0.45]);
        await play.wait(1300);
      },
      () => hand.click(rows[4].leave),
      async () => {
        await hand.click(go);
        await play.wait(1700);
        hand.show(false);
      },
    ],
  };
}

export function write({ play, hand, narrow, done }) {
  const { app, view, bar } = appWindow("Write");
  const list = binder(CHAPTERS.slice(0, narrow ? 3 : 5));
  const last = el("p.last", "Eleven. It had always been ");
  const typed = el("span.typed", { role: "textbox", "aria-label": "The last sentence: Eleven. It had always been", contenteditable: "true", spellcheck: "false", input: check });
  last.append(typed);
  const paper = el("div.paper-sheet", {}, el("h4", "A key without a door"), ...[0, 1, 2, 3].map((i) => el("p", PAGE[i])), last);
  const details = el("div.inspector", {},
    el("h5", "Synopsis"), el("p", "A key comes in the post, and Clara knows the hand."),
    el("h5", "Point of view"), chip("c", "Clara Reed"),
    el("h5", "Characters"), chip("c", "Clara Reed"), chip("r", "Ruth Reed"), chip("m", "Aunt Margaret"),
    el("h5", "Place"), chip("a", "The lighthouse"));
  const beside = el("div.aside", {}, el("header", {}, face("r"), el("b", "Ruth Reed"), tool("x", "Close this side", () => open(false))),
    el("p", "Her younger sister, 26"), el("h5", "Goal"), el("p", "Sell the lighthouse"), el("h5", "Secret"), el("p", "She burned the last letter"));
  const split = tool("columns-2", "Show something beside it", () => open(!view.classList.contains("split")));
  const focus = tool("maximize", "Focus mode", () => alone(!app.classList.contains("alone")));
  bar.append(split, focus);
  view.append(list, el("div.desk", {}, paper), details, beside);

  function open(on) {
    view.classList.toggle("split", on);
    split.classList.toggle("on", on);
  }
  function alone(on) {
    app.classList.toggle("alone", on);
    focus.classList.toggle("on", on);
    focus.setAttribute("aria-pressed", on);
    if (on && !app.inert) typed.focus({ preventScroll: true });
    check();
  }
  function check() {
    if (app.classList.contains("alone") && typed.textContent.trim().length > 2) done();
  }
  const show = async (e, ms = 850) => {
    await hand.to(e, [0.5, 0.35]);
    e.classList.add("lit");
    await play.wait(ms);
    e.classList.remove("lit");
  };
  return {
    app,
    first: () => focus,
    keys: (e) => {
      if (e.key === "Escape" && app.classList.contains("alone")) return alone(false), true;
      if (e.key.toLowerCase() === "f" && e.shiftKey && (e.metaKey || e.ctrlKey)) return alone(!app.classList.contains("alone")), true;
    },
    steps: [
      async () => {
        for (const e of [list, paper, details]) if (e.offsetWidth) await show(e);
      },
      async () => {
        await hand.click(focus);
        hand.show(false);
        await play.wait(700);
        await play.type(typed, "twelve.", 110);
        await play.wait(700);
        alone(false);
      },
      async () => {
        await hand.click(split);
        await play.wait(1200);
      },
    ],
  };
}

const TIDES = [["Tide", "Path", "Lamp"], ["Low", "open", "05:12"], ["High", "closed", "11:20"], ["Low", "open", "17:41"], ["High", "closed", "23:55"], ["Spring", "never", "00:30"]];
const COLUMNS = 6, ROWS = 5;

export function extras({ play, hand, done }) {
  const { app, view } = appWindow("Write");
  const styles = ["Body text", "Heading 1", "Quote"], screen = ["Scene heading", "Action", "Name", "Parenthetical", "Dialogue", "Transition"];
  const style = el("button.act.style", { click: () => toggle(list) }, el("span", "Body text"), icon("chevron-down"));
  const list = el("div.menu.styles", {}, ...styles.map((s) => el("button", { click: () => screenplay(false) }, s)), el("h5", "Screenplay"),
    ...screen.map((s) => el("button", { click: () => screenplay(true) }, s)));
  const note = tool("superscript", "Footnote", footnote), grid = tool("table", "Table", () => toggle(sizes));
  const size = el("p", "Columns × rows");
  const cells = [];
  const sizes = el("div.menu.sizes", { role: "group", "aria-label": "Size of the table", keydown: steer }, size);
  const board = el("div.squares");
  for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLUMNS; c++) {
    const b = el("button", { "aria-label": `${c + 1} columns, ${r + 1} rows`, tabindex: r || c ? "-1" : "0", focus: () => point(c, r), pointerenter: () => point(c, r), click: () => insert(c + 1, r + 1) });
    cells.push(b);
    board.append(b);
  }
  // A finger that slides over the squares chooses, too.
  board.addEventListener("pointermove", (e) => {
    const i = cells.indexOf(document.elementFromPoint(e.clientX, e.clientY));
    if (i >= 0) point(i % COLUMNS, Math.floor(i / COLUMNS));
  });
  sizes.append(board);

  const number = el("sup.waiting", "1");
  const said = el("p");
  const card = el("div.footnote", {}, el("b", "1"), said);
  const script = [["Action", "The ferry sailed on the last tide before the storm."], ["Name", "Amos"], ["Parenthetical", "(counting under his breath)"], ["Dialogue", "Nine. Ten. The eleventh is ours."]];
  const heading = el("p.slug", "INT. THE FERRY – NIGHT");
  const lines = [heading, el("p", {}, script[0][1], number), el("p", {}, el("span.speaker", "Amos"), " ", el("span.how", "(counting under his breath)"), " ", el("span.talk", "“Nine. Ten. The eleventh is ours.”"))];
  const place = el("div.table-place");
  const paper = el("div.paper-sheet", {}, el("h4", "The big one"), ...lines, place, el("p", "Nobody spoke until the harbour light was behind them."));
  view.append(el("div.tools", {}, style, el("span.gap"), tool("message-square-plus", "Comment", () => {}), note, grid, list, sizes), el("div.desk", {}, paper), card);

  function toggle(menu) {
    for (const m of [list, sizes]) m.classList.toggle("on", m === menu && !m.classList.contains("on"));
    if (sizes.classList.contains("on") && !play.stage.inert) cells[0].focus({ preventScroll: true });
  }
  function point(c, r) {
    cells.forEach((b, i) => b.classList.toggle("on", i % COLUMNS <= c && Math.floor(i / COLUMNS) <= r));
    size.textContent = `${c + 1} × ${r + 1}`;
  }
  function steer(e) {
    const i = cells.indexOf(document.activeElement);
    const by = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: COLUMNS, ArrowUp: -COLUMNS }[e.key];
    if (e.key === "Escape") toggle(null), grid.focus();
    if (!by || i < 0) return;
    e.preventDefault();
    cells[i + by]?.focus();
  }
  /** The table weaves itself: rows from the left, columns from above. */
  async function insert(columns, rows) {
    toggle(null);
    const t = el("table");
    for (let r = 0; r < rows; r++) {
      const row = el("tr");
      for (let c = 0; c < columns; c++) row.append(el(r ? "td" : "th", { style: { "--n": r + c } }, TIDES[r][c] || " "));
      t.append(row);
    }
    place.replaceChildren(t);
    paper.classList.add("full");
    const [threads, high] = [rows + columns + 2, t.offsetHeight];
    t.classList.add("weaving");
    place.animate([{ height: 0 }, { height: `${high}px` }], { duration: play.still ? 0 : 420, easing: "ease-out" });
    await play.wait(500 + threads * 90);
    done();
  }
  async function footnote() {
    number.classList.remove("waiting");
    number.classList.add("pop");
    const [x, y] = play.point(number, [0.5, 1]), home = play.point(view, [0, 0]);
    card.style.left = `${Math.max(12, Math.min(x - home[0] - 60, view.clientWidth - card.offsetWidth - 12))}px`;
    card.style.top = `${y - home[1] + 14}px`;
    card.classList.add("on");
    await play.wait(260);
    if (!said.textContent) await play.type(said, "Tide tables of Redcliff, 1911.", 45);
  }
  async function screenplay(on) {
    toggle(null);
    card.classList.remove("on");
    style.firstChild.textContent = on ? "Dialogue" : "Body text";
    const parts = [heading, lines[1], ...lines[2].querySelectorAll("span")];
    await play.flip(parts, () => paper.classList.toggle("script", on), { ms: 700, each: 110 });
  }
  return {
    app,
    first: () => grid,
    steps: [
      async () => {
        await hand.click(note);
        await play.wait(1700);
        card.classList.remove("on");
      },
      async () => {
        await hand.click(grid);
        await hand.to(cells[0]);
        point(0, 0);
        await hand.glide(play.point(cells[2 * COLUMNS + 2]), (x, y) => {
          const [a, b] = play.point(cells[0], [0, 0]), wide = cells[0].offsetWidth + 3;
          point(Math.min(2, Math.max(0, Math.floor((x - a) / wide))), Math.min(2, Math.max(0, Math.floor((y - b) / wide))));
        }, 1.8);
        await hand.click(cells[2 * COLUMNS + 2]);
        await play.wait(1000);
      },
      async () => {
        await hand.click(style);
        await play.wait(400);
        await hand.click(list.children[4]);
        hand.show(false);
        await play.wait(1500);
      },
    ],
  };
}

export function editor({ play, hand, done }) {
  const { app, view } = appWindow("Write");
  const text = [
    ["Clara turned it over in her palm. It was heavier than it looked, and it smelled of ", ["in", "salt and"], " lamp oil. Somebody had tied "],
    ["to the ring, and on the paper, in a hand she had not seen for ", ["out", "seven or"], "eight years, stood one word."],
  ];
  const strip = el("mark", "a strip of paper");
  const put = (part) => (typeof part === "string" ? part : el(`span.${part[0] === "in" ? "inserted" : "gap"}`, part[0] === "in" ? part[1] : ""));
  const paper = el("div.paper-sheet", {}, el("h4", "A key without a door"), el("p", {}, "The key came in an envelope without a stamp, on a Tuesday."),
    el("p", {}, ...text[0].map(put), strip, " ", ...text[1].map(put)));
  const [inserted, gap] = [paper.querySelector(".inserted"), paper.querySelector(".gap")];
  const said = el("p", "Whose hand is it? Say it later.");
  const mine = el("div.remark.mine", {}, el("b", "You"), said);
  const cards = [remark(inserted, "Put in: ", "salt and", true), remark(gap, "Taken out: ", "seven or", false)];
  const count = el("p.count", "2 changes by an editor");
  const comment = tool("message-square-plus", "Comment", note);
  let left = 2;
  view.append(el("div.tools", {}, el("span.act.style", "Body text"), el("span.gap"), comment, tool("superscript", "Footnote", () => {}), tool("table", "Table", () => {})),
    el("div.desk", {}, paper), el("div.margin", {}, mine, count, ...cards.map((c) => c.e)));

  function remark(at, does, words_, is) {
    const what = el("span.what", words_);
    const keep = button("check", "Keep", () => decide(true)), back = button("undo-2", "Take back", () => decide(false));
    const e = el("div.remark", { pointerenter: () => at.classList.add("lit"), pointerleave: () => at.classList.remove("lit") },
      el("b", "Julia Marsh, editor"), el("p", {}, does, what), el("div", {}, keep, back));
    async function decide(kept) {
      if (e.classList.contains("gone")) return;
      e.classList.add("gone");
      at.classList.add(kept ? "kept" : "back");
      if (!is && !kept) {
        // The words fly back from the card into their gap.
        at.replaceChildren(...words(words_));
        const flying = [...at.children];
        flying.forEach((w) => w.classList.add("waiting"));
        await Promise.all(flying.map((w, i) => play.fly(what, w, { ms: 700, after: i * 90, bow: 50 })));
      }
      if (is && !kept) await play.run(420, (t) => (at.style.opacity = 1 - t));
      if (is && !kept) at.textContent = "";
      const next = cards.find((c) => !c.e.classList.contains("gone"));
      if (e.contains(document.activeElement)) (next?.keep || play.stage).focus({ preventScroll: true });
      left--;
      count.textContent = left ? "1 change by an editor" : "Nothing left to decide";
      await play.wait(380);
      if (!left) done();
    }
    return { e, keep, back };
  }
  function note() {
    strip.classList.add("noted");
    mine.classList.add("on");
  }
  view.classList.add("early");
  return {
    app,
    first: () => cards[0].keep,
    ready: () => {
      view.classList.remove("early");
      strip.classList.add("chosen");
      note();
    },
    steps: [
      async () => {
        await hand.to(strip, [0, 0.6]);
        hand.press(true);
        strip.classList.add("chosen");
        await hand.glide(play.point(strip, [1, 0.6]), () => {}, 1.4);
        hand.press(false);
        await hand.click(comment);
        await play.type(said, said.textContent, 34);
        await play.wait(300);
      },
      async () => {
        hand.show(false);
        view.classList.remove("early");
        await play.wait(700);
        for (const [at, c] of [[inserted, cards[0]], [gap, cards[1]]]) {
          at.classList.add("lit");
          c.e.classList.add("lit");
          await play.wait(1000);
          at.classList.remove("lit");
          c.e.classList.remove("lit");
        }
      },
      async () => {
        await hand.click(cards[0].keep);
        await play.wait(600);
        await hand.click(cards[1].back);
        await play.wait(900);
      },
    ],
  };
}
