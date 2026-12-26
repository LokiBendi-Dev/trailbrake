# Recoveries, reloads with a good and a broken file, resets, faults and pauses
# Alone: it listens for gaps in the sound.

cp content/cars/roadster.car "$out/test.car"
start lifecycle 60 --script lifecycle --car "$out/test.car" --recordings "$out/recordings" --frames 1200
await lifecycle "^Recovery"
sed -i 's/^sprung_mass *=.*/sprung_mass = 900/' "$out/test.car"
await lifecycle "^Reload"
sed -i 's/^sprung_mass *=.*/sprung_mass = heavy/' "$out/test.car"
await lifecycle.err "the old car stays"
cp content/cars/roadster.car "$out/test.car"
finish lifecycle 12000 3
[ "$(jumps lifecycle)" = "Recovery Reload Reset Fault Fault Fault Reset Reload Reset Reset " ] || late "the jumps were: $(jumps lifecycle)"
line=$(grep -n '^sprung_mass' content/cars/roadster.car | cut -d: -f1)
grep -q "test.car: line $line: .*heavy" "$out/lifecycle.err" || fail "the broken file's message lacks the file or the line"
grep -q "^sound: 0 underruns" "$out/lifecycle" || late "lifecycle had gaps in its sound"
# Before each of the three faults, the state is spoilt, and that is a jump too.
replays lifecycle 13
