#!/bin/bash
# run.sh RUNNER HARNESS IO_HARNESS LIST: runs this shard's part of the tests in LIST with Rattle's own runner, and fails
# unless each one of them has a result. Bazel says which shard this is.
set -euo pipefail

# In s for each test. One that hangs in a loop runs out of computing time, which a busy PC takes no share of. One that
# only waits runs out of time.
computing=180 waiting=900

[ -z "${TEST_SHARD_STATUS_FILE:-}" ] || touch "$TEST_SHARD_STATUS_FILE"
part=$(mktemp) said=$(mktemp)
trap 'rm -f "$part" "$said"' EXIT
# The long ones often stand together, so each shard gets every so manieth.
awk -v shards="${TEST_TOTAL_SHARDS:-1}" -v shard="${TEST_SHARD_INDEX:-0}" '(NR - 1) % shards == shard' "$4" > "$part"

status=0
(ulimit -t $computing && exec "$1" "$2" "$3" "$part" $waiting) > "$said" || status=$?
cat "$said"
if grep -q '^FAILED .*: status 137$' "$said"; then
    echo "137: killed, after $computing s of computing or for lack of memory"
fi
if ! diff <(awk '{ print $2 }' "$part") <(sed -nE 's/^(ok|FAILED|ignored) +([^ :]+(::[^ :]+)*).*/\2/p' "$said"); then
    echo "FAILED: not each test of this shard has just one result"
    exit 1
fi
exit $status
