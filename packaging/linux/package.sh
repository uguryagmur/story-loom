#!/usr/bin/env bash
# Builds StoryLoom for Linux: an AppImage, which runs without being installed, a .tar.gz with
# install.sh, which also makes a double click open a book, and a .deb where dpkg-deb is installed.
# The website links to these names, so they have no version. There is no .rpm, because rpm 6
# refuses packages without a signature.
#
#     packaging/linux/package.sh [folder]     the folder is target/packages if none is given
#
# APPIMAGETOOL and APPIMAGE_RUNTIME name the two files of the AppImage project; without them
# they are downloaded once, with fixed versions and checksums.
set -euo pipefail
shopt -s inherit_errexit
cd "$(dirname "$0")/../.."
out=$(realpath -m "${1:-target/packages}")
target=$(rustc -vV | sed -n 's/^host: //p')
arch=${target%%-*}
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"

if [ "$arch" != x86_64 ]; then
    echo "package.sh: only x86_64 is supported" >&2
    exit 1
fi

fetch() { # address, SHA-256 → path of the file
    local file=${XDG_CACHE_HOME:-$HOME/.cache}/storyloom-packages/$2-${1##*/}
    if [ ! -f "$file" ]; then
        mkdir -p "$(dirname "$file")"
        curl --proto '=https' -sSfL --retry 3 -o "$file.new" "$1"
        mv "$file.new" "$file"
    fi
    if ! echo "$2  $file" | sha256sum --check --quiet >&2; then
        rm "$file"
        return 1
    fi
    echo "$file"
}
project=https://github.com/AppImage
appimagetool=${APPIMAGETOOL:-$(fetch $project/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage \
    ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0)}
runtime=${APPIMAGE_RUNTIME:-$(fetch $project/type2-runtime/releases/download/20251108/runtime-x86_64 \
    2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d)}

cargo build --release --locked -p storyloom
program=${CARGO_TARGET_DIR:-target}/release/storyloom
tools/check-offline.sh "$program"

name=StoryLoom-linux-$arch
tree=$work/$name
install -Dm755 "$program" "$tree/bin/storyloom"
install -Dm755 packaging/linux/install.sh "$tree/install.sh"
install -Dm644 packaging/linux/storyloom.desktop "$tree/share/applications/storyloom.desktop"
install -Dm644 packaging/linux/storyloom.xml "$tree/share/mime/packages/storyloom.xml"
install -Dm644 assets/brand/icon.svg "$tree/share/icons/hicolor/scalable/apps/storyloom.svg"
install -Dm644 assets/brand/icon.png "$tree/share/icons/hicolor/512x512/apps/storyloom.png"
mkdir -p "$tree/share/storyloom"
cp -R assets/dictionaries "$tree/share/storyloom/dictionaries"
packaging/licences.py "$tree/share/doc/storyloom" "$target"
tar -czf "$out/$name.tar.gz" --sort=name --owner=0 --group=0 -C "$work" "$name"

image=$work/image
mkdir "$image"
cp -R "$tree" "$image/usr"
rm "$image/usr/install.sh"
ln -s usr/bin/storyloom "$image/AppRun"
ln -s usr/share/applications/storyloom.desktop "$image/storyloom.desktop"
ln -s usr/share/icons/hicolor/512x512/apps/storyloom.png "$image/storyloom.png"
ln -s storyloom.png "$image/.DirIcon"
# Unpacks itself, because build machines often have no FUSE.
cp "$appimagetool" "$work/appimagetool"
chmod +x "$work/appimagetool"
ARCH=$arch APPIMAGE_EXTRACT_AND_RUN=1 "$work/appimagetool" --no-appstream \
    --runtime-file "$runtime" "$image" "$out/$name.AppImage"

# The .deb holds the same files as the AppImage.
if command -v dpkg-deb >/dev/null; then
    mkdir -p "$work/deb/DEBIAN"
    cp -R "$image/usr" "$work/deb/usr"
    size=$(du -sk "$work/deb/usr" | cut -f1)
    sed "s/@VERSION@/$version/; s/@SIZE@/$size/" packaging/linux/deb-control > "$work/deb/DEBIAN/control"
    dpkg-deb --root-owner-group --build "$work/deb" "$out/$name.deb"
else
    echo "package.sh: no .deb, because dpkg-deb is not installed" >&2
fi
ls -l "$out"
