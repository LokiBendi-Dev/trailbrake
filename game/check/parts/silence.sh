# Without sound, and recordings that take the place of old ones or can't be written

# With 105 older recordings, of which 99 and the new one stay, and a file that is none of ours.
mkdir "$out/many"
for i in $(seq 105); do echo old > "$out/many/2026-01-01-$(printf %06d "$i")Z-old.replay"; done
echo mine > "$out/many/best.replay"
start mute 30 --script drive --mute --recordings "$out/many" --frames 120
finish mute 1500
[ "$(find "$out/many" -name '*-old.replay' | sort | head -n 1)" = "$out/many/2026-01-01-000007Z-old.replay" ] &&
    [ "$(find "$out/many" -type f | wc -l)" = 101 ] || fail "the folder of recordings keeps the wrong ones"
grep -qx "sound: none" "$out/mute" || fail "--mute isn't silent"
SDL_AUDIO_DRIVER=none-such start deaf 30 --script drive --recordings /proc/none-such --frames 120
finish deaf 1500
[ "$(grep -c "this drive isn't recorded: " "$out/deaf.err")" = 1 ] || late "a failed recording isn't told once"
grep -qx "sound: none" "$out/deaf" || fail "the game thinks that it has a sound device"
