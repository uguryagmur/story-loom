#!/usr/bin/env bash
# Whether ci.yml has passed for a commit of this repository. A run for a pull
# request does not count: it may come from a stranger.
#     green.sh COMMIT
set -euo pipefail
passed=$(gh run list --workflow ci.yml --commit "$1" --event push --status success --limit 1 --json databaseId --jq length)
echo "$1: ${passed:-0} complete runs of ci.yml"
[ "${passed:-0}" -gt 0 ]
