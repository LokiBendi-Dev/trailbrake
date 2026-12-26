# Sound, also with frames that are held up by 50 ms
# Alone: it listens for gaps.

gaps() { sed -n 's/^sound: \([0-9]*\) underruns.*/\1/p' "$out/$1"; }
for rate in 60 30; do
    # Even frames leave no gap. A frame that is held up may leave one, and the queue then expects those that follow.
    # Other work on this machine can hold a frame up for longer, but hardly three times in a row.
    for stall in 0 50; do
        most=$((stall / 25))
        for attempt in 1 2 3; do
            start "sound$rate" 40 --script drive --frame-rate $rate --stall $stall --frames $((rate * 8))
            finish "sound$rate" 7000
            [ "$(gaps "sound$rate")" -gt "$most" ] || break
            echo "  attempt $attempt had $(gaps "sound$rate") gaps"
        done
        [ "$(gaps "sound$rate")" -le "$most" ] || late "there were gaps in the sound at $rate Hz, held up by $stall ms"
    done
done
