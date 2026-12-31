#!/usr/bin/env bash
# The release scripts against a stand-in for `gh`: nothing is asked of GitHub.
#     LATEST is what the latest release has, THERE what the one in hand has.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# For the repositories made below: nothing of the one who runs this.
export GIT_CONFIG_GLOBAL=/dev/null GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
mkdir "$work/bin" "$work/files"
printf '## 1.1.0\n\n- Something new.\n' >"$work/CHANGELOG.md"
cat >"$work/bin/gh" <<'END'
#!/usr/bin/env bash
case "$1 $2 $3" in
"run list --workflow") echo "${PASSED-1}" ;; # how many runs of ci.yml have passed
"release view --json") # the latest release
    [ -n "${LATEST:-}" ] || { echo "${NO_LATEST:-release not found}" >&2; exit 1; }
    printf '%s\n' $LATEST ;;
"release view "*)
    [ -n "${THERE:-}" ] || exit 1
    case "$*" in *targetCommitish*) printf '%s\n' "${DRAFT:-false}" "${BEGUN:-abc}" ;; *) printf '%s\n' $THERE ;; esac ;;
"release download "*) # GitHub does not give the files of a published one here
    [ "${DRAFT:-}" = true ] || [ -n "${GIVES:-}" ] || exit 1
    for f in $THERE; do case $f in StoryLoom-*) echo old >"$7/$f" ;; esac; done ;;
