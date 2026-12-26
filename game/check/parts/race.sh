# Pages: a race, left in the middle, and then a drive

# Down, Enter and Enter begin the race through its page. After some seconds come Escape, two up to "Start screen", Enter,
# "Leave", and "Drive", which has the focus. The line is for the real track only, whose start is in a bend.
printf '%s\n' "3800 key 81 1" "3840 key 81 0" "4000 key 40 1" "4040 key 40 0" "4300 key 40 1" "4340 key 40 0" \
    "10500 key 41 1" "10540 key 41 0" "10800 key 82 1" "10840 key 82 0" \
    "11000 key 82 1" "11040 key 82 0" "11200 key 40 1" "11240 key 40 0" "11500 key 81 1" "11540 key 81 0" \
    "11700 key 40 1" "11740 key 40 0" "12400 key 40 1" "12440 key 40 0" \
    "14000 quit 0 0" > "$out/race.hands"
handed race --track content/tracks/falkenbruch.track --race 3
finish race 5000
[ ! -e "$out/players/race/laps" ] || fail "a race left laps"
if grep -q "^Race: Racing" "$out/race"; then
    bazel-bin/simlab/race/races play "$out/players/race/recordings/"*.race || fail "the race comes out differently"
else
    late "the race didn't start"
fi
