# The ghost, over a pause, a lap off the track, a recovery, a reset and changes of the car. Then an exercise

game/ring.sh > "$out/ring.track"
sed 's/^sprung_mass *=.*/sprung_mass = 900/' content/cars/roadster.car > "$out/heavy.car"
# As fast as it can. The fifth lap ends after 10,300 frames or so, and the next would after 1,150 more.
start ghost 120 --script ghost --fast --track "$out/ring.track" --compare "$out/heavy.car" --mute --data "$out/players/laps" --frames 10700
finish ghost 170000
# Each lap goes against the best one before it with the same car, and the car that comes back finds its own again. A lap
# that is the best is the next one's ghost at once, and any other changes nothing.
awk '
    function wrong(what) { print "  " what > "/dev/stderr"; is_wrong = 1; exit 1 }
    BEGIN { car = 0 }
    is_due && !/^The ghost drives/ { wrong("no ghost came of the best lap, of " best[car] " s") }
    /^Lap of/ {
        time = $3
        is_due = !/not valid/ && (!(car in best) || time < best[car])
        if (is_due) best[car] = time
        events = events (/not valid/ ? "off " : "lap ")
    }
    /^Reload/ { car = 1 - car }
    /^(Recovery|Reset|Reload)/ { events = events tolower($1) " " }
    /^There is no ghost/ { events = events "none " }
    /^The ghost drives/ {
        if ($7 != best[car]) wrong("the ghost drives " $7 " s and not " best[car])
        if (!is_due) events = events "ghost "
        is_due = 0
    }
    END { if (!is_wrong) print events }
' "$out/ghost" > "$out/events" || fail "a ghost isn't the best lap"
sed 's/^/  /' "$out/events"
expected="lap lap off recovery none ghost reset none ghost reload none lap reload none ghost lap "
[ "$(cat "$out/events")" = "$expected" ] || fail "that isn't: $expected"

valid=$(sed -n 's/^Lap of \([0-9.]*\) s, valid$/\1/p' "$out/ghost" | wc -l)
saved() { find "$out/players/laps/laps" -name "*.lap" | wc -l; }
[ "$(saved)" = "$valid" ] || fail "$valid laps counted, and $(saved) are saved"

# The next game has the ghost, shows a lap again, and deletes one.
# From rest, so that the ghost gets away.
start again 30 --script lap --fast --mute --data "$out/players/laps" --track "$out/ring.track" --frames 480
finish again 7000
# The script's first car is this one, and "best" is what the ghost drives in its last lap there.
best=$(find "$out/players/laps/laps/ring/roadster" -name "*.lap" -printf '%f\n' | sort | head -n 1 | sed 's/^0*\([0-9]*\)-.*/\1/')
drives=$(sed -n 's/^The ghost drives a lap of \([0-9.]*\) s$/\1/p' "$out/again" | tr -d . | tr '\n' ' ')
[ "$drives" = "$best " ] || fail "the next game's ghost drives $drives and not $best"
# "Laps", the best one, and "Watch". There it is stopped, goes on at a quarter, leaps on by the slider, has another
# camera, and stops once more. Then back to the lap, and "Delete" with a yes.
# Another lap may have taken just as long.
as_good() { find "$out/players/laps/laps/ring/roadster" -name "*$best-*" | wc -l; }
before=$(saved) equals=$(as_good)
taps 3300:key:81 3350:key:81 3400:key:81 3450:key:40 3800:key:40 4100:key:40 5000:key:40 5200:key:79 5300:key:40 5400:key:80 5500:key:40 6000:key:81 \
    6100:key:79 6200:key:79 6300:key:79 6500:key:6 7000:key:19 7500:key:41 7800:key:81 7850:key:81 7950:key:40 8700:key:81 \
    8800:key:40 > "$out/watch.hands"