*) echo "gh $*" >>calls ;;
esac
END
chmod +x "$work/bin/gh"
cd "$work"
failed=0
publish() { # files...: what a dry run says
    rm -f files/*
    [ -n "${NO_SOURCE:-}" ] || echo x >files/StoryLoom-source.tar.gz
    for f in "$@"; do echo x >"files/StoryLoom-$f"; done
    PATH="$work/bin:$PATH" DRY_RUN=1 "$here/publish.sh" 1.1.0 abc files 2>&1
}
check() { # name, wanted text, output
    if grep -qF -- "$2" <<<"$3"; then echo "ok $1"; else
        echo "FAIL $1: no \"$2\" in:"; echo "$3"; failed=1
    fi
}
all="v1.0.0 StoryLoom-macos-arm64.dmg StoryLoom-windows-x64.zip StoryLoom-linux-x86_64.deb"
if out=$(publish windows-x64.zip linux-x86_64.deb); then code=0; else code=$?; fi
check "the first release waits for every system" "1 the first release needs every system, and macos" "$code $out"
out=$(publish windows-x64.zip linux-x86_64.deb macos-arm64.dmg)
check "and is the latest with them" "(latest: true)" "$out"
check "its notes say which file is for whom" "**Which file?**" "$out"
check "the checksums have the source, too" "  StoryLoom-source.tar.gz" "$out"
if out=$(NO_SOURCE=1 publish windows-x64.zip linux-x86_64.deb macos-arm64.dmg); then code=0; else code=$?; fi
check "without the source nothing is published" "1 the source is missing" "$code $out"
out=$(LATEST=$all publish windows-x64.zip linux-x86_64.deb)
check "the notes of a later one name what is missing" "Not in this release (yet): Mac." "$out"
check "a release that lacks a system does not take the links" "(latest: false)" "$out"
check "its notes say which the website gives" "those of v1.0.0" "$out"
out=$(LATEST=$all publish windows-x64.zip linux-x86_64.deb macos-arm64.dmg)
check "a whole release is the latest" "(latest: true)" "$out"
out=$(LATEST="v2.0.0 StoryLoom-linux-x86_64.deb" publish linux-x86_64.deb)
check "an old release run again stays old" "(latest: false)" "$out"
if out=$(LATEST='' NO_LATEST="HTTP 502" publish linux-x86_64.deb); then code=0; else code=$?; fi
check "not knowing the latest stops" "1 HTTP 502" "$code $out"
if out=$(THERE="StoryLoom-linux-x86_64.deb SHA256SUMS" publish macos-arm64.dmg); then code=0; else code=$?; fi
check "a failed download stops, before SHA256SUMS forgets a file" "1" "$code"
[ ! -e calls ] || { echo "FAIL a dry run changed something:"; cat calls; failed=1; }

# What a failed run left as a draft; these runs are real ones.
really() {
    rm -f files/* calls
    echo x >files/StoryLoom-source.tar.gz
    for f in "$@"; do echo x >"files/StoryLoom-$f"; done
    PATH="$work/bin:$PATH" "$here/publish.sh" 1.1.0 abc files 2>&1 && cat calls
}
out=$(really windows-x64.zip linux-x86_64.deb macos-arm64.dmg)
check "the first release begins as a draft" "gh release create v1.1.0 --draft --target abc" "$out"
check "gets its files, the source among them" "/StoryLoom-source.tar.gz" "$(grep "release upload" <<<"$out")"
check "and is published as the latest" "gh release edit v1.1.0 --draft=false --latest=true" "$(tail -n 1 <<<"$out")"
draft="StoryLoom-linux-x86_64.deb SHA256SUMS"
export LATEST="v1.0.0 StoryLoom-linux-x86_64.deb"
out=$(DRAFT=true THERE=$draft really linux-x86_64.deb)
check "a draft with every file is published" "release edit v1.1.0 --draft=false" "$out"
out=$(DRAFT=true THERE=$draft really windows-x64.zip)
check "a draft of this commit is completed" "StoryLoom-windows-x64.zip" "$out"
# `really` left the Windows file; the draft has the Linux one.
out=$(DRAFT=true THERE=$draft DRY_RUN=1 PATH="$work/bin:$PATH" "$here/publish.sh" 1.1.0 abc files 2>&1)
check "and keeps what it had, in the checksums too" "  StoryLoom-linux-x86_64.deb" "$out"
out=$(DRAFT=true BEGUN=old THERE=$draft really windows-x64.zip)
check "a draft of older code is replaced" "gh release delete v1.1.0 --yes" "$out"
check "by a new one" "gh release create v1.1.0 --draft --target abc" "$out"

# A run that stopped after its upload is finished by the next one.
out=$(GIVES=1 THERE="StoryLoom-linux-x86_64.deb SHA256SUMS" really linux-x86_64.deb)
check "without new files the notes and the checksums still follow" "gh release edit v1.1.0 --draft=false" "$out"

unset LATEST

# Two months of notes, in a repository of its own.
months() (
    git init -q -b main --bare origin
    git clone -q origin clone 2>/dev/null
    cd clone
    git checkout -q -b main
    printf 'version = "1.0.0"\n' >Cargo.toml
    printf 'name = "%s"\nversion = "1.0.0"\n' loom-core loomis storyloom >Cargo.lock
    printf '# News\n\n## 1.0.0\n\n- First.\n' >CHANGELOG.md
    git add . && git commit -qm one && git tag v1.0.0
    git push -q origin main main:release
    printf '# News\n\n## Next\n\n- Tabs,\n  many of them.\n\n## 1.0.0\n\n- First.\n' >CHANGELOG.md
    git commit -qam two && git push -q origin main && git fetch -q
    "$here/prepare.sh" | tail -n 1
    # The owner puts the notes into other words, and merges.
    sed -i 's/^- Tabs,$/- As many tabs as you like,/' CHANGELOG.md
    git commit -qam words && git tag v1.0.1 && git push -q origin monthly-release:release
    git checkout -q main
    sed -i 's/^## Next$/## Next\n\n- A clock./' CHANGELOG.md
    git commit -qam three && git push -q origin main && git fetch -q
    "$here/prepare.sh" | tail -n 1
    cat CHANGELOG.md
    echo "lock: $(sed -n 's/^version = //p' Cargo.lock | paste -sd " ")"
)
git() { command git -c protocol.file.allow=always "$@"; }
out=$(cd "$work" && months 2>&1)
check "the first month has its number" "1.0.1" "$out"
want="## 1.0.2

- A clock.

## 1.0.1

- As many tabs as you like,
  many of them.

## 1.0.0"
[[ "$out" == *"$want"* ]] && same=yes || same="no: $out"
check "the second has only what is new, the first as it was put" "yes" "$same"

check "its own crates have the new number in Cargo.lock, no others" 'lock: "1.0.2" "1.0.0" "1.0.2"' "$out"

# Two months with headings; then a release that published nothing, and a repair.
headed() (
    git init -q -b main --bare origin2
    git clone -q origin2 clone2 2>/dev/null
    cd clone2
    git checkout -q -b main
    printf 'version = "1.0.0"\n' >Cargo.toml
    printf 'name = "%s"\nversion = "1.0.0"\n' loom-core loomis storyloom >Cargo.lock
    printf '# News\n\n## 1.0.0\n\n- First.\n' >CHANGELOG.md
    git add . && git commit -qm one && git tag v1.0.0
    git push -q origin main main:release
    note() { # the whole of "## Next"
        { printf '# News\n\n## Next\n\n%b\n\n## 1.0.0\n\n- First.\n' "$1"; } >CHANGELOG.md
        git commit -qam notes && git push -q origin main && git fetch -q
    }
    month() { "$here/prepare.sh" >/dev/null && echo "== $1" && cat CHANGELOG.md; }
    merge() { git push -q origin monthly-release:release && git checkout -q main; }
    # No blank lines before the later headings, as happens when written by hand.
    one='**New**\n\n- Tabs.\n**Changed**\n- Faster.\n**Fixed**\n- A crash.'
    note "$one"
    month first && git tag v1.0.1 && merge
    two='**New**\n\n- A clock.\n- Tabs.\n**Changed**\n- Faster.\n**Fixed**\n- A typo.\n- A crash.'
    note "$two"
    month second && merge
    three='**New**\n\n- A lamp.\n- A clock.\n- Tabs.\n**Changed**\n- Faster.\n- Slower.\n**Fixed**\n- A typo.\n- A crash.'
    note "$three"
    month repair
)
out=$(cd "$work" && headed 2>&1) || true
has() { [[ "$out" == *"$1"* ]] && echo yes || echo "no: $out"; }
check "every heading stays, with blank lines around it" "yes" "$(has '== first
# News

## 1.0.1

**New**

- Tabs.

**Changed**

- Faster.

**Fixed**

- A crash.

## 1.0.0')"
check "a month has only the headings it has news for" "yes" "$(has '== second
# News

## 1.0.2

**New**

- A clock.

**Fixed**

- A typo.

## 1.0.1')"
check "a version that published nothing keeps its one section" "yes" "$(has '== repair
# News

## 1.0.2

**New**

- A clock.
- A lamp.

**Fixed**

- A typo.

**Changed**

- Slower.

## 1.0.1')"

# The notes as this repository has them now.
mkdir real
printf '# News\n' >real/released.md
: >real/before.md
echo "- A commit." >real/commits.md
cp "$here/../../CHANGELOG.md" real/now.md
python3 "$here/changelog.py" 9.9.9 real >real/new.md
out=$(python3 - real 2>&1 <<'END'
import re, sys
now, new = (open(f"{sys.argv[1]}/{n}.md").read() for n in ("now", "new"))
found = re.search(r"^## Next\n(.*?)(?=^## |\Z)", now, re.S | re.M)
if found and found[1].strip():
    lines = lambda text: [line.rstrip() for line in text.splitlines() if line.strip()]
    heading = re.compile(r"\*\*[^*]+\*\*")
    section = new.split("## 9.9.9\n", 1)[1]
    assert sorted(lines(section)) == sorted(lines(found[1])), "lines lost or added"
    all = section.rstrip("\n").split("\n") + [""]
    for i, line in enumerate(all):
        if heading.fullmatch(line):
            assert not all[i - 1] and not all[i + 1], "no blank line at " + line
print("sound")
END
) || true
check "the notes of this repository keep their headings apart" "sound" "$out"

# What a run of release.yml builds.
git init -q plan
git -C plan remote add origin "$work/plan"
printf 'version = "1.1.0"\n' >plan/Cargo.toml
cp CHANGELOG.md plan
plan() (
    cd plan
    PATH="$work/bin:$PATH" GITHUB_SHA=new "$here/plan.sh" 2>&1 | tr '\n' ' '
)
check "a new version is built for every system" "commit=new macos=true windows=true linux=true any=true" "$(plan)"
check "a release that lacks one gets only that" "macos=true windows=false linux=false any=true" \
    "$(THERE="StoryLoom-windows-x64.zip StoryLoom-linux-x86_64.deb" plan)"
check "a whole release is left alone" "any=false" \
    "$(THERE="StoryLoom-windows-x64.zip StoryLoom-linux-x86_64.deb StoryLoom-macos-arm64.dmg" plan)"
check "a rehearsal builds everything" "macos=true windows=true linux=true any=true" \
    "$(DRY_RUN=1 THERE="StoryLoom-windows-x64.zip" plan)"

# The source: the commit, and the originals of the dictionaries that are under the GPL alone.
git init -q source
mkdir -p source/tools/dict source/assets/dictionaries
cat >source/assets/dictionaries/LICENSES.md <<'END'
| `cs` | Somebody | GPL 2 |
| `ko` | Somebody | GPL 3, the nouns Apache 2.0 |
| `ar` | Somebody | MPL 1.1 (also GPL 2) |
| `nl` | Somebody | BSD, below |
END
cat >source/tools/dict/sources.sh <<'END'
#!/bin/sh
mkdir -p "$1" && cd "$1" && shift
for l in "$@"; do echo "$l" >"$l.aff"; echo "${BROKEN:-$l}" >"$l.dic"; done
echo nouns >ko-nouns.txt
END
chmod +x source/tools/dict/sources.sh
for word in cs ko nouns; do echo $word | sha256sum; done >source/tools/dict/main.rs
git -C source add . && git -C source commit -qm source
echo later >source/later && git -C source add . && git -C source commit -qm later
source_of() { (cd source && "$here/source.sh" 1.1.0 HEAD~1 ../packed 2>&1); }
source_of
want="cs.aff cs.dic ko-nouns.txt ko.aff ko.dic"
packed=$(tar -tzf packed/StoryLoom-source.tar.gz)
check "the source has the originals of the GPL dictionaries" "is $want." \
    "is $(sed -n 's|^StoryLoom-1.1.0/tools/dict/originals/||p' <<<"$packed" | LC_ALL=C sort | paste -sd " ")."
check "and the program" "StoryLoom-1.1.0/tools/dict/main.rs" "$packed"
check "as it was at the commit" "0" "$(grep -c later <<<"$packed" || true)"
if out=$(BROKEN="not found" source_of); then code=0; else code=$?; fi
check "a damaged original stops it" "1 cs.dic is not the one" "$code $out"

# Whether a commit has passed.
green() { if PATH="$work/bin:$PATH" "$here/green.sh" abc 2>&1; then echo "go"; else echo "stop"; fi; }
check "a commit that passed may be proposed" "go" "$(PASSED=1 green)"
check "one that has not may not" "stop" "$(PASSED=0 green)"
check "nor one that nobody tested" "stop" "$(PASSED='' green)"

# The website and the notes promise exactly the files that the packages have.
cd "$here/../.."
made=$({
    sed -n 's/^    \([a-z0-9_]*\)) target=.*/StoryLoom-macos-\1.dmg/p' packaging/macos/package.sh
    grep -oh 'StoryLoom-windows-[a-z0-9-]*\.zip' packaging/windows/package.ps1
    sed -n 's/^OutputBaseFilename=\(.*\)/\1.exe/p' packaging/windows/storyloom.iss
    sed -n 's/.*out.[$]name\([.][A-Za-z.]*\)".*/StoryLoom-linux-x86_64\1/p' packaging/linux/package.sh
} | sort -u)
linked=$(grep -o 'releases/latest/download/StoryLoom-[^"]*' site/index.html | sed 's|.*/||' | sort -u)
check "the packages have seven files" "7" "$(wc -l <<<"$made")"
check "the website links to each and to nothing else" "same" "$(diff <(echo "$made") <(echo "$linked") && echo same)"
made+=$'\n'$(grep -oh 'StoryLoom-source[a-z.]*' .github/release/source.sh | sort -u)
while read -r name; do
    check "$name is made" "$name" "$made"
done < <(grep -oh 'StoryLoom-[a-z][A-Za-z0-9_-]*\.[a-zA-Z.]*[a-zA-Z]' .github/release/downloads.md README.md docs/releasing.md \
    crates/spell/data/LICENSES.md assets/LICENSES.md assets/dictionaries/LICENSES.md | sort -u)
exit "$failed"
