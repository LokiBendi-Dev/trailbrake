#!/bin/bash
# Runs one part of game/check.sh, which starts this on an invisible desktop:
#
#   game/check/part.sh NAME FOLDER
#
# FOLDER is empty and gets the part's files. It leaves its outcome in FOLDER/outcome: "passed", "failed", or "late" if
# all that is wrong can come from a busy computer. FOLDER/began has the time when the part had its desktop.
set -euo pipefail
cd "$(dirname "$0")/../.."
part=$1
out=$(realpath "$2")
date +%s.%N > "$out/began"

conclude() {
    local status=$?
    kill -KILL $(jobs -p) 2> /dev/null || true
    if [ "$is_failed" = 1 ]; then
        echo failed
    elif [ "$is_late" = 1 ]; then
        echo late
    elif [ "$status" != 0 ] || [ "$is_done" != 1 ]; then
        echo "FAILED $part: a command failed, or the part ended early" >&2
        echo failed
    else
        echo passed
    fi > "$out/outcome"
}
is_done=0 is_failed=0 is_late=0
trap conclude EXIT
trap 'exit 130' INT TERM HUP

. game/check/common.sh
. "game/check/parts/$part.sh"
is_done=1
