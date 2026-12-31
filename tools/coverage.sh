#!/usr/bin/env bash
# Runs every test and measures which lines of each crate they reach. Fails below the share
# given here, and names the files with the most lines no test reaches.
#
#     tools/coverage.sh                 any argument goes to tools/test.py
#
# Needs cargo-llvm-cov, and llvm-cov and llvm-profdata of the LLVM that rustc was built with.
# They are looked for in $STORYLOOM_TOOLS, on the PATH, in the Rust toolchain (component
# llvm-tools) and in /tmp/sl/tools; LLVM_COV and LLVM_PROFDATA name them directly.
set -euo pipefail
cd "$(dirname "$0")/.."

# Percent of the lines of each crate. Raise them when the tests get better.
least='{"core": 95.5, "io": 96.0, "spell": 97.6, "app": 92.8}'

sysroot=$(rustc --print sysroot)
llvm=$(rustc -vV | sed -n 's/^LLVM version: \([0-9]*\).*/\1/p')
places=("${STORYLOOM_TOOLS:-/tmp/sl/tools}")

# The first program of this name that runs and, for LLVM, has the major version of rustc.
find_tool() {
    local name=$1 version=${2:-} found
    while read -r found; do
        [ -n "$found" ] && [ -x "$found" ] || continue
        if [ -z "$version" ] || [[ $("$found" --version 2>/dev/null) == *"LLVM version $version."* ]]; then
            echo "$found"
            return
        fi
    done < <(
        find "$sysroot/lib/rustlib" -maxdepth 3 -name "$name" 2>/dev/null
        find "${places[@]}" -name "$name" -type f 2>/dev/null
        type -aP "$name"
    )
    echo "coverage: $name${version:+ of LLVM $version} is missing. See the top of tools/coverage.sh." >&2
    return 1
}
tool=$(find_tool cargo-llvm-cov)
LLVM_COV=${LLVM_COV:-$(find_tool llvm-cov "$llvm")}
LLVM_PROFDATA=${LLVM_PROFDATA:-$(find_tool llvm-profdata "$llvm")}
export LLVM_COV LLVM_PROFDATA

# A build of its own: everything is compiled with counters.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/storyloom-build}/coverage"
mkdir -p "$CARGO_TARGET_DIR"
environment=$("$tool" llvm-cov show-env --sh)
eval "$environment"
"$tool" llvm-cov clean --workspace --profraw-only

tools/test.py ${CARGO_BUILD_JOBS:+-j "$CARGO_BUILD_JOBS"} "$@"

"$tool" llvm-cov report --json --summary-only --output-path "$CARGO_TARGET_DIR/coverage.json"
python3 - "$CARGO_TARGET_DIR/coverage.json" "$least" <<'EOF'
import json, os, sys

files = json.load(open(sys.argv[1], encoding="utf-8"))["data"][0]["files"]
least = json.loads(sys.argv[2])
crates = {name: [0, 0] for name in least}
missed = []
for file in files:
    # The converter of the dictionaries borrows files of the app; it is not shipped.
    if "/tools/dict/" in file["filename"]:
        continue
    name = os.path.relpath(file["filename"], "crates")
    lines = file["summary"]["lines"]
    crate = crates.get(name.split(os.sep)[0])
    if crate is None:
        continue
    crate[0] += lines["covered"]
    crate[1] += lines["count"]
    missed.append((lines["count"] - lines["covered"], lines["percent"], name))

print("\nlines no test reaches")
for count, percent, name in sorted(missed, reverse=True)[:25]:
    print(f"{count:6}  {percent:5.1f} %  {name}")
print("\nlines reached by tests")
low = []
for name, (covered, count) in crates.items():
    share = 100 * covered / max(count, 1)
    print(f"{share:6.1f} %  {name:6} (at least {least[name]} %)")
    if share < least[name]:
        low.append(name)
if low:
    sys.exit(f"coverage: too low in {', '.join(low)}")
EOF
