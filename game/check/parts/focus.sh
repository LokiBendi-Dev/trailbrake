# Losing the focus pauses

# A window has the focus only if there is a keyboard, and wtype makes one.
if command -v wtype > /dev/null; then
    wtype -s 20000 x &
    keyboard=$!
    start focus 30 --go --frames 360
    sleep 2
    swaymsg workspace 2 > /dev/null
    sleep 1
    swaymsg workspace 1 > /dev/null
    finish focus 1000
    kill "$keyboard" 2> /dev/null || true
    # It ran for 6 s, and stayed paused for the last 4.
    [ "$steps" -le 4000 ] || late "the game went on without the focus"
    replays focus 0
    [ "$(ls "$XDG_DATA_HOME/trailbrake/recordings" | wc -l)" = 1 ] || fail "the driver's recording is in the wrong place"
else
    echo "  skipped, since wtype isn't installed"
fi
