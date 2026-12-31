#!/usr/bin/env python3
"""Counts how common words are, for `<language>-common.txt` of the languages with a dictionary file.

    common.py <folder> [<code of a language> …]

Fetches the sentences of Tatoeba (https://tatoeba.org, CC BY 2.0 FR) into the folder. There are
newer ones each week, so the results are kept in this repository.
"""

import bz2
import collections
import os
import re
import sys
import unicodedata
import urllib.request

LANGUAGES = {
    "ar": "ara", "cs": "ces", "de": "deu", "el": "ell", "es": "spa", "fi": "fin", "fr": "fra", "hi": "hin",
    "id": "ind", "it": "ita", "ko": "kor", "nb": "nob", "nl": "nld", "pl": "pol", "pt": "por", "ro": "ron",
    "ru": "rus", "sv": "swe", "uk": "ukr", "vi": "vie",
}
SENTENCES = 250_000
WORDS = 10_000
# Words of one letter; all others are initials and the like.
SHORT = {
    "cs": "a i o u k s v z", "el": "ο η", "es": "a y o e", "fr": "à y a", "it": "a e è o", "nb": "i å",
    "pl": "a i o u w z", "pt": "a e o à é", "ro": "a o e", "ru": "а в и к о с у я", "sv": "i å",
    "uk": "а і в у є з о я й", "vi": "à ở ý ô",
}
# Vowel signs and stress marks that the dictionaries leave out.
SIGNS = {"ar": "[\u064b-\u065f\u0670\u0640]", "ru": "\u0301"}
WORD = r"[^\W\d_]+(?:['-][^\W\d_]+)*"
HINDI = r"[\u0900-\u0963\u0971-\u097f]+"


def sentences(folder, name):
    path = os.path.join(folder, f"{name}_sentences.tsv.bz2")
    if not os.path.exists(path):
        address = f"https://downloads.tatoeba.org/exports/per_language/{name}/{name}_sentences.tsv.bz2"
        urllib.request.urlretrieve(address, path)
    with bz2.open(path, "rt", encoding="utf-8") as lines:
        for _, line in zip(range(SENTENCES), lines):
            yield line.rstrip("\n").split("\t")[2]


def main(folder, only):
    here = os.path.dirname(os.path.abspath(__file__))
    for code, name in LANGUAGES.items():
        if only and code not in only:
            continue
        written = collections.Counter()
        for text in sentences(folder, name):
            text = unicodedata.normalize("NFC", text.replace("’", "'"))
            text = re.sub(SIGNS[code], "", text) if code in SIGNS else text
            written.update(re.findall(HINDI if code == "hi" else WORD, text))
        count = collections.Counter()
        for word, times in written.items():
            word = word.lower()
            parts = re.split("['-]", word)
            if code == "uk" or len(parts) == 1:
                count[word] += times
                continue
            # l'homme counts for both, aujourd'hui and c'est for themselves.
            if max(map(len, parts)) <= 4 or times < 400:
                for part in parts:
                    count[part] += times
            if "-" not in word and code in ("fr", "it"):
                count[word] += times
        short = SHORT.get(code, "").split()
        often = count.most_common(WORDS + 2000)
        words = [word for word, times in often if times > 1 and len(word) > 1 or word in short][:WORDS]
        level = {word: 4 if i < 400 else 3 if i < 3000 else 2 for i, word in enumerate(words)}
        with open(os.path.join(here, f"{code}-common.txt"), "w", encoding="utf-8") as out:
            out.writelines(f"{word} {level[word]}\n" for word in sorted(level))


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2:])
