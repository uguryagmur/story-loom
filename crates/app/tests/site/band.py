#!/usr/bin/env python3
"""Weaves the names of the 24 languages into site/images/languages.svg and languages-small.svg.

As outlines, because no typeface of the website has all these scripts. Needs: pip install uharfbuzz
"""
from pathlib import Path

import uharfbuzz as hb

ROOT = Path(__file__).resolve().parents[4]
FONTS = {
    "Latin": ("Literata.ttf", 500, 1), "Arabic": ("NotoNaskhArabic.ttf", 500, 1.12),
    "Hindi": ("NotoSerifDevanagari.ttf", 500, 1), "Asian": ("NotoSansCJK-names.otf", 450, 0.94),
}
SCRIPTS = {"العربية": "Arabic", "हिन्दी": "Hindi", "日本語": "Asian", "한국어": "Asian", "中文": "Asian"}
WIDE = [
    ["English", "Türkçe", "日本語", "Français", "العربية", "Polski"],
    ["Русский", "Español", "हिन्दी", "Nederlands", "中文", "Svenska"],
    ["Deutsch", "한국어", "Português", "Ελληνικά", "Suomi", "Română"],
    ["Tiếng Việt", "Čeština", "Українська", "Norsk", "Italiano", "Bahasa Indonesia"],
]
SMALL = [
    ["English", "Türkçe", "日本語"], ["Français", "العربية"], ["Русский", "Español", "中文"],
    ["हिन्दी", "Nederlands"], ["Deutsch", "한국어", "Suomi"], ["Português", "Ελληνικά"], ["Polski", "Svenska"],
    ["Tiếng Việt", "Čeština"], ["Українська", "Norsk"], ["Italiano", "Română"], ["Bahasa Indonesia"],
]
# Colours of the loom, in an order in which neighbours differ.
COLORS = ["#E9C46F", "#EE9DBC", "#E3A869", "#6CC9A2", "#A9C86A", "#82B4EA", "#62C8D2", "#EB907B", "#C3A0DE"]
GROUND, WARP, PLAIN = "#0c281e", "#2b5a47", "#8f7a45"


def load(file, weight):
    font = hb.Font(hb.Face(hb.Blob.from_file_path(str(ROOT / "assets/fonts" / file))))
    font.set_variations({"wght": weight})
    return font


LOADED = {script: load(file, weight) for script, (file, weight, _) in FONTS.items()}


def outline(name, size):
    """The path of a name and its width. Tenths of a unit from point to point keep it short."""
    script = SCRIPTS.get(name, "Latin")
    font = LOADED[script]
    k = size * FONTS[script][2] / font.face.upem * 10
    text = hb.Buffer()
    text.add_str(name)
    text.guess_segment_properties()
    hb.shape(font, text)
    path, x, here, start = "", 0, (0, 0), (0, 0)
    for glyph, at in zip(text.glyph_infos, text.glyph_positions):
        assert glyph.codepoint, f"{name}: a letter is missing"
        parts = []
        draw = hb.DrawFuncs()
        draw.set_move_to_func(lambda *p: parts.append(("m", p[:-1])))
        draw.set_line_to_func(lambda *p: parts.append(("l", p[:-1])))
        draw.set_quadratic_to_func(lambda *p: parts.append(("q", p[:-1])))
        draw.set_cubic_to_func(lambda *p: parts.append(("c", p[:-1])))
        draw.set_close_path_func(lambda *p: parts.append(("z", ())))
        font.draw_glyph(glyph.codepoint, draw, None)
        for command, p in parts:
            if command == "z":
                path, here = path + "z", start
                continue
            points = [(round((x + at.x_offset + a) * k), round(-(at.y_offset + b) * k)) for a, b in zip(p[::2], p[1::2])]
            steps = [v for a, b in points for v in (a - here[0], b - here[1])]
            here = points[-1]
            if command == "m":
                start = here
            path += command + "".join(("" if v < 0 or i == 0 else " ") + str(v) for i, v in enumerate(steps))
        x += at.x_advance
    return path, x * k / 10


def dark(color, share=0.5):
    pairs = zip((1, 3, 5), (7, 26, 19))
    return "#" + "".join(f"{round(int(color[i:i + 2], 16) * (1 - share) + v * share):02x}" for i, v in pairs)


