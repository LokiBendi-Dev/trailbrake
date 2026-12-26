# Tyres that get hot, and are kept or changed

cp content/cars/roadster.car "$out/test.car"
start tyres 60 --script tyres --no-abs --no-tc --cold-tyres --car "$out/test.car" --recordings "$out/recordings" --frames 1080
await tyres "^Reload"
sed -i 's/^start_core *=.*/start_core = 1000/' "$out/test.car"
await tyres.err "the old car stays"
finish tyres 16500 1
grep -q "tyre_heat" "$out/tyres.err" || fail "the broken file's message doesn't name the tyres"
[ "$(jumps tyres)" = "Recovery Fault Recovery Reload Reset " ] || late "the jumps were: $(jumps tyres)"
replays tyres 6
file=$(recording_of tyres)
before="20 0" after=$(tyre "$file" 1)
holds "a > 19.9 && a < 20.5 && v < 1e-5" "a cold start"
for jump in $(sed -n 's/^\(Recovery\|Fault\|Reload\|Reset\) at tick \([0-9]*\)$/\1:\2/p' "$out/tyres"); do
    tick=${jump#*:}
    # A reset starts the state's ticks again, so it is as far before the script's 17 s as the state then counts.
    if [ "${jump%:*}" = Reset ]; then
        since=$(bazel-bin/sim/replay/tool/tool state "$file" 17000 --on "$track" | sed -n 's/^ *tick: \([0-9]*\),$/\1/p' | head -n 1)
        tick=$((17000 - ${since:-0}))
    fi
    # The game tells of a jump up to a frame later.
    before=$(tyre "$file" $((tick - 40))) after=$(tyre "$file" $((tick + 2)))
    echo "  ${jump%:*} at tick $tick: $before, then $after"
    if [[ ${jump%:*} = Re[ls]* ]]; then
        holds "b > 30 && w > 1e-4 && a < 20.5 && v < 1e-5" "a ${jump%:*}"
    else
        holds "b > 30 && w > 1e-4 && a > b - 3 && a < b + 3 && v >= w && v < w + 1e-4" "a ${jump%:*}"
    fi
done
