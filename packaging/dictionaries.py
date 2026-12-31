#!/usr/bin/env python3
"""Checks what StoryLoom wrote about its dictionaries: each one has to be found and readable.

    packaging/dictionaries.py <file>

It writes this file when it is started with the path in STORYLOOM_CHECK.
"""

import os
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def main(file):
    folder = os.listdir(os.path.join(ROOT, "assets", "dictionaries"))
    wanted = sorted(f"{name.split('.')[0]} ready" for name in folder if name.endswith(".dawg.gz"))
    found = []
    for _ in range(40):
        if os.path.exists(file):
            with open(file, encoding="utf-8") as lines:
                found = sorted(lines.read().splitlines())
        if found == wanted:
            print(f"dictionaries: {len(found)} are ready")
            return
        time.sleep(0.5)
    sys.exit(f"smoke: dictionaries are missing or damaged. StoryLoom wrote: {found or 'nothing'}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(sys.argv[1])
