# Settings: the mouse speed, by the same push on two speeds

aside=()
for speed in 50 200; do
    mkdir -p "$out/players/speed$speed"
    printf '[controls]\nmouse_speed = %s\n' "$speed" > "$out/players/speed$speed/settings.txt"
    { taps 3500:key:19 4000:key:16; echo "4100 key 26 1"; echo "5000 mouse 60 0"; echo "7000 quit 0 0"; } > "$out/speed$speed.hands"
    handed "speed$speed" --recordings "$out/recordings"
    finish "speed$speed" 2500
    aside+=("$(state "$(recording_of speed$speed)" 3000 x)")
done
expect "${aside[0]} > 0.02 && ${aside[1]} > 2 * ${aside[0]}" "the mouse speed changes nothing"
