#!/bin/bash
# Checks that two compilers' programs simulate the same drives to the last bit, with driven rear and driven front wheels.
#   same_hashes.sh RATTLE STOCK    two builds of simlab
set -euo pipefail
cars=$(dirname "$0")/../content/cars
for car in roadster touring; do
    exec {two}< <("$2" hashes "$cars/$car.car")
    one=$("$1" hashes "$cars/$car.car")
    other=$(cat <&"$two")
    if [ "$one" != "$other" ]; then
        echo "same_hashes.sh: Rattle and stock Rust simulate different drives of $car.car. They part here, Rattle first:" >&2
        parts=$(diff <(echo "$one") <(echo "$other") || true)
        grep -m1 '^<' <<<"$parts" >&2
        grep -m1 '^>' <<<"$parts" >&2
        echo "Something in the step gives other bits, such as a function of the standard library: see docs/spikes/S2.md" >&2
        exit 1
    fi
    echo "$car.car: the same states in all $(grep -c ' m/s, ' <<<"$one") seconds"
done
