// Small helpers to make elements, and the window of the app that every lesson fills.
import icons from "./icons.js";
import { COLORS, PEOPLE } from "./story.js";

const SVG = "http://www.w3.org/2000/svg";

function fill(e, attributes, children) {
  if (typeof attributes === "string" || attributes instanceof Node) {
    children.unshift(attributes);
    attributes = {};
  }
  for (const [key, value] of Object.entries(attributes)) {
    if (typeof value === "function") e.addEventListener(key, value);
    else if (key === "style") for (const [name, v] of Object.entries(value)) e.style.setProperty(name, v);
    else if (key.startsWith("aria-")) e.setAttribute(key, value);
    else if (value !== undefined && value !== false) e.setAttribute(key, value === true ? "" : value);
  }
  e.append(...children);
  return e;
}
/** `el("button.chip.on", { click: act }, "Text")`: a function is a listener, `style` an object. */
export function el(what, attributes = {}, ...children) {
  const [tag, ...classes] = what.split(".");
  const e = document.createElement(tag || "div");
  if (classes.length) e.className = classes.join(" ");
  if (tag === "button") e.type = "button";
  return fill(e, attributes, children);
}
/** The same for SVG. */
export function shape(what, attributes = {}, ...children) {
  const [tag, ...classes] = what.split(".");
  const e = document.createElementNS(SVG, tag);
  if (classes.length) e.setAttribute("class", classes.join(" "));
  return fill(e, attributes, children);
}
export function icon(name) {
  const e = shape("svg.icon", { viewBox: "0 0 24 24", "aria-hidden": "true" });
  e.innerHTML = icons[name];
  return e;
}
/** A button with an icon, and its name as text or only for screen readers. */
export const button = (name, text, click, look = "") =>
  el(`button.act${look}`, { click }, name ? icon(name) : "", text);
export const tool = (name, label, click, look = "") =>
  el(`button.tool${look}`, { click, "aria-label": label, title: label }, icon(name));

/** A person's sign: a circle with the first letter, in the colour of the thread. */
export const face = (key) =>
  el("span.face", { style: { "--thread": COLORS[key] }, "aria-hidden": "true" }, PEOPLE[key][0][0]);
export const chip = (key, text) => el("span.chip", { style: { "--thread": COLORS[key] } }, text);

export const SCREENS = [
  ["pen-line", "Write"], ["spool", "Loom"], ["layout-grid", "Board"], ["chart-gantt", "Timeline"], ["users", "World"],
  ["waypoints", "Relations"], ["map", "Map"], ["target", "Progress"], ["book-up", "Publish"],
];
/** The window of the app, with `screen` lit in the rail. Lessons put their things into `view`. */
export function appWindow(screen) {
  const view = el("div.view");
  const [sign, name] = SCREENS.find((s) => s[1] === screen) || ["lock", screen];
  const rail = el("div.rail", { "aria-hidden": "true" },
    ...SCREENS.map(([i, n]) => el(`span${n === screen ? ".on" : ""}`, {}, icon(i), el("b", n))));
  const bar = el("div.bar", {},
    el("span.here", { "aria-hidden": "true" }, icon(sign), name), el("span.title", "The Salt Road Trilogy"),
    el("span.saved", {}, icon("check"), "Saved"));
  return { app: el("div.app", {}, rail, bar, view), view, rail, bar };
}
/** The list of chapters and scenes. `chapters`: [name, [scene, …]]. */
export const binder = (chapters, open = 0) =>
  el("div.binder", {}, ...chapters.map(([name, scenes], i) =>
    el("div.chapter", {}, el("p", {}, el("i", `${i + 1}`), name),
      ...scenes.map((s, n) => el(`span${i === 0 && n === open ? ".on" : ""}`, s)))));

/** Splits a text into words in spans of their own, so that they can move. */
export const words = (text) => text.split(" ").flatMap((w) => [el("span.word", w), " "]);
export const wait = (e) => (e.classList.add("waiting"), e);
