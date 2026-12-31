#!/usr/bin/env bash
# What a run of release.yml has to build, as outputs of a step: the version, the
# commit, and for each system whether the release still lacks it. A rehearsal
# (DRY_RUN=1) builds everything from the commit of the run.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
commit=$GITHUB_SHA
have=
if [ -z "${DRY_RUN:-}" ]; then
    # A release that was begun is completed from its own commit.
    tagged=$(git ls-remote origin "refs/tags/v$version^{}" "refs/tags/v$version" | tail -n 1 | cut -f1)
    commit=${tagged:-$GITHUB_SHA}
    have=$(gh release view "v$version" --json assets,isDraft --jq 'select(.isDraft | not) | .assets[].name' 2>/dev/null || true)
fi
echo "version=$version"
echo "commit=$commit"
any=false
for system in macos windows linux; do
    wanted=true
    if grep -q "^StoryLoom-$system-" <<<"$have"; then wanted=false; else any=true; fi
    echo "$system=$wanted"
done
echo "any=$any"
# Better to stop here than after an hour of building.
"$here/notes.sh" "$version" >/dev/null || [ -n "${DRY_RUN:-}" ]
