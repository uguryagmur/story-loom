// Writes site/images/book.svg, the opening of the website as it stands at rest, for browsers without
// JavaScript and for readers who want no movement: node crates/app/tests/site/still.mjs
// It runs the drawing of site/hero/ on a canvas that writes down what is drawn.
import { writeFileSync } from "node:fs";
import { draw } from "../../../../site/hero/draw.js";
import { REST } from "../../../../site/hero/shape.js";

const UNIT = 30, SIZE = [32.5 * UNIT, 24.5 * UNIT];
const short = (v) => String(Math.round(v * 10) / 10);
const defs = [], body = [];

class Gradient {
  constructor(kind, attributes) { Object.assign(this, { kind, attributes, stops: "" }); }
  addColorStop(at, color) {
    const [, rgb, alpha] = color.match(/^rgba\((.*), ([^,]*)\)$/) || [];
    this.stops += `<stop offset="${at.toFixed(3)}" stop-color="${rgb ? `rgb(${rgb})` : color}"${rgb ? ` stop-opacity="${(+alpha).toFixed(3)}"` : ""}/>`;
  }
  /** In the coordinates of the picture; `at` is the transformation at the moment of filling. */
  id(at) {
    const text = `gradientUnits="userSpaceOnUse" ${this.attributes}${at}>${this.stops}</${this.kind}>`;
    if (!defs.includes(text)) defs.push(text);
    return `url(#g${defs.indexOf(text)})`;
  }
}

const recorder = {
  matrix: [1, 0, 0, 1, 0, 0], kept: [], path: "", globalAlpha: 1, lineCap: "butt", lineJoin: "miter",
  save() { this.kept.push([this.matrix, this.globalAlpha]); },
  restore() { [this.matrix, this.globalAlpha] = this.kept.pop(); },
  apply(a, b, c, d, e, f) {
    const [A, B, C, D, E, F] = this.matrix;
    this.matrix = [A * a + C * b, B * a + D * b, A * c + C * d, B * c + D * d, A * e + C * f + E, B * e + D * f + F];
  },
  translate(x, y) { this.apply(1, 0, 0, 1, x, y); },
  scale(x, y) { this.apply(x, 0, 0, y, 0, 0); },
  rotate(r) { this.apply(Math.cos(r), Math.sin(r), -Math.sin(r), Math.cos(r), 0, 0); },
  beginPath() { this.path = ""; },
  closePath() { this.path += "Z"; },
  to(command, ...points) { this.path += command + points.map(short).join(" "); },
  moveTo(x, y) { this.to("M", x, y); },
  lineTo(x, y) { this.to("L", x, y); },
  bezierCurveTo(...p) { this.to("C", ...p); },
  arc(x, y, r) { this.path += `M${x - r} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0Z`; },
  createLinearGradient: (x1, y1, x2, y2) => new Gradient("linearGradient", `x1="${short(x1)}" y1="${short(y1)}" x2="${short(x2)}" y2="${short(y2)}"`),
  createRadialGradient: (x, y, from, x2, y2, r) => new Gradient("radialGradient", `cx="${short(x2)}" cy="${short(y2)}" r="${short(r)}"`),
  put(shape, attributes) {
    const moved = this.matrix.some((v, i) => v !== [1, 0, 0, 1, 0, 0][i]);
    const transform = moved ? ` transform="matrix(${this.matrix.map((v) => +v.toFixed(3)).join(" ")})"` : "";
    const alpha = this.globalAlpha < 1 ? ` opacity="${+this.globalAlpha.toFixed(3)}"` : "";
    body.push(`<${shape}${attributes}${alpha}${transform}/>`);
  },
  color: (style) => (style instanceof Gradient ? style.id("") : style),
  fill() { this.put(`path d="${this.path}"`, ` fill="${this.color(this.fillStyle)}"`); },
  fillRect(x, y, w, h) { this.put(`rect x="${short(x)}" y="${short(y)}" width="${short(w)}" height="${short(h)}"`, ` fill="${this.color(this.fillStyle)}"`); },
  stroke() {
    const round = this.lineCap === "round" ? ' stroke-linecap="round" stroke-linejoin="round"' : "";
    this.put(`path d="${this.path}"`, ` fill="none" stroke="${this.color(this.strokeStyle)}" stroke-width="${short(this.lineWidth)}"${round}`);
  },
};

draw(recorder, REST, { x: SIZE[0] / 2, y: SIZE[1] / 2, unit: UNIT });
const gradients = defs.map((text, i) => `<${text.match(/<\/(\w+)>$/)[1]} id="g${i}" ${text}`).join("");
const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${SIZE.join(" ")}"><defs>${gradients}</defs>${body.join("")}</svg>\n`;
writeFileSync(new URL("../../../../site/images/book.svg", import.meta.url), svg);
