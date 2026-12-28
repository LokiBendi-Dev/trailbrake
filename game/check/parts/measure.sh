# The graphics card's times, over a lap and for each place
# Alone: the graphics card's time counts.

timeout -k 5 120 $CHECK_GAME --measure --size 640x360 --validation > "$out/measure" 2>&1 || fail "--measure ended with $?"
sed 's/^/  /' "$out/measure"
grep -q "^graphics card: median [0-9.]* ms" "$out/measure" || fail "--measure gave no time"
grep -qx "validation errors: 0" "$out/measure" || fail "--measure had validation errors"

# The player's own test: "Settings", the tab "Display", up from its first item to its last, "Test the graphics card". It is
# stopped, and begins again. Once it is done, its only button copies the results. Vulkan's validation, which the run above
# has, would double its time and leave the card idle in between.
validation=()
door=(3300:key:81 3350:key:81 3400:key:81 3450:key:81 3500:key:81 3600:key:40 3700:key:78 3800:key:82 3900:key:40)
{ taps "${door[@]}" 4700:key:41 4900:key:40 13000:key:40; echo "13400 quit 0 0"; } > "$out/player.hands"
handed player
finish player 0
for level in Low Medium High; do
    grep -qE "^$level at [0-9]+%: [0-9.]+ ms \([0-9]+ fps\), hardest [0-9.]+ ms" "$out/player" || late "the player's test has no times for $level"
done
grep -qE "^card: .*[A-Z]" "$out/player" || late "the player's test doesn't name the graphics card"
grep -qx "graphics test: copied, Ok(())" "$out/player" || late "the results weren't copied"
[ "$(grep -cx "graphics test: low" "$out/player")" = 2 ] || late "the test didn't begin twice"
[ "$(grep -c "^High at" "$out/player")" = 1 ] || late "a test that was stopped has results"
grep -qx "quality: medium, at a scale of 100%" "$out/player" || fail "the test left its own quality behind"
