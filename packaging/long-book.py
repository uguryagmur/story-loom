#!/usr/bin/env python3
"""Writes a novel of 150,000 words, to measure StoryLoom with: long-book.py <file.loom>"""

import json
import sys
import zipfile

SENTENCE = "Deniz çekildi ve ıslak kumda eski bir anahtar parladı, but nobody in Kızılada looked at it. "
CHAPTERS, SCENES, PARAGRAPHS = 40, 4, 12

nodes, chapters, story = {}, [], []
number = 2
for chapter in range(CHAPTERS):
    here, number = number, number + 1
    scenes = []
    for scene in range(SCENES):
        text = [{"text": (SENTENCE * 5).strip()} for _ in range(PARAGRAPHS)]
        nodes[str(number)] = {"kind": "Scene", "title": f"Sahne {scene + 1}", "text": text}
        scenes.append(number)
        story.append(number)
        number += 1
    nodes[str(here)] = {"kind": "Chapter", "title": f"Bölüm {chapter + 1}", "children": scenes}
    chapters.append(here)
nodes["1"] = {"kind": "Volume", "children": chapters}
book = {
    "next_id": number,
    "nodes": nodes,
    "shelf": [1],
    "story": story,
    "volumes": {"1": {"info": {"title": "Uzun Roman"}}},
}
with zipfile.ZipFile(sys.argv[1], "w", zipfile.ZIP_DEFLATED) as file:
    file.writestr("book.json", json.dumps({"format": 1, "book": book}, ensure_ascii=False))
print(CHAPTERS * SCENES * PARAGRAPHS * 5 * len(SENTENCE.split()), "words")
