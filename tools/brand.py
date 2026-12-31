#!/usr/bin/env python3
"""Draw the StoryLoom logo: assets/brand/*.svg, *.png, storyloom.ico and storyloom.icns.

An open book whose lines are threads: they run on over the fold and weave the book together.
The loom shuttle above it is also the nib of a pen. Needs: pip install fonttools; resvg in PATH.
"""
import math, pathlib, struct, subprocess
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "assets/brand"
GOLD = ("#F3D98B", "#D9AE4A", "#A97B22")
GREEN = ("#1A4634", "#0A2219")


def gold(ident, x1, y1, x2, y2):
    a, b, c = GOLD
    return (f'<linearGradient id="{ident}" gradientUnits="userSpaceOnUse" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">'
            f'<stop offset="0" stop-color="{a}"/><stop offset=".5" stop-color="{b}"/><stop offset="1" stop-color="{c}"/></linearGradient>')


def curve(p, n=220):
    def at(t):
        m = 1 - t
        w = (m**3, 3 * m * m * t, 3 * m * t * t, t**3)
        return tuple(sum(f * q[k] for f, q in zip(w, p)) for k in (0, 1))
    return [at(i / n) for i in range(n + 1)]


def path(points):
    return "M" + "L".join(f"{x:.1f} {y:.1f}" for x, y in points)


def weave(top, width, gap, count=3, step=80):
    """Threads from both pages, crossing over and under each other."""
    left = [curve([(146, top + o * 1.1), (296, top - 52 + o * 1.1), (431, top + 44 + o * 1.08), (712 - o * .5, top + 300 + o * .62)])
            for o in (k * step for k in range(count))]
    right = [[(1024 - x, y) for x, y in s] for s in left]
    masks = threads = ""
    for side, (own, other) in enumerate(((left, right), (right, left))):
        for i, thread in enumerate(own):
            cuts = ""
            for j, over in enumerate(other):
                near, at = min((math.dist(a, b), k) for a in thread for k, b in enumerate(over))
                if near < 8 and (i + j) % 2 == side:
                    piece = over[max(0, at - 22):at + 23]
                    cuts += f'<path d="{path(piece)}" stroke="#000" stroke-width="{width + 2 * gap}" fill="none"/>'
            ident = f"t{side}{i}"
            masks += (f'<mask id="{ident}" maskUnits="userSpaceOnUse" x="0" y="0" width="1024" height="1024">'
                      f'<rect width="1024" height="1024" fill="#fff"/>{cuts}</mask>')
            threads += (f'<path d="{path(thread[::4])}" stroke="url(#gold)" stroke-width="{width}" stroke-linecap="round" '
                        f'stroke-linejoin="round" fill="none" mask="url(#{ident})"/>')
    return masks + threads


def shuttle(top, height, width):
    x, low, eye = 512, top + height, top + height * .43
    side = width * .56
    r, slit = width * .135, width * .034
    d = (f"M{x} {top}C{x + side} {top + height * .2} {x + side} {top + height * .62} {x} {low}"
         f"C{x - side} {top + height * .62} {x - side} {top + height * .2} {x} {top}Z"
         f"M{x - r} {eye}a{r} {r} 0 1 0 {2 * r} 0a{r} {r} 0 1 0 {-2 * r} 0Z"
         f"M{x - slit} {eye + r * .98}H{x + slit}L{x + slit * .5} {low - height * .09}H{x - slit * .5}Z")
    return f'<path d="{d}" fill="url(#gold)" fill-rule="evenodd"/>'


MARK = weave(top=404, width=43, gap=12) + shuttle(top=176, height=286, width=140)
SMALL = weave(top=356, width=52, gap=13)
MARK_DEFS = gold("gold", 150, 180, 850, 850)
TILE = (f'<radialGradient id="tile" cx=".5" cy=".3" r=".9"><stop offset="0" stop-color="{GREEN[0]}"/>'
        f'<stop offset="1" stop-color="{GREEN[1]}"/></radialGradient>')


def svg(box, defs, body):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{box}"><defs>{defs}</defs>{body}</svg>\n'


def tile(body, inset=0):
    size = 1024 - 2 * inset
    k = size / 1024
    return svg("0 0 1024 1024", MARK_DEFS + TILE,
               f'<g transform="translate({inset} {inset}) scale({k})"><rect width="1024" height="1024" rx="230" fill="url(#tile)"/>{body}</g>')


