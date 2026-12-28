# The rules of a race: the wrong way, a blue flag, off the track, a ruling with its penalty, and a recording that has them

# The script goes backwards at the start, waits until the others come round, and cuts across to the other straight.
cp simlab/race/narrow.track "$out/narrow.track"
bazel-bin/simlab/race/races line "$out/narrow.track"
mkdir "$out/rules-player"
printf '[race]\nrules = penalties\n' > "$out/rules-player/settings.txt"
start rules 60 --data "$out/rules-player" --script rules --fast --mute --race 3 --track "$out/narrow.track" --recordings "$out/recordings" --frames 5900
finish rules 70000
told() { # KINDS
    sed -n "s/^\($1\) at tick [0-9]*: //p" "$out/rules" | sed 's/[0-9.]\{1,\}/N/g' | tr '\n' ';'
}
# Each of the others brings the blue flag along, unless two are close together. On its way across, the car may go the wrong
# way for a moment.
flags=$(told Flag | sed -E 's/(Blue: let them past;none;)+/\1/; s/none;Wrong way;none;$/none;/')
[ "$flags" = "Wrong way;none;Blue: let them past;none;" ] || fail "the driver was shown the flags: $flags"
cut=$(told 'Off the road\|Ruling')
[ "$cut" = "Off the track;none;You gained N s off the road: N s penalty;" ] || fail "the driver was told of the cut: $cut"
grep -qx 'Penalties: [1-9][0-9]* s in all' "$out/rules" || fail "the penalty isn't in the race"
bazel-bin/simlab/race/races play "$(recording_of rules)" "$out/narrow.track" > "$out/played" || fail "the race comes out differently"
grep -qx "with the rules on, and 1 rulings" "$out/played" || fail "the recording hasn't the ruling: $(cat "$out/played")"