echo "9500 quit 0 0" >> "$out/watch.hands"
printf '[driving]\nlivery = green\n' > "$out/players/laps/settings.txt"
handed watch --data "$out/players/laps" --track "$out/ring.track"
finish watch 0
[ "$(saved)" = $((before - 1)) ] || late "$before laps became $(saved) by deleting one"
[ "$(as_good)" = $((equals - 1)) ] || late "another lap than the best was deleted"
grep -qx "watched: Green" "$out/watch" || late "the watched lap has the livery $(sed -n "s/^watched: //p" "$out/watch")"
grep -q "^body: .*, 28 meshes of cars" "$out/watch" || fail "the watched lap's car left meshes behind"
# "Laps", the best one, and "Watch", but the graphics card has no room for its car. The page says so, and closes.
{ taps 3300:key:81 3350:key:81 3400:key:81 3450:key:40 3800:key:40 4100:key:40 6000:key:41; echo "7000 quit 0 0"; } > "$out/full-card.hands"
handed full-card --data "$out/players/laps" --track "$out/ring.track" --fail-upload 7
finish full-card 0
[ "$(grep -c "graphics card doesn't take the picture of the car to show" "$out/full-card.err")" = 1 ] ||
    late "a watched car that the graphics card refuses isn't told once"
grep -q "^body: .*, 28 meshes of cars" "$out/full-card" || fail "a refused car left meshes behind"

# An exercise on the ring: an attempt that is done, one off the track, one that is given up, one with a pause in it, and a
# pause in a lead-in, before which it had begun. Once it is ended, a lap counts, and only that one. Every jump of the
# exercise is in the recording. The ghost is the first drive, and then the first attempt, since no other is quicker. During the
# fourth attempt a faster start is asked for: the computer drives there, and after that attempt its drive is the first ghost.
start practice 60 --script practice --fast --track "$out/ring.track" --mute --data "$out/players/practice" \
    --recordings "$out/recordings" --frames 4500
finish practice 70000
track="$out/ring.track" replays practice 7
said=$(sed -n 's/^Exercise: //p; s/^\(Lap\) of .* s, \(.*\)$/\1 \2/p; s/^\(ABS is .*\)$/\1/p; s/^The ghost drives attempt \([0-9]*\) .*/ghost \1/p' "$out/practice" | sed 's/ of [0-9.]* s//' | paste -sd ';')
expected="Started;drive 0, Done;ghost 0;attempt 1, Done;ghost 1;attempt 2, Failed(OffTrack);attempt 3, Restarted;IsOn;attempt 4, Done;drive 0, Done;ghost 0;Ended;ABS is off;Lap valid"
faster=$(sed -n 's/^The start is at \([0-9.]*\) m.*/\1/p' "$out/practice" | paste -sd ' ')
awk -v speeds="$faster" 'BEGIN { split(speeds, at, " "); by = at[2] - at[1]; exit !(by > 0.4 && by < 1.6) }' ||
    fail "a start that is to be 1 m/s faster went from and to $faster m/s"
[ "$said" = "$expected" ] || fail "the exercise went \"$said\" and not \"$expected\""
[ "$(find "$out/players/practice/laps" -name "*.lap" | wc -l)" = 1 ] || fail "the lap after the exercise isn't saved, or something else is"

# A piece of that lap by the player's bar, from the start screen: "Laps", the lap, "Watch", and there from 2 to 6 s. The drive
# begins with the exercise then, in the moving car.
track="$out/ring.track"
practised() { sed -n 's/^Exercise: //p' "$out/$1" | paste -sd ';'; }
{ taps 3300:key:81 3350:key:81 3400:key:81 3450:key:40 3800:key:40 4100:key:40 4500:key:40 4600:key:81 4700:key:79 4900:key:81 \
    5000:key:81 5100:key:40 5200:key:82 5300:key:82 5400:key:79 5500:key:79 5600:key:81 5700:key:81 5800:key:79 5900:key:40
    } > "$out/piece.hands"
mkdir -p "$out/players/piece"
cp -r "$out/players/practice/laps" "$out/players/piece"
box=$out/players/piece/practice
mkdir -p "$box"
printf '[driving]\nai_agent = on\n' > "$out/players/piece/settings.txt"
handed piece --recordings "$out/recordings"
# The player's AI agent then wants another piece of that lap, from 3 to 5.5 s, which begins after the present attempt.
await piece "^Exercise: drive 0 "
printf '[practice]\nversion = 1\ntrack = ring\ncar = roadster\n[exercise 1]\ntitle = Piece\n[start 1]\nlap = %s\nfrom = 3\nto = 5.5\n' \
    "$(cd "$out/players/piece/laps/ring/roadster" && basename "$(ls ./*.lap)" .lap)" > "$box/piece.new"
mv "$box/piece.new" "$box/piece.exercise"
becomes piece running
kill -TERM "$(pgrep -P "$running")"
finish piece 200
replays piece "$(grep -c "^Attempt at tick" "$out/piece")"
grep -q "^first_time = 2.5$" "$box/piece.result" || late "the agent's piece of a lap isn't 2.5 s long"
[ "$(practised piece | cut -d';' -f1)" = "drive 0 of 4.000 s, Done" ] || late "a piece of a lap became \"$(practised piece)\""
# The last 2 s of a drive that waits: throttle for 5 s, "Watch this drive", to its end and back by 2 s, and to the end again.
{ taps 3300:key:40 8600:key:41 8900:key:81 8950:key:81 9000:key:81 9050:key:81 9200:key:40 9500:key:40 9600:key:81 9650:key:79 \
    9700:key:79 9750:key:79 9800:key:80 9850:key:81 9900:key:81 9950:key:40 10000:key:82 10050:key:82 10100:key:79 10150:key:79 \
    10200:key:81 10250:key:81 10300:key:79 10350:key:40
    printf '%s\n' "3400 key 26 1" "8550 key 26 0" "11000 quit 0 0"; } > "$out/last.hands"
track="$out/near.track" handed last --recordings "$out/recordings"
finish last 4000
track="$out/near.track" replays last 1
[ "$(practised last)" = "drive 0 of 2.000 s, Done" ] || late "the end of this drive became \"$(practised last)\""