def dashes(ident, runs, every, styles):
    """Threads from top to bottom, drawn as one thick line from left to right with a dash for each.

    A run is: the first and the last thread, the height in the picture, and how long they are.
    """
    out = ""
    for tall in sorted({run[3] for run in runs}):
        path = "".join(f"M{a - every / 2:g} {y:.1f}H{b + every / 2:g}" for a, b, y, h in runs if h == tall)
        out += f'<defs><path id="{ident}-{tall:g}" d="{path}"/></defs>'
        for color, wide, more in styles:
            out += (f'<use href="#{ident}-{tall:g}" fill="none" stroke="{color}" stroke-width="{tall:g}" '
                    f'stroke-dasharray="{wide:.2f} {every - wide:.2f}" stroke-dashoffset="{(wide + every) / 2:.2f}"{more}/>')
    return out


def band(file, rows, width, row, size, step, shifts):
    """Between two rows of names lies a plain golden thread. Warp threads stop around the names."""
    pitch, warp, thread = row / 2, step * 0.42, step * 0.86
    height = row * len(rows) + pitch * 0.9
    # Of each thread from left to right: height in the picture, colour, and the gaps for the names.
    threads, names = [], ""
    for r in range(len(rows) + 1):
        y = pitch * 0.45 + r * row
        threads.append((y, PLAIN, []))
        if r == len(rows):
            break
        y, color, gaps = y + pitch, COLORS[r % len(COLORS)], []
        words = [outline(name, size) for name in rows[r]]
        space = (width - sum(long for _, long in words)) / len(words)
        x = space * (0.5 + shifts[r % len(shifts)])
        for path, long in words:
            names += f'<path transform="translate({x:.1f} {y + size * 0.33:.1f})scale(.1)" fill="{color}" d="{path}"/>'
            gaps.append((x - size * 0.38, x + long + size * 0.38))
            x += long + space
        threads.append((y, color, gaps))

    def runs(first, every, gaps, y, tall):
        found, x, open_ = [], first, False
        while x < width:
            free = not any(a < x < b for a, b in gaps)
            if free and open_:
                found[-1][1] = x
            elif free:
                found.append([x, x, y, round(tall, 1)])
            open_, x = free, x + every
        return found

    lying, cur = [], 0
    for y, _, gaps in threads:
        if gaps:
            top, foot = y - pitch * 0.74, y + pitch * 0.74
            lying += runs(step / 2, step, [], (cur + top) / 2, top - cur) + runs(step / 2, step, gaps, y, foot - top)
            cur = foot
    lying += runs(step / 2, step, [], (cur + height) / 2, height - cur)
    yarn = [(dark(WARP, 0.45), warp, ""), (WARP, warp * 0.66, "")]
    body = dashes("warp", lying, step, yarn)
    for n, (y, color, gaps) in enumerate(threads):
        wide, path, x = thread * (1 if gaps else 0.7), "", -20
        for a, b in [*gaps, (width + 20, 0)]:
            path, x = path + f"M{x:.1f} {y:.1f}H{a:.1f}", b
        body += f'<defs><path id="thread{n}" d="{path}"/></defs><g fill="none"{" stroke-linecap=" + chr(34) + "round" + chr(34) if gaps else ""}>'
        for tone, share, up in ((dark(color), 1, 0), (color, 0.72, 0.07), ("#fff", 0.16, 0.2)):
            clear = ' stroke-opacity=".4"' if tone == "#fff" else ""
            body += f'<use href="#thread{n}" stroke="{tone}"{clear} stroke-width="{wide * share:.1f}" y="{-wide * up:.2f}"/>'
        body += "</g>"
        # Over and under: every other warp thread lies on top, in turns from row to row.
        over = runs(step * (0.5 if n % 2 else 1.5), 2 * step, gaps, y, thread * 1.6)
        body += dashes(f"over{n}", over, 2 * step, [("#04100b", warp * 1.6, ' stroke-opacity=".4"'), *yarn])
    for y in (2.5, height - 2.5):
        body += f'<path d="M0 {y:g}H{width}" stroke="#a97b22" stroke-width="5"/><path d="M0 {y - 0.8:g}H{width}" stroke="#ddb454" stroke-width="2.4"/>'
    box = f"0 0 {width:g} {height:g}"
    text = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{box}"><rect width="100%" height="100%" fill="{GROUND}"/>{body}{names}</svg>\n'
    (ROOT / "site/images" / f"{file}.svg").write_text(text, encoding="utf-8")


assert sorted(sum(WIDE, [])) == sorted(sum(SMALL, [])) and len(sum(WIDE, [])) == 24
band("languages", WIDE, 1440, 84, 36, 12, [-0.18, 0.2, -0.06, 0.12])
band("languages-small", SMALL, 390, 45, 24, 6.5, [-0.12, 0.14, 0])