def word():
    """The name in Literata; the two o of Loom are linked loops of one thread."""
    font = instantiateVariableFont(TTFont(ROOT / "assets/fonts/Literata.ttf"), {"wght": 500})
    glyphs, names, scale = font.getGlyphSet(), font.getBestCmap(), 300 / font["head"].unitsPerEm
    base, tall = 300, font["OS/2"].sxHeight * scale
    line, rx, ry, step = 25, 66, tall / 2 - 9, 78
    x, plain, rings = 0, "", []
    for i, c in enumerate("StoryLoom"):
        if i in (6, 7):
            rings.append((x + 8 + line / 2 + rx, base - tall / 2))
            x += step if i == 6 else 2 * rx + line + 18
            continue
        g = glyphs[names[ord(c)]]
        pen = SVGPathPen(glyphs, lambda v: f"{v:.1f}")
        g.draw(TransformPen(pen, (scale, 0, 0, -scale, x, base)))
        plain += pen.getCommands()
        x += g.width * scale + 2
    masks = body = ""
    for i in (0, 1):
        # One loop lies on top at the upper crossing, the other one at the lower.
        (cx, cy), (ox, oy) = rings[i], rings[1 - i]
        top = -100 if i == 0 else cy
        masks += (f'<clipPath id="h{i}"><rect x="-50" y="{top:.1f}" width="2000" height="{abs(cy - top) if i == 0 else 400:.1f}"/></clipPath>'
                  f'<mask id="o{i}" maskUnits="userSpaceOnUse" x="-50" y="-100" width="2000" height="600">'
                  f'<rect x="-50" y="-100" width="2000" height="600" fill="#fff"/>'
                  f'<ellipse clip-path="url(#h{i})" cx="{ox:.1f}" cy="{oy:.1f}" rx="{rx}" ry="{ry:.1f}" fill="none" stroke="#000" stroke-width="{line + 15}"/></mask>')
        body += (f'<ellipse cx="{cx:.1f}" cy="{cy:.1f}" rx="{rx}" ry="{ry:.1f}" fill="none" stroke="url(#word)" '
                 f'stroke-width="{line}" mask="url(#o{i})"/>')
    return x, masks + f'<path d="{plain}" fill="url(#word)"/>' + body


def render(name, size, source=None):
    target = OUT / f"{name}.png"
    subprocess.run(["resvg", "-w", str(size), str(OUT / f"{source or name}.svg"), str(target)], check=True)
    data = target.read_bytes()
    return data


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    width, letters = word()
    word_defs = gold("word", 0, 60, width, 330)
    files = {
        "icon": tile(MARK), "icon-small": tile(SMALL), "icon-mac": tile(MARK, 100),
        "mark": svg("96 160 832 700", MARK_DEFS, MARK),
        "wordmark": svg(f"-6 60 {width + 12:.0f} 320", word_defs, letters),
        "logo": svg(f"0 0 {width + 520:.0f} 420", MARK_DEFS + word_defs,
                    f'<g transform="translate(-54 -92) scale(.585)">{MARK}</g><g transform="translate(508 18)">{letters}</g>'),
    }
    for name, text in files.items():
        (OUT / f"{name}.svg").write_text(text)

    render("icon", 512)
    pngs = {}
    for size in (16, 32, 48, 64, 128, 256):
        pngs[size] = render("tmp", size, "icon-small" if size <= 32 else "icon")
    head, body = struct.pack("<HHH", 0, 1, len(pngs)), b""
    for size, data in pngs.items():
        head += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), 6 + 16 * len(pngs) + len(body))
        body += data
    (OUT / "storyloom.ico").write_bytes(head + body)
    chunks = b""
    for kind, size in ((b"ic11", 32), (b"ic12", 64), (b"ic07", 128), (b"ic13", 256), (b"ic08", 256), (b"ic14", 512), (b"ic09", 512), (b"ic10", 1024)):
        data = render("tmp", size, "icon-mac")
        chunks += kind + struct.pack(">I", 8 + len(data)) + data
    (OUT / "storyloom.icns").write_bytes(b"icns" + struct.pack(">I", 8 + len(chunks)) + chunks)
    (OUT / "tmp.png").unlink()


main()
