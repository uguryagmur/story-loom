#!/usr/bin/env bash
# The source of a release as one file, StoryLoom-source.tar.gz: all of the repository, and the
# originals of the dictionaries under the GPL or LGPL alone, in tools/dict/originals. Whoever gives
# those dictionaries away has to give their source from the same place.
#     source.sh X.Y.Z COMMIT FOLDER
set -euo pipefail
shopt -s nullglob
version=$1 commit=$2
mkdir -p "$3"
out=$(cd "$3" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
name=StoryLoom-$version

git cat-file -e "$commit^{commit}" 2>/dev/null || git fetch -q --depth 1 origin "$commit"
git archive "$commit" assets/dictionaries/LICENSES.md tools/dict | tar -x -C "$work"
mapfile -t languages < <(
    awk -F'|' '/^\| `/ && $4 ~ /GPL/ && $4 !~ /MPL/ { gsub(/[ `]/, "", $2); print $2 }' \
        "$work/assets/dictionaries/LICENSES.md"
)
[ "${#languages[@]}" -gt 0 ] || { echo "no dictionary is under the GPL?" >&2; exit 1; }
"$work/tools/dict/sources.sh" "$work/originals" "${languages[@]}"
add=()
for language in "${languages[@]}"; do
    # Korean has a list of nouns as well.
    for file in "$work/originals/$language".{aff,dic} "$work/originals/$language"-*.txt; do
        sum=$(sha256sum "$file" | cut -d' ' -f1)
        grep -q "$sum" "$work/tools/dict/main.rs" ||
            { echo "${file##*/} is not the one the dictionary was made from" >&2; exit 1; }
        add+=("--add-file=$file")
    done
done
git archive --format=tar.gz --prefix="$name/tools/dict/originals/" "${add[@]}" --prefix="$name/" \
    -o "$out/StoryLoom-source.tar.gz" "$commit"
