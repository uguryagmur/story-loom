#!/usr/bin/env python3
"""Checks the website in site/ and the links of the documents: tags, ids, links, pictures, sizes.

    tools/check-site.py
"""

import re
import struct
import sys
from html.parser import HTMLParser
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
HOME = "https://uguryagmur.github.io/story-loom/"
# Links may lead there; nothing may be loaded from there.
LINKS = ("https://github.com/uguryagmur/story-loom", HOME)
VOID = {"meta", "link", "img", "input", "br", "hr"}
# All of the page with its largest pictures.
LARGEST = 1_500_000

problems = []


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.path, self.open, self.ids, self.targets, self.loaded = path, [], [], [], set()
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
        elif not (SITE / to).is_file():
            self.wrong(f"{to or 'a link'} leads nowhere")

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


def check_styles(page):
    for css in SITE.glob("*.css"):
        text = css.read_text(encoding="utf-8")
        if text.count("{") != text.count("}"):
            problems.append(f"{css.name}  brackets do not match")
        for source in re.findall(r"url\(([^)]+)\)|@import\s+(\S+)", text):
            page.load(source[0].strip("\"'") or source[1])


def check_scripts():
    for js in SITE.glob("*.js"):
        text = js.read_text(encoding="utf-8")
        for word in ("fetch(", "XMLHttpRequest", "sendBeacon", "WebSocket", "document.cookie", "localStorage", "https://"):
            if word in text:
                problems.append(f"{js.name}  {word} has no place on this page")


def check_documents():
    for name in ("README.md", "TODO.md", "docs/guide.md"):
        file = ROOT / name
        for to in re.findall(r'\]\(([^)\s]+)\)|src="([^"]+)"', file.read_text(encoding="utf-8")):
            to = to[0] or to[1]
            if "://" not in to and not (file.parent / to).is_file():
                problems.append(f"{name}  {to} leads nowhere")


def main():
    page = Page(SITE / "index.html")
    for target in page.targets:
        if target not in page.ids:
            problems.append(f"index.html  there is no id {target}")
    check_styles(page)
    check_scripts()
    check_documents()
    unused = {f for f in (SITE / "images").iterdir()} - page.loaded
    for file in sorted(unused - {SITE / "images/share.jpg"}):
        if file.suffix != ".webp":
            problems.append(f"images/{file.name} is not used")
    # Of a picture in two sizes a browser loads one: count the larger.
    small = {f for f in page.loaded if f.stem.endswith("-small")}
    size = (SITE / "index.html").stat().st_size + sum(f.stat().st_size for f in page.loaded - small)
    if size > LARGEST:
        problems.append(f"the page has {size / 1e6:.2f} MB, more than {LARGEST / 1e6:.1f} MB")
    print("\n".join(problems) or f"The website is fine: {len(page.loaded)} files, at most {size / 1e6:.2f} MB.")
    sys.exit(bool(problems))


main()
