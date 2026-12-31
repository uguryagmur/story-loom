#!/usr/bin/env python3
"""Makes assets/test-fonts/cjk.otf: Noto Sans CJK, cut down to the characters of the Chinese,
Japanese and Korean menus and of the texts in the tests. StoryLoom itself takes these characters
from the fonts of the system, which tests must not depend on.

    tools/test-font.py NotoSansCJK-VF.otf.ttc     needs fonttools; run it after new translations
"""

import sys
from io import BytesIO
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTCollection, TTFont
from fontTools.varLib import instancer

ROOT = Path(__file__).resolve().parent.parent
FOLDERS = ["crates/app/src", "crates/app/tests", "crates/core/src", "crates/io/src", "crates/io/tests", "crates/spell/tests"]


def wanted():
    texts = [(ROOT / f"crates/app/lang/{code}.json").read_text(encoding="utf-8") for code in ("ja", "ko", "zh")]
    for folder in FOLDERS:
        for file in sorted((ROOT / folder).rglob("*")):
            if file.suffix in (".rs", ".txt"):
                texts.append(file.read_text(encoding="utf-8"))
    found = {ord(c) for text in texts for c in text}
    # Kana, punctuation and full-width forms whole; Latin and the rest come from other fonts.
    whole = [*range(0x3000, 0x3100), *range(0xFF01, 0xFFEF)]
    return {c for c in found if c >= 0x2E80} | set(whole) | {ord(c) for c in " 、。「」…—·"}


def main():
    font = next(f for f in TTCollection(sys.argv[1]).fonts if f["name"].getDebugName(1).startswith("Noto Sans CJK JP"))
    options = subset.Options(layout_features=["kern", "vert"], name_IDs=[0, 1, 2, 4, 6, 13, 14], notdef_outline=True, hinting=False)
    cut = subset.Subsetter(options)
    cut.populate(unicodes=wanted())
    cut.subset(font)
    # Only now, because it takes minutes for the whole font; and it has to be read anew for it.
    if "fvar" in font:
        font.save(small := BytesIO())
        font = TTFont(small)
        font = instancer.instantiateVariableFont(font, {"wght": 400})
    out = ROOT / "assets/test-fonts/cjk.otf"
    font.save(out)
    print(f"{out.relative_to(ROOT)}: {len(font.getBestCmap())} characters, {out.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
