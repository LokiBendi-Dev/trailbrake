#!/bin/bash
# Builds, proves and tests everything, and compiles the simulation crates with stock Rust. Run it before a merge.
#   ci.sh            uses the shared cache, so it proves only what is new
#   ci.sh --cold     uses no cache at all, for a milestone; Rattle's library alone takes three minutes
#   ci.sh STEP...    only these steps, and those that they need
#   ci.sh --list     the names of the steps
# Steps that need nothing of each other run side by side, and those that measure time run alone. target/ci/STEP.txt has
# what each one said, and a failure in any fails the whole. Tests tagged `gpu` need the owner's desktop, so they are built
# and not run.
set -euo pipefail
cd "$(dirname "$(realpath "${BASH_SOURCE[0]}")")"

# NAME THREADS MB [AFTER...], as tools/together wants it. Threads and memory are what each was measured to use, and the
# long ones come first. What builds with tools/rbuild waits in that queue besides, which has a limit of its own.
steps='
build         8 6000
stock         4 2000
windows       4 2000
files         1  200
backend       2  500
platform      2  500
setups       10 1000 build
tests         4 4000 build
races         4  500 build
verdict       1 2000 build
laps          1  300 build
conditions    1  300 build
wine          2 1000 build windows
same          2  500 build stock
kerbs         1  300 build stock
wheel         1  300 build stock
rig           1  300 build
handling      1  300 build
physics       1  300 build
input         1  300 build
model         1  300 build
store         2  300 build
server        4 1000 build
speed       all  300 build
stock-speed all  300 stock
'

# Shows only the last line of what a program says, unless it fails.
last() { # NAME COMMAND...
    local said=target/$1.txt
    shift
    "$@" > "$said" 2>&1 || { cat "$said"; return 1; }
    tail -n 1 "$said"
}

step() {
    case $1 in
        files)
            # What may depend on what, that no crate assumes anything, and that all tests are run.
            tools/check_packages.py
            # The library's elementary functions give other bits with each compiler.
            tools/own_functions.py sim simlab types text game/input/src game/session net server
            # Stock Rust compiles a copy of the clock without its contracts, and the track file is made from its layout.
            sim/timing/clock/for_stock.py --check
            tools/track/track.py --check
            tools/track/test_track.py
            # The car's model is made from what Blender wrote, and fits the car file.
            tools/model/convert.py --check
            tools/model/test_convert.py
            # That the comparison of pictures in game/check.sh notices small changes.
            tools/looks --test
            ;;
        build) tools/rbuild ${CI_COLD:+--cold} build //... ;;
        verdict)
            # A green build doesn't show that the simulator is proved, so this looks at where the program comes from.
            for program in //simlab //simlab/lap //simlab/race:races //server; do tools/verdict.py "$program"; done
            ;;
        tests) tools/rbuild test --test_tag_filters=-gpu //... ;;
        input) last input bazel-bin/game/input/lab/lab ;;
        model) last model bazel-bin/game/model/lab/lab content/cars/roadster.model content/cars/roadster.car ;;
        # Window, devices and sound of the backend, and then its steering wheels.
        platform) last platform backend/tests/platform.sh ;;
        backend) last wheels backend/tests/wheel.sh ;;
        # Saving files.
        store) game/store/lab/check.sh ;;
        # The vehicle suite, which also measures how long a step takes.
        speed) last simlab bazel-bin/simlab/simlab all ;;
        # A second model of the car in Python that has to agree.
        handling) simlab/check/handling.py bazel-bin/simlab/simlab | tail -n 1 ;;
        conditions) simlab/check/conditions.sh bazel-bin/simlab/simlab bazel-bin/game/input/lab/lab ;;
        # Whether best laps still count: the drives that tell. If they changed, it says what to do.
        physics) bazel-bin/simlab/physics/physics check ;;
        # Tyres and driveline.
        rig) last rig bazel-bin/simlab/rig/rig all target/rig ;;
        laps)
            local track=content/tracks/falkenbruch
            last lap bazel-bin/simlab/lap/lap $track.track check line target/falkenbruch.line
            # The opponents drive this line, so it has to be the one of today's track, car and driver.
            cmp target/falkenbruch.line $track.line || {
                echo "the practised line has changed: copy target/falkenbruch.line to content/tracks/ and commit it"
                return 1
            }
            last lap-kerbs bazel-bin/simlab/lap/lap $track.track kerbs laps 4 check
            ;;
        races)
            # Whether recorded races can still be played. If not, it says what to do.
            bazel-bin/simlab/race/races rules check
            last races bazel-bin/simlab/race/races check
            # How well the opponents race. After a change to them, run it without --few.
            tools/check_races bazel-bin/simlab/race/races --few
            ;;
        server) server/check.sh bazel-bin/server/server bazel-bin/server/crowd/crowd target/server ;;
        # Setups of the car.
        setups) last setups tools/check_setups ;;
        stock) sim/stock.sh test ;;
        stock-speed) sim/target/simlab ;;
        # From here on: the same results from both compilers.
        same)
            sim/elementary/accuracy.py measure bazel-bin/sim/elementary/probe/probe sim/target/probe --count 3000
            sim/same_hashes.sh bazel-bin/simlab/simlab sim/target/simlab
            sim/target/physics check
            sim/target/races rules check
            local tool=sim/replay/tool
            $tool/compare.sh bazel-bin/$tool/tool sim/target/replay_tool
            $tool/compare.sh bazel-bin/$tool/tool sim/target/replay_tool content/tracks/falkenbruch.track
            sim/trace/tool/compare.sh bazel-bin/sim/trace/tool/tool sim/target/trace_tool
            ;;
        kerbs)
            last kerbs bazel-bin/simlab/kerbs/kerbs check content/cars/roadster.car
            last kerbs-live bazel-bin/simlab/kerbs/kerbs check @live
            # With `&&` after it, a difference wouldn't stop this script.
            sim/target/kerbs check content/cars/roadster.car | diff target/kerbs.txt -
            echo "the same drives over kerbs from both compilers"
            ;;
        wheel)
            last wheel bazel-bin/simlab/wheel/wheel_lab check
            sim/target/wheel_lab check | diff target/wheel.txt -
            echo "the same steering wheel from both compilers"
            ;;
        # The game compiles for Windows, and the simulation gives the same bits there. What needs a window is for
        # tools/windows/check --window.
        windows) tools/windows/build ;;
        wine) tools/windows/check ;;
        *) echo "ci.sh: there is no step $1" >&2; return 2 ;;
    esac
}

only=
case ${1:-} in
    "") ;;
    --cold) export CI_COLD=1 ;;
    --list) awk 'NF { print $1 }' <<< "$steps"; exit ;;
    --step)
        # For tools/together, in a shell of its own: a failure in the middle of a step has to end it.
        step "$2"
        exit
        ;;
    -*) sed -n '2,9s/^# \{0,1\}//p' "$0" >&2; exit 2 ;;
    *)
        # With what each needs, and what that needs.
        only=" $* "
        for name in "$@"; do
            line=$(awk -v name="$name" '$1 == name' <<< "$steps")
            [ -n "$line" ] || { echo "ci.sh: there is no step $name. \`ci.sh --list\` names them" >&2; exit 2; }
            read -r _ _ _ after <<< "$line"
            only+="$after "
        done
        steps=$(awk -v only="$only" 'index(only, " " $1 " ")' <<< "$steps")
        ;;
esac
mkdir -p target
rm -rf target/ci
tools/together target/ci ./ci.sh --step <<< "$steps"
[ -n "$only" ] || echo "ci.sh: everything passes"
