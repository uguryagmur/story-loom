#!/usr/bin/env bash
# The notes of a release, from the section "## X.Y.Z" of CHANGELOG.md.
#     notes.sh X.Y.Z [FILE-THAT-IS-THERE...]
# A system none of whose files is named is said to be missing. BEFORE is the
# release the website still gives, LATEST=false when that stays so.
set -euo pipefail
version=$1
shift
section=$(awk -v version="$version" '
    /^## / { on = ($2 == version) ; next }
    on' CHANGELOG.md)
if ! grep -q '[^[:space:]]' <<<"$section"; then
    echo "CHANGELOG.md has no section \"## $version\"" >&2
    exit 1
fi
printf '%s\n' "$section"

missing=
for system in macos:Mac windows:Windows linux:Linux; do
    [[ " $* " == *" StoryLoom-${system%:*}-"* ]] || missing+="${missing:+, }${system#*:}"
done
if [ -n "$missing" ]; then
    printf '\n**Not in this release (yet): %s.** Its checks did not pass.\n' "$missing"
fi
if [ "${LATEST:-true}" = false ]; then
    printf '\nThe downloads on the website are those of %s until every system it has is here.\n' "${BEFORE:-the release before}"
fi
printf '\n---\n'
cat "$(dirname "$0")/downloads.md"
