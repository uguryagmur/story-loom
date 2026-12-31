#!/usr/bin/env bash
# Starts StoryLoom with a long novel, as a double click on the file does, and checks that it
# opens it, finds its dictionaries and keeps running. Needs a screen (Xvfb with -noreset).
#
#     packaging/linux/smoke.sh <program or AppImage>...
set -euo pipefail
work=$(mktemp -d)
group=
finish() {
    if [ -n "$group" ]; then kill -- "-$group" 2>/dev/null || true; fi
    rm -rf "$work"
}
trap finish EXIT
# Build machines often have no FUSE.
export STORYLOOM_DATA=$work/data STORYLOOM_CHECK=$work/dictionaries.txt APPIMAGE_EXTRACT_AND_RUN=1
"$(dirname "$0")/../long-book.py" "$work/Uzun Roman.loom"

for program; do
    rm -rf "$STORYLOOM_DATA" "$STORYLOOM_CHECK"
    # A group of its own, because an AppImage starts the program as a second process.
    setsid "$program" "$work/Uzun Roman.loom" &
    group=$!
    for _ in $(seq 60); do
        if grep -qsF "Uzun Roman.loom" "$STORYLOOM_DATA/settings.json"; then break; fi
        kill -0 "$group" 2>/dev/null || break
        sleep 0.5
    done
    sleep 2
    if ! grep -qsF "Uzun Roman.loom" "$STORYLOOM_DATA/settings.json" || ! kill -0 "$group" 2>/dev/null; then
        echo "smoke: $program has not opened the book, or ended" >&2
        exit 1
    fi
    echo "opened: Uzun Roman, by $program"
    "$(dirname "$0")/../dictionaries.py" "$STORYLOOM_CHECK"
    kill -- "-$group"
    wait "$group" || true
    group=
done
