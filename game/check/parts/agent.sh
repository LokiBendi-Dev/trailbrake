# Exercises from an AI agent: files that come before the game, on the start screen, during an exercise, and for another car

player=$out/players/agent
box=$player/practice
mkdir -p "$box"
printf '[driving]\nai_agent = on\n' > "$player/settings.txt"
# As the agent's program does it: under another name first. The start is on the long straight, where nobody has to steer.
plan() { # NAME CAR TITLE SPEED
    printf '[practice]\nversion = 1\ntrack = %s\ncar = %s\n[exercise 1]\ntitle = %s\nnote = Just roll.\ntyres = cold\n[start 1]\nplace = 200\nspeed = %s\n[end 1]\nplace = 260\n' \
        near "$2" "$3" "$4" > "$box/$1.new"
    mv "$box/$1.new" "$box/$1.exercise"
}

plan 1-early roadster Early 30
# The button for it is the one below "Drive".
taps 9000:key:81 9300:key:40 > "$out/agent.hands"
handed agent --recordings "$out/recordings"
becomes 1-early missed
grep -q "^agent = on" "$box/game.txt" || late "the game doesn't say what it is doing"
plan 2-first roadster "First one" 30
becomes 2-first waiting
becomes 2-first running
await agent "^Exercise: attempt 1 "
plan 3-other gt3 "For another car" 30
becomes 3-other refused
plan 4-second roadster "Second one" 25
becomes 4-second running
plan 5-late roadster "Too late" 30
becomes 5-late waiting
kill -TERM "$(pgrep -P "$running")"
finish agent 5000
for line in "2-first over" "3-other refused" "4-second over" "5-late missed"; do
    [ "$(state_of "${line% *}")" = "${line#* }" ] || late "at the end, ${line% *} is $(state_of "${line% *}")"
done
speed() { sed -n 's/^speed = //p' "$box/$1.result"; }
expect "$(speed 2-first) > 29.5 && $(speed 2-first) < 30.5 && $(speed 4-second) > 24.5 && $(speed 4-second) < 25.5" "the starts"
# At least the first attempt, with its verdict.
grep -q "^1, 0, " "$box/2-first.result" || late "the first attempt isn't in the result"
[ ! -e "$box/game.txt" ] || fail "a game that is closed still says that it runs"
replays agent "$(grep -c "^Attempt at tick" "$out/agent")"
