# The track: chosen on the start screen, back and forth and while it is built, and one that can't be had

player=$out/players/tracks
# Up to "Track", from the check's own one to the Rabenkamm, on to the Falkenbruchring, back, and "Drive" in the same
# moment. Escape, and from the pause to the start screen. Then the Falkenbruchring and "Drive" again.
{ taps 3300:key:82 3400:key:80 3500:key:80 3600:key:79 3610:key:19 6000:key:41 6100:key:82 6150:key:82 6250:key:40 \
      6500:key:82 6600:key:80 6610:key:19
  echo "9000 quit 0 0"; } > "$out/tracks.hands"
handed tracks --all-tracks --data "$player" --recordings "$out/recordings"
finish tracks 1500
[ "$(sed -n 's/^track: \([a-z]*\),.*/\1/p' "$out/tracks" | tr '\n' ' ')" = "rabenkamm falkenbruch " ] ||
    late "it went to other tracks: $(grep "^track: " "$out/tracks")"
# Each drive was on the track of its name. What the start screen recorded before is without a step.
driven=0
for name in rabenkamm falkenbruch; do
    for file in "$out"/recordings/*"$name"*; do
        [ -e "$file" ] || continue
        bazel-bin/sim/replay/tool/tool play "$file" --on "content/tracks/$name.track" | grep "^the same states" ||
            fail "$file isn't a drive on $name"
        driven=$((driven + 1))
    done
done
[ "$driven" = 2 ] || late "there are $driven recordings of the two tracks"
is_set "track = falkenbruch" "after the last change"

# The graphics card refuses the Rabenkamm, and the Falkenbruchring's file is damaged. Both times the old track stays, and
# the drive is on it.
mkdir -p "$out/content/tracks"
ln -s "$PWD"/content/{cars,images} "$out/content/"
cp content/tracks/rabenkamm.track "$out/content/tracks/"
echo nonsense > "$out/content/tracks/falkenbruch.track"
player=$out/players/refused
{ taps 3300:key:82 3400:key:80 5200:key:80 5250:key:80 5260:key:19; echo "6800 quit 0 0"; } > "$out/refused.hands"
handed refused --all-tracks --content "$out/content" --fail-track 7 --recordings "$out/recordings"
finish refused 300
grep -q "^track: near," "$out/refused" || late "the old track didn't come back"
grep -q "the old track stays: .*falkenbruch" "$out/refused.err" || late "the damaged track wasn't refused"
grep -q "^recording: .*near" "$out/refused" || late "there was no drive on the old track"
