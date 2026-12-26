# A whole lap of the real track in real time, for a release
# Alone: it listens for gaps in the sound.

# The lap ends after 200.9 s, and 11,800 frames of the invisible screen can be over before that.
track=content/tracks/falkenbruch.track
start lap 300 --script lap --recordings "$out/recordings" --frames 12300
finish lap 180000
grep -q "^sound: 0 underruns" "$out/lap" || late "there were gaps in the sound on the track"
! grep -q " 0 pieces with" "$out/lap" || fail "the track has no picture"
grep -q "^Lap of .*, valid" "$out/lap" || late "no valid lap"
replays lap 0
