#!/usr/bin/env bash
# Opens books with StoryLoom.app as a double click in the Finder does: one while the app is
# closed and one while it runs. The list of recent books in its settings tells what it opened, and
# another file whether it has its dictionaries.
#
#     packaging/macos/smoke.sh <StoryLoom.app>
set -euo pipefail
app=$(cd "$1" && pwd)
work=$(mktemp -d)
export STORYLOOM_DATA=$work/data STORYLOOM_CHECK=$work/dictionaries.txt
running() { pgrep -f "$app/Contents/MacOS/storyloom" >/dev/null; }
finish() {
    pkill -f "$app/Contents/MacOS/storyloom" || true
    rm -rf "$work"
}
trap finish EXIT

python3 - "$work" <<'EOF'
import json, sys, zipfile
for title in ["Kış Güneşi", "Işık"]:
    book = {
        "next_id": 2,
        "nodes": {"1": {"kind": "Volume"}},
        "shelf": [1],
        "volumes": {"1": {"info": {"title": title}}},
    }
    with zipfile.ZipFile(f"{sys.argv[1]}/{title}.loom", "w") as file:
        file.writestr("book.json", json.dumps({"format": 1, "book": book}))
EOF

# The system spells "ş" in a path as two characters, so both sides are put together first.
listed() {
    python3 - "$STORYLOOM_DATA/settings.json" "$1.loom" <<'EOF'
import sys, unicodedata
try:
    text = unicodedata.normalize("NFC", open(sys.argv[1], encoding="utf-8").read())
except OSError:
    sys.exit(1)
sys.exit(unicodedata.normalize("NFC", sys.argv[2]) not in text)
EOF
}

# StoryLoom has ended: what it says when it is started by hand, and what the system wrote down.
why() {
    "$app/Contents/MacOS/storyloom" "$work/Işık.loom" >&2 &
    sleep 5
    if kill $!; then echo "smoke: started by hand, it runs" >&2; else wait $! || echo "smoke: it ended with $?" >&2; fi
    log show --last 2m --style compact --predicate 'eventMessage CONTAINS[c] "storyloom"' 2>/dev/null | tail -30 >&2 || true
    find ~/Library/Logs/DiagnosticReports /Library/Logs/DiagnosticReports -name '*toryloom*' -mmin -10 \
        -exec head -c 6000 {} \; >&2 || true
}

# Waits until the app has opened the book, and checks that it is still there two seconds later.
opened() {
    for _ in $(seq 60); do
        if listed "$1"; then
            sleep 2
            running || { echo "smoke: StoryLoom ended after opening $1" >&2; exit 1; }
            echo "opened: $1"
            return
        fi
        sleep 0.5
    done
    echo "smoke: $1 was not opened" >&2
    if running; then
        echo "StoryLoom is running" >&2
        cat "$STORYLOOM_DATA/settings.json" >&2 || true
    else
        why
    fi
    exit 1
}

open --env "STORYLOOM_DATA=$STORYLOOM_DATA" --env "STORYLOOM_CHECK=$STORYLOOM_CHECK" -a "$app" "$work/Kış Güneşi.loom"
opened "Kış Güneşi"
"$(dirname "$0")/../dictionaries.py" "$STORYLOOM_CHECK"
[ "$(pgrep -f "$app/Contents/MacOS/storyloom" | wc -l)" -eq 1 ]
open -a "$app" "$work/Işık.loom"
opened "Işık"
if [ "$(pgrep -f "$app/Contents/MacOS/storyloom" | wc -l)" -ne 1 ]; then
    echo "smoke: the second book started a second StoryLoom" >&2
    exit 1
fi

# A long novel: how much memory it takes, as the activity monitor counts it.
"$(dirname "$0")/../long-book.py" "$work/Uzun Roman.loom"
open -a "$app" "$work/Uzun Roman.loom"
opened "Uzun Roman"
process=$(pgrep -f "$app/Contents/MacOS/storyloom")
footprint "$process" | grep -iE "footprint" || true
echo "resident: $(($(ps -o rss= -p "$process") / 1024)) MB"
