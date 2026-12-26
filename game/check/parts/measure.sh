# The graphics card's times, over a lap and for each place
# Alone: the graphics card's time counts.

timeout -k 5 120 $CHECK_GAME --measure --size 640x360 --validation > "$out/measure" 2>&1 || fail "--measure ended with $?"
sed 's/^/  /' "$out/measure"
grep -q "^graphics card: median [0-9.]* ms" "$out/measure" || fail "--measure gave no time"
grep -qx "validation errors: 0" "$out/measure" || fail "--measure had validation errors"
