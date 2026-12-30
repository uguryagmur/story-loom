#!/usr/bin/env python3
"""Cut the Lucide icon font down to the icons in tools/icons.txt and write icons.rs.

Usage: icons.py <folder of the npm package lucide-static>   (needs: pip install fonttools)
"""
import json, pathlib, sys
from fontTools import subset, ttLib

root = pathlib.Path(__file__).resolve().parent.parent
font_dir = pathlib.Path(sys.argv[1]) / "font"
codes = json.loads((font_dir / "codepoints.json").read_text())
names = sorted(set((root / "tools/icons.txt").read_text().split()))
missing = [n for n in names if n not in codes]
if missing:
    sys.exit(f"not in Lucide: {missing}")

font = ttLib.TTFont(font_dir / "lucide.ttf")
for table in ("GSUB", "GPOS", "GDEF"):  # broken ligatures we do not need
    if table in font:
        del font[table]
options = subset.Options(hinting=False, notdef_outline=True)
cut = subset.Subsetter(options)
cut.populate(unicodes=[codes[n] for n in names])
cut.subset(font)
font.save(root / "crates/app/assets/fonts/Lucide.ttf")

lines = ["//! Icons from Lucide (ISC license), as characters of the bundled icon font.",
         "//! Written by `tools/icons.py` from `tools/icons.txt`.", ""]
lines += [f'pub const {n.upper().replace("-", "_")}: &str = "\\u{{{codes[n]:X}}}";' for n in names]
(root / "crates/app/src/icons.rs").write_text("\n".join(lines) + "\n")
