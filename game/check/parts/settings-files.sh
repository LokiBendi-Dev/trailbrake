# Settings: a damaged file, and a folder that can't be written

player=$out/players/settings
mkdir -p "$player"
printf '[controls]\nrumble = loud\nwheel = 900\n[driving]\nabs = off\n' > "$player/settings.txt"
cp "$player/settings.txt" "$out/damaged-before"
echo "4000 quit 0 0" > "$out/damaged.hands"
handed damaged --data "$player"
finish damaged 0
grep -q "settings.txt, line 2: .rumble. needs a number" "$out/damaged.err" || fail "a wrong line isn't told"
cmp -s "$player/settings.txt" "$out/damaged-before" || fail "a damaged file changed without need"
{ taps 3500:key:19 4000:key:30; echo "6000 quit 0 0"; } > "$out/mended.hands"
handed mended --data "$player" --recordings "$out/recordings"
finish mended 2000
cmp -s "$player/settings.txt.damaged" "$out/damaged-before" || late "the damaged file is gone"
for line in "abs = on" "rumble = 100" "wheel = 900"; do is_set "$line" "after a damaged file"; done
{ taps 3500:key:19 4000:key:30 6000:key:30; echo "8000 quit 0 0"; } > "$out/nowhere.hands"
handed nowhere --data /proc/none-such --recordings "$out/recordings"
finish nowhere 4000
[ "$(grep -c "settings can't be saved" "$out/nowhere.err")" = 1 ] || late "settings that can't be saved aren't told once"
[ "$(switches nowhere ABS)" = "off on " ] || late "without a folder, ABS went $(switches nowhere ABS)"
