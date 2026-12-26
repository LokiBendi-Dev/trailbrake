# A whole lap of the real track

# As fast as it can, so this says nothing of sound and pace. `real-lap` drives the same in real time.
track=content/tracks/falkenbruch.track
start lap 200 --script lap --fast --recordings "$out/recordings" --frames 12300
finish lap 180000
! grep -q " 0 pieces with" "$out/lap" || fail "the track has no picture"
grep -q "^Lap of .*, valid" "$out/lap" || fail "no valid lap"
replays lap 0
