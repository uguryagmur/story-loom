#!/usr/bin/env python3
"""Checks the website in site/ and the links of the documents: tags, ids, links, pictures, sizes.

    tools/check-site.py
"""

import gzip
import re
import struct
import sys
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
HOME = "https://storyloom.uguryagmur.com/"
# Links may lead there; nothing may be loaded from there.
LINKS = ("https://github.com/uguryagmur/story-loom", HOME)
VOID = {"meta", "link", "img", "input", "br", "hr"}
# A page with its largest pictures and all it loads later.
LARGEST = {"index.html": 1_600_000, "guide.html": 700_000}
# The guide has a lesson for every screen. Its own scripts and styles, plain and packed.
GUIDE, PACKED = 190_000, 60_000

problems = []


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.path, self.open, self.ids, self.targets, self.loaded, self.leads = path, [], [], [], set(), []
        self.seen, self.headings = [], []
        self.feed(path.read_text(encoding="utf-8"))
        self.close()
        for tag in self.open:
            self.wrong(f"<{tag}> is never closed")
        for name in {i for i in self.ids if self.ids.count(i) > 1}:
            self.wrong(f"id {name} is there twice")
        for one in ("title", "h1", "main"):
            if self.seen.count(one) != 1:
                self.wrong(f"there must be one <{one}>")
        for above, below in zip(self.headings, self.headings[1:]):
            if below > above + 1:
                self.wrong(f"h{below} follows h{above}")

    def wrong(self, text):
        problems.append(f"{self.path.name}:{self.getpos()[0]}  {text}")

    def handle_startendtag(self, tag, attrs):
        self.wrong(f"<{tag}/>: HTML has no such tags")

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if len(a) < len(attrs):
            self.wrong(f"<{tag}> has an attribute twice")
        self.seen.append(tag)
        if re.fullmatch("h[1-6]", tag):
            self.headings.append(int(tag[1]))
        if tag not in VOID:
            self.open.append(tag)
        if "id" in a:
            self.ids.append(a["id"])
        self.targets += [a[k] for k in ("aria-labelledby", "aria-describedby", "for") if k in a]
        if "style" in a or any(k.startswith("on") for k in a):
            self.wrong(f"<{tag}> has style or script inside; the page forbids it")
        if tag == "html" and "lang" not in a:
            self.wrong("the language is missing")
        if tag == "a":
            self.link(a.get("href") or "")
        elif tag == "link" and a.get("rel") != "canonical":
            self.load(a.get("href") or "")
        elif tag == "meta" and a.get("property") == "og:image":
            self.load(a["content"].removeprefix(HOME), counts=False)
        for source in [a["src"]] if "src" in a else []:
            self.load(source)
        for source in (a.get("srcset") or "").split(","):
            if source.strip():
                self.load(source.split()[0])
        if tag == "img":
            self.picture(a)

    def handle_endtag(self, tag):
        if not self.open or self.open.pop() != tag:
            self.wrong(f"</{tag}> does not fit")

    def link(self, to):
        if to.startswith("#"):
            self.targets.append(to[1:])
        elif "://" in to:
            if not to.startswith(LINKS):
                self.wrong(f"unknown address {to}")
            _, in_repository, file = to.partition("/blob/HEAD/")
            if in_repository and not (ROOT / file).is_file():
                self.wrong(f"{file} is not in the repository")
        else:
            file, _, target = to.partition("#")
            if not (SITE / file).is_file() or not file:
                self.wrong(f"{to or 'a link'} leads nowhere")
            elif target:
                self.leads.append((file, target))

    def load(self, source, counts=True):
        if "://" in source or source.startswith(("//", "data:", "/")):
            self.wrong(f"{source} must lie in site/ and have a relative address")
        elif not (SITE / source).is_file():
            self.wrong(f"{source} is missing")
        elif counts:
            self.loaded.add(SITE / source)

    def picture(self, a):
        if "alt" not in a:
            self.wrong(f"{a.get('src')} has no alt text")
        if not (a.get("width") and a.get("height")):
            self.wrong(f"{a.get('src')} has no size")
        file = SITE / (a.get("src") or "")
        if file.suffix == ".webp" and file.is_file():
            data = file.read_bytes()[:30]
            if data[12:16] == b"VP8 ":
                size = tuple(n & 0x3FFF for n in struct.unpack("<HH", data[26:30]))
                if size != (int(a["width"]), int(a["height"])):
                    self.wrong(f"{file.name} is {size[0]} × {size[1]}")


