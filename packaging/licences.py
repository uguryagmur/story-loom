#!/usr/bin/env python3
"""Puts all licences that have to come with StoryLoom into a folder.

    packaging/licences.py <folder> <target>

The target is a Rust target such as aarch64-apple-darwin: each system has other crates.
"""

import json
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LICENCE_FILE = re.compile(r"(licen[cs]e|copying|copyright|notice|unlicense)", re.IGNORECASE)


def crates(target):
    """The crates in the program, without tools that only run while it is built."""
    command = ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target]
    data = json.loads(subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, check=True).stdout)
    packages = {package["id"]: package for package in data["packages"]}
    nodes = {node["id"]: node for node in data["resolve"]["nodes"]}
    todo = [i for i, package in packages.items() if package["name"] == "storyloom"]
    seen = set(todo)
    while todo:
        for dependency in nodes[todo.pop()]["deps"]:
            shipped = any(kind["kind"] is None for kind in dependency["dep_kinds"])
            if shipped and dependency["pkg"] not in seen:
                seen.add(dependency["pkg"])
                todo.append(dependency["pkg"])
    others = [packages[i] for i in seen if packages[i]["source"]]
    return sorted(others, key=lambda p: (p["name"], p["version"]))


def main(folder, target):
    os.makedirs(folder, exist_ok=True)
    fonts = os.path.join(ROOT, "assets", "fonts")
    files = {
        "StoryLoom.txt": os.path.join(ROOT, "LICENSE"),
        "Overview.md": os.path.join(ROOT, "assets", "LICENSES.md"),
        "Dictionaries.md": os.path.join(ROOT, "crates", "spell", "data", "LICENSES.md"),
        "LICENSE-Hyphenation.txt": os.path.join(ROOT, "assets", "LICENSE-Hyphenation.txt"),
    }
    files.update({name: os.path.join(fonts, name) for name in os.listdir(fonts) if name.endswith(".txt")})
    for name, source in files.items():
        shutil.copyfile(source, os.path.join(folder, name))

    # Many crates share a text to the letter; it is there once, below the names of all of them.
    texts = {}
    without = []
    for crate in crates(target):
        name = f"{crate['name']} {crate['version']} ({crate['license'] or 'see its text'})"
        source = os.path.dirname(crate["manifest_path"])
        found = [f for f in sorted(os.listdir(source)) if LICENCE_FILE.search(f)]
        found = [os.path.join(source, f) for f in found if os.path.isfile(os.path.join(source, f))]
        for file in found:
            with open(file, encoding="utf-8", errors="replace") as text:
                names = texts.setdefault(text.read().strip(), [])
            if name not in names:
                names.append(name)
        if not found:
            without.append(f"{name} by {', '.join(crate['authors']) or crate['repository']}")
    line = "\n" + "=" * 78 + "\n"
    with open(os.path.join(folder, "Rust crates.txt"), "w", encoding="utf-8", newline="\n") as out:
        out.write("StoryLoom is built with these Rust crates.\n")
        for text, names in sorted(texts.items(), key=lambda t: t[1]):
            out.write(line + "\n".join(names) + "\n\n" + text + "\n")
        if without:
            out.write(line + "These name their licence and have no text of their own:\n\n")
            out.write("\n".join(without) + "\n")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2])
