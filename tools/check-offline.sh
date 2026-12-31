#!/usr/bin/env bash
# Fails if anything in StoryLoom could use a network: its crates on all three systems, its own
# source, and on Linux the functions the built program imports. What is allowed, and why, is in
# tools/check-offline.py. crates/app/tests/offline.rs proves that the running program is refused.
#
#     tools/check-offline.sh             builds StoryLoom and looks at it
#     tools/check-offline.sh <program>   looks at a program that is there already
set -euo pipefail
here=$PWD
cd "$(dirname "$0")/.."

if [ $# -gt 0 ]; then
    program=$(cd "$here" && realpath "$1")
elif [ "$(uname)" = Linux ]; then
    cargo build --quiet --locked -p storyloom
    program=${CARGO_TARGET_DIR:-target}/debug/storyloom
fi
python3 tools/check-offline.py ${program:+"$program"}