def check_links(pages):
    for page in pages.values():
        leads = [(page.path.name, target) for target in page.targets] + page.leads
        for file, target in leads:
            if file in pages and target not in pages[file].ids:
                problems.append(f"{page.path.name}  there is no id {target} in {file}")


def check_styles(page):
    for css in [f for f in page.loaded if f.suffix == ".css"]:
        text = css.read_text(encoding="utf-8")
        if text.count("{") != text.count("}"):
            problems.append(f"{css.name}  brackets do not match")
        for source in re.findall(r"url\(([^)]+)\)|@import\s+(\S+)", text):
            page.load(source[0].strip("\"'") or source[1])


def follow_scripts(page):
    """The scripts that the scripts of a page load, and the pictures that they show."""
    waiting = [f for f in page.loaded if f.suffix == ".js"]
    while waiting:
        js = waiting.pop()
        text = js.read_text(encoding="utf-8")
        for name in re.findall(r"""(?:\bfrom\s*|\bimport\s*\(?\s*)["'`](\.[^"'`]+)["'`]""", text):
            # `./lessons/${name}.js` may be any file there.
            files = list(js.parent.glob(re.sub(r"\$\{[^}]*\}", "*", name.removeprefix("./")))) if "${" in name else [(js.parent / name).resolve()]
            if not files or not all(f.is_file() for f in files):
                problems.append(f"{js.relative_to(SITE)}  {name} is missing")
                continue
            waiting += [f for f in files if f not in page.loaded]
            page.loaded.update(files)
        for picture in re.findall(r"""["'`](images/[^"'`$]+)["'`]""", text):
            page.load(picture)


def check_scripts():
    for js in SITE.rglob("*.js"):
        text = js.read_text(encoding="utf-8")
        for word in ("fetch(", "XMLHttpRequest", "sendBeacon", "WebSocket", "document.cookie", "localStorage", "https://"):
            if word in text:
                problems.append(f"{js.relative_to(SITE)}  {word} has no place on this site")


def check_size(page):
    name = page.path.name
    # Of a picture in two sizes a browser loads one: count the larger.
    small = {f for f in page.loaded if f.stem.endswith("-small")}
    size = page.path.stat().st_size + sum(f.stat().st_size for f in page.loaded - small)
    largest = LARGEST.get(name)
    if largest is None:
        problems.append(f"{name}  has no limit in LARGEST")
    elif size > largest:
        problems.append(f"{name}  has {size / 1e6:.2f} MB, more than {largest / 1e6:.1f} MB")
    return f"{name}: {len(page.loaded)} files, at most {size / 1e6:.2f} MB"


def check_guide(page):
    own = [f.read_bytes() for f in page.loaded if f.suffix in (".js", ".css") and f.name != "style.css"]
    plain, packed = sum(map(len, own)), sum(len(gzip.compress(b)) for b in own)
    if plain > GUIDE or packed > PACKED:
        problems.append(f"guide.html  has {plain} bytes of scripts and styles, {packed} packed; {GUIDE} and {PACKED} are the limits")
    return f"Scripts and styles of the guide: {plain / 1e3:.0f} KB, {packed / 1e3:.0f} KB packed"


def check_documents():
    for name in ("README.md", "TODO.md", "docs/guide.md"):
        file = ROOT / name
        for to in re.findall(r'\]\(([^)\s]+)\)|src="([^"]+)"', file.read_text(encoding="utf-8")):
            to = to[0] or to[1]
            if "://" not in to and not (file.parent / to).is_file():
                problems.append(f"{name}  {to} leads nowhere")


def main():
    pages = {path.name: Page(path) for path in sorted(SITE.glob("*.html"))}
    check_links(pages)
    for page in pages.values():
        check_styles(page)
        follow_scripts(page)
    check_scripts()
    check_documents()
    used = set().union(*(page.loaded for page in pages.values()))
    for file in sorted({*(SITE / "images").iterdir()} - used - {SITE / "images/share.jpg"}):
        if file.suffix != ".webp":
            problems.append(f"images/{file.name} is not used")
    for file in sorted({*SITE.rglob("*.js"), *SITE.glob("*.css")} - used):
        problems.append(f"{file.relative_to(SITE)} is not used")
    sizes = [check_size(page) for page in pages.values()]
    if "guide.html" in pages:
        sizes.append(check_guide(pages["guide.html"]))
    print("\n".join(problems or ["The website is fine.", *sizes]))
    sys.exit(bool(problems))


main()
