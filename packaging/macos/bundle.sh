#!/usr/bin/env bash
# Makes StoryLoom.app around a program that is already built.
#
#     packaging/macos/bundle.sh <program> <target> <StoryLoom.app>
#
# The signature is "ad hoc": it costs nothing, and Apple silicon runs nothing without one, but
# macOS does not know who made it. That is why the first start needs a permission, see
# "Read me first.txt". App Sandbox would need another way to remember her books and is not used;
# StoryLoom forbids itself the internet with the system's sandbox instead, see src/guard.rs.
set -euo pipefail
program=$1 target=$2 app=$3
root=$(cd "$(dirname "$0")/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$program" "$app/Contents/MacOS/storyloom"
cp "$root/assets/brand/storyloom.icns" "$app/Contents/Resources/storyloom.icns"
sed "s/@VERSION@/$version/" "$root/packaging/macos/Info.plist" > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
cp -R "$root/assets/dictionaries" "$app/Contents/Resources/dictionaries"
"$root/packaging/licences.py" "$app/Contents/Resources/Licences" "$target"
codesign --force --sign - "$app"
codesign --verify --strict --verbose=2 "$app"
