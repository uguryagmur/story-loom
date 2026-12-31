#!/usr/bin/env bash
# Builds StoryLoom for macOS: a .dmg with the app, to be dragged into Applications.
#
#     packaging/macos/package.sh [arm64|x86_64] [folder]
#
# Without arguments for this Mac, into target/packages.
set -euo pipefail
cd "$(dirname "$0")/../.."
arch=${1:-$(uname -m)}
out=${2:-target/packages}
case $arch in
    arm64) target=aarch64-apple-darwin ;;
    x86_64) target=x86_64-apple-darwin ;;
    *) echo "package.sh: arm64 or x86_64, not $arch" >&2; exit 1 ;;
esac
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"

# The oldest macOS that Info.plist promises.
export MACOSX_DEPLOYMENT_TARGET=11.0
cargo build --release --locked -p storyloom --target "$target"
mkdir "$work/StoryLoom"
packaging/macos/bundle.sh "${CARGO_TARGET_DIR:-target}/$target/release/storyloom" "$target" "$work/StoryLoom/StoryLoom.app"
cp "packaging/macos/Read me first.txt" "$work/StoryLoom/"
ln -s /Applications "$work/StoryLoom/Applications"

image=$out/StoryLoom-$version-macos-$arch.dmg
# hdiutil sometimes finds its own volume busy; a second try works.
for try in 1 2 3; do
    if hdiutil create -volname StoryLoom -srcfolder "$work/StoryLoom" -fs HFS+ -format UDZO -ov "$image"; then
        break
    elif [ $try = 3 ]; then
        exit 1
    fi
    sleep 5
done
hdiutil verify "$image"
ls -l "$out"
