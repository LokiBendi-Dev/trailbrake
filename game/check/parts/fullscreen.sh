# Fullscreen, a window, fullscreen again, and out by F10, which does nothing while the car drives

size() { swaymsg -t get_tree | jq -r '.. | objects | select(.app_id? == "trailbrake") | "\(.rect.width)x\(.rect.height)"'; }
is_size() { # WANTED WHEN
    for _ in $(seq 20); do
        [ "$(size)" != "$1" ] || return 0
        sleep 0.1
    done
    late "$2, the game is $(size) and not $1"
}
printf '%s\n' "5000 key 68 1" "5100 key 68 0" "9000 key 68 1" "9100 key 68 0" "10000 key 19 1" "10100 key 19 0" \
    "11000 key 67 1" "11100 key 67 0" "12500 key 41 1" "12600 key 41 0" "13000 key 67 1" > "$out/full.hands"
shape=()
HANDS=$out/full.hands SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS=1 LD_PRELOAD=$CHECK_HANDS \
    start full 40 --data "$out/players/full" --recordings "$out/recordings"
is_size 1920x1080 "at the start"
sleep 5
is_size 1280x720 "after F11"
finish full 2000
shape=(--window)
