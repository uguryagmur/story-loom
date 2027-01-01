#!/bin/sh
# Installs StoryLoom for you alone, without administrator rights: it appears among your
# programs, and a double click opens a book.
#
#     ./install.sh             installs it, or replaces an older version
#     ./install.sh --remove    removes it; your books and settings stay
set -eu
cd "$(dirname "$0")"
to=$HOME/.local
data=${XDG_DATA_HOME:-$to/share}

files="applications/storyloom.desktop mime/packages/storyloom.xml
icons/hicolor/scalable/apps/storyloom.svg icons/hicolor/512x512/apps/storyloom.png"
if [ "${1:-}" = --remove ]; then
    rm -f "$to/bin/storyloom"
    for file in $files; do rm -f "$data/$file"; done
    rm -rf "$data/doc/storyloom"
    # Beside it may be her settings and backups.
    rm -rf "$data/storyloom/dictionaries"
else
    install -Dm755 bin/storyloom "$to/bin/storyloom"
    for file in $files; do install -Dm644 "share/$file" "$data/$file"; done
    # The desktop may not look for programs in ~/.local/bin.
    sed "s|^Exec=storyloom|Exec=\"$to/bin/storyloom\"|" share/applications/storyloom.desktop \
        > "$data/applications/storyloom.desktop"
    mkdir -p "$data/doc/storyloom" "$data/storyloom/dictionaries"
    cp -R share/doc/storyloom/. "$data/doc/storyloom/"
    cp -R share/storyloom/dictionaries/. "$data/storyloom/dictionaries/"
fi

# Tells the desktop. Where one of these is missing, it notices by itself after a while.
update-mime-database "$data/mime" 2>/dev/null || true
update-desktop-database "$data/applications" 2>/dev/null || true
gtk-update-icon-cache -qtf "$data/icons/hicolor" 2>/dev/null || true
if [ "${1:-}" = --remove ]; then
    echo "StoryLoom is removed. Your books are where they were."
else
    for type in application/x-storyloom application/x-storyloom-editing; do
        xdg-mime default storyloom.desktop "$type" 2>/dev/null || true
    done
    echo "StoryLoom is installed. You find it among your programs."
fi
