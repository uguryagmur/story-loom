// Writes the two still pictures of the opening of the website: node crates/app/tests/site/still.mjs
//   site/images/book.webp   the finished book, for browsers without JavaScript or WebGL
//   site/images/share.jpg   the same with the headline, for links to the website
// A browser draws them with the scripts of the website. Needs ImageMagick and Chrome; CHROME says where it is.
import { execFile } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const run = promisify(execFile);
const SITE = fileURLToPath(new URL("../../../../site", import.meta.url));
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".svg": "image/svg+xml", ".woff2": "font/woff2" };
/**
 * The picture shows a fifth more on every side than the box of the book in style.css. It lies on the green of
 * the page and fades into it, so that nobody sees where it ends.
 */
const BOOK = `
  header, .hero-text, main, footer { visibility: hidden; }
  .hero { display: block; width: 780px; height: 588px; min-height: 0; padding: 0; }
  .hero::after { content: ""; position: absolute; inset: 0; box-shadow: inset 0 0 90px 60px var(--green); }
  .hero-text { position: absolute; left: -3000px; }
  .hero-book { position: absolute; left: 111.4px; top: 84px; width: 557.1px; margin: 0; }`;
const SHARE = `
  .hero nav, .hero-text p { visibility: hidden; }
  .hero { width: 1200px; height: 630px; min-height: 0; padding: 0; background: radial-gradient(circle at 70% 45%, #16402f, #0d2a20 75%); }
  .hero header { position: absolute; padding: 50px 64px; } .logo img { width: 250px; }
  .hero-text { position: absolute; left: 64px; top: 196px; padding: 0; } h1 { width: 440px; font-size: 84px; }
  .hero-book { position: absolute; left: 520px; top: 74px; width: 700px; margin: 0; }`;

const server = createServer((request, answer) => {
  const [, look, name] = request.url.split("?")[0].match(/^\/(book|share)\/(.*)$/) || [];
  try {
    const extra = { book: BOOK, share: SHARE }[look];
    let body = readFileSync(join(SITE, name || "index.html"));
    if (name === "style.css") body += extra;
    answer.writeHead(200, { "content-type": TYPES[extname(name || "index.html")] ?? "application/octet-stream" }).end(body);
  } catch {
    answer.writeHead(404).end();
  }
});
await new Promise((ready) => server.listen(0, "127.0.0.1", ready));
const folder = mkdtempSync(join(tmpdir(), "storyloom-still-"));
try {
  const shoot = async (look, width, height, sharp) => {
    const file = join(folder, `${look}.png`);
    await run(process.env.CHROME || "google-chrome", [
      "--headless", "--no-sandbox", "--hide-scrollbars", "--force-prefers-reduced-motion", "--use-angle=swiftshader", "--enable-unsafe-swiftshader",
      `--user-data-dir=${join(folder, look)}`, "--timeout=8000", `--force-device-scale-factor=${sharp}`,
      `--window-size=${width},${height}`, `--screenshot=${file}`, `http://127.0.0.1:${server.address().port}/${look}/`,
    ], { timeout: 60_000 });
    return file;
  };
  const [book, share] = await Promise.all([shoot("book", 780, 588, 2), shoot("share", 1200, 630, 2)]);
  await run("magick", [book, "-alpha", "off", "-quality", "66", "-define", "webp:method=6", join(SITE, "images/book.webp")]);
  await run("magick", [share, "-alpha", "off", "-resize", "50%", "-quality", "84", join(SITE, "images/share.jpg")]);
} finally {
  server.close();
  rmSync(folder, { recursive: true, force: true });
}
