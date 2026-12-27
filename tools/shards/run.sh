#!/bin/bash
# run.sh RUNNER HARNESS IO_HARNESS LIST: runs this shard's part of the tests in LIST with Rattle's own runner, and fails
# unless each one of them has a result. Bazel says which shard this is.
set -euo pipefail

# In s for each test. One that hangs in a loop runs out of computing time, which a busy PC takes no share of. One that
# only waits runs out of time.
computing=180 waiting=900

shards=${TEST_TOTAL_SHARDS:-1} shard=0
[ "$shards" = 1 ] || shard=$TEST_SHARD_INDEX
[ -z "${TEST_SHARD_STATUS_FILE:-}" ] || touch "$TEST_SHARD_STATUS_FILE"
part=$(mktemp) said=$(mktemp)
trap 'rm -f "$part" "$said"' EXIT
# The long ones often stand together, so each shard gets every so manieth.
awk -v shards="$shards" -v shard="$shard" '(NR - 1) % shards == shard' "$4" > "$part"
[ -s "$part" ] || { echo "FAILED: there is no test for this shard, so there are fewer tests than \`shards\`"; exit 1; }

status=0
(ulimit -t $computing && exec "$1" "$2" "$3" "$part" $waiting) | tee "$said" || status=$?
if grep -q '^FAILED .*: status 137$' "$said"; then
    echo "137: killed, after $computing s of computing or for lack of memory"
fi
# Each in a line of its own, so that a failure to read either ends this.
wanted=$(awk '{ print $2 }' "$part")
got=$(sed -nE 's/^(ok|FAILED|ignored) +([^ :]+(::[^ :]+)*).*/\2/p' "$said")
if ! diff <(echo "$wanted") <(echo "$got"); then
    echo "FAILED: not each test of this shard has just one result, unless a test printed something itself"
    exit 1
fi
exit $status
