# Driving, resizing, hiding and showing
# Alone: it shows that frames and ticks keep their pace.

# `game/check.sh SECONDS` drives for longer.
seconds=${CHECK_SECONDS:-20}
start drive $((seconds * 3 + 30)) --script drive --frames $((seconds * 60)) --picture "$out/picture"
pause=$(awk "BEGIN { print $seconds / 10 }")
sleep "$pause"
window resize set 900 500
sleep "$pause"
window resize set 400 700
sleep "$pause"
window move container to workspace 2
sleep "$pause"
window move container to workspace 1
sleep "$pause"
for i in $(seq 20); do window resize set $((300 + i * 20)) $((200 + i * 10)); sleep 0.05; done
sleep "$pause"
window fullscreen enable
sleep "$pause"
window fullscreen disable
# The script pauses for half a second in 24.
finish drive $((seconds * 900))
grep -qx 'recording: none' "$out/drive" || fail "a script was recorded without being asked to"
[ "$(head -c 15 "$out/picture" | tr '\n' ' ')" = "P6 1280 720 255" ] || fail "that isn't a picture"
[ "$(stat -c %s "$out/picture")" = $((1280 * 720 * 3 + 16)) ] || fail "the picture has the wrong size"
