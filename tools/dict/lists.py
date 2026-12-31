#!/usr/bin/env python3
"""Collects tr-names.txt (Wikidata, CC0) and {tr,en}-common.txt (counts of Tatoeba sentences, CC BY 2.0 FR).

Both sources change every day, so the results are kept in this folder and `build-dict` reads those.
Usage: lists.py names | lists.py common <folder with tur_sentences.tsv and eng_sentences.tsv>
"""
import collections, concurrent.futures, csv, io, pathlib, re, sys, time, urllib.error, urllib.parse, urllib.request

HERE = pathlib.Path(__file__).parent
LABEL = '?x rdfs:label ?l . FILTER(LANG(?l) = "tr")'
KNOWN = "wikibase:sitelinks ?n . FILTER(?n > %d)"
QUERIES = {
    # Given names and family names of Turkish.
    "names": "?x wdt:P407 wd:Q256 ; wdt:P31 ?c . VALUES ?c { wd:Q202444 wd:Q12308941 wd:Q11879590 wd:Q3409032 wd:Q101352 }",
    # States, provinces and districts of Turkey, capitals, continents, seas, oceans.
    "places": "VALUES ?c { wd:Q3624078 wd:Q48336 wd:Q1147395 wd:Q5119 wd:Q5107 wd:Q9430 wd:Q165 } ?x wdt:P31 ?c .",
    "cities": "VALUES ?c { wd:Q515 wd:Q1549591 wd:Q1093829 wd:Q200250 wd:Q1637706 } ?x wdt:P31 ?c ; " + KNOWN % 60,
    "islands": "?x wdt:P31 wd:Q23442 ; " + KNOWN % 60,
    "rivers": "?x wdt:P31 wd:Q4022 ; " + KNOWN % 60,
    "mountains": "?x wdt:P31 wd:Q46831 ; " + KNOWN % 50,
    # In the plural: Japonlar.
    "peoples": "?x wdt:P31 wd:Q41710 ; " + KNOWN % 25,
}


def ask(query):
    text = "SELECT DISTINCT ?l WHERE { %s %s }" % (query, LABEL)
    request = urllib.request.Request(
        "https://query.wikidata.org/sparql?" + urllib.parse.urlencode({"query": text}),
        headers={"Accept": "text/csv", "User-Agent": "StoryLoom dictionary lists"},
    )
    for wait in (5, 15, None):
        try:
            answer = urllib.request.urlopen(request, timeout=70).read().decode()
            return [row[0] for row in csv.reader(io.StringIO(answer))][1:]
        except (urllib.error.URLError, TimeoutError):
            if wait is None:
                raise
            time.sleep(wait)


def names():
    found = {}
    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        answers = dict(zip(QUERIES, pool.map(ask, QUERIES.values())))
    for kind, labels in answers.items():
        print(kind, len(labels))
        for label in labels:
            for word in re.findall(r"[^\W\d_]+", re.sub(r"\(.*?\)|['’].*", "", label)):
                marks = ""
                if kind == "peoples":
                    if not re.search("l[ae]r$", word):
                        continue
                    word, marks = word[:-3], "n"
                shape = word[0].isupper() and (word[1:].islower())
                if shape and len(word) > 2 and all(c < "ɐ" for c in word):
                    found[word] = max(marks, found.get(word, ""))
    save("tr-names.txt", found)


def common(folder):
    for language, name in ("tur", "tr"), ("eng", "en"):
        count = collections.Counter()
        with open(pathlib.Path(folder) / f"{language}_sentences.tsv", encoding="utf-8") as lines:
            for line in lines:
                text = line.split("\t")[2].replace("’", "'")
                if name == "tr":
                    text = text.replace("I", "ı").replace("İ", "i")
                count.update(re.findall(r"[^\W\d_]+(?:'[^\W\d_]+)?" if name == "en" else r"[^\W\d_]+", text.lower()))
        steps = ((400, "4"), (3000, "3"), (10000, "2"), (25000, "1"))
        ranked = [w for w, _ in sorted(count.items(), key=lambda x: (-x[1], x[0])) if len(w) > 1 or name + w in ("tro", "ena")]
        save(f"{name}-common.txt", {w: next(s for n, s in steps if i < n) for i, w in enumerate(ranked[:25000])})


def save(name, words):
    lines = sorted(f"{w} {m}".strip() for w, m in words.items())
    (HERE / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(name, len(lines))


if sys.argv[1] == "names":
    names()
else:
    common(sys.argv[2])
