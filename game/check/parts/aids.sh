# ABS and traction control, switched while driving, in a pause, and around a reset, reloads and a fault

# Whether ABS holds a brake back after this many ticks of a recording.
abs_acts() { # FILE TICK
    bazel-bin/sim/replay/tool/tool state "$1" "$2" --on "$track" | tr -d ' \n' |
        grep -o 'caps:Caps{brakes:\[[^]]*' | grep -q '[[,]0\.'
}
cp content/cars/roadster.car "$out/test.car"
start aids 60 --script aids --car "$out/test.car" --recordings "$out/recordings" --frames 1465
await aids "^Reset"
sed -i 's/^sprung_mass *=.*/sprung_mass = 900/' "$out/test.car"
await aids "^Reload"
sed -i 's/^sprung_mass *=.*/sprung_mass = heavy/' "$out/test.car"
await aids.err "the old car stays"
# The last switches are after 23.8 s. The invisible screen isn't always as fast: 1465 frames took it 24.0 to 25.2 s, of
# which 0.8 are a pause.
finish aids 22900 1
[ "$(jumps aids)" = "Reset Reload Fault " ] || late "the jumps were: $(jumps aids)"
# Both start on, and what is switched twice in one frame says nothing.
# The script begins again after 24 s. A slow screen still gets to its first switches: traction control after 25 s, and ABS
# after 27.4 and 27.9 s.
[[ "$(switches aids ABS)" =~ ^"off on off on off on off on off on "("off "("on ")?)?$ ]] ||
    late "ABS went $(switches aids ABS)"
[[ "$(switches aids "Traction control")" =~ ^"off on off on off on off "("on ")?$ ]] ||
    late "traction control went $(switches aids "Traction control")"
# The fault is a jump of its own after the state is spoilt.
replays aids 4
# All of these are while the driver brakes. The script's times lack the 0.8 s of its pause here.
file=$(recording_of aids)
for tick in 3200 4300 8300 13400 18400 23000; do
    abs_acts "$file" $tick || late "ABS doesn't act at tick $tick, though it is on"
done
# Off while braking, since the pause, after the reset, after the good reload, and after the broken one and the fault.
for tick in 3700 7500 12700 17700 22500; do
    ! abs_acts "$file" $tick || late "ABS acts at tick $tick, though it is off"
done
