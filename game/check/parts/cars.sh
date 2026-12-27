# The car: chosen on the start screen, back and forth and while it is read, each with its own setup

player=$out/players/cars
# Two up to "Car", to the GT3, down to "Car setup" before it has come, two steps more on its front bar, and back. Then the
# roadster, the GT3 and "Drive", in the same moment. From the pause to the start screen, and "Drive" right after the
# roadster.
{ taps 3250:key:82 3300:key:82 3350:key:79 3400:key:81 3450:key:81 3500:key:81 3550:key:81 3600:key:81 3650:key:81 3700:key:40 4300:key:81 4350:key:81 \
      4450:key:79 4550:key:79 4700:key:41 4900:key:82 4950:key:82 5000:key:82 5050:key:82 5100:key:82 5150:key:82 5200:key:80 5250:key:79 \
      5260:key:19 6500:key:41 6600:key:82 6650:key:82 6750:key:40 6950:key:82 7000:key:82 7050:key:80 7060:key:19
  echo "8200 quit 0 0"; } > "$out/cars.hands"
handed cars --data "$player" --recordings "$out/recordings"
finish cars 1500
! grep -q "^Reload at tick [1-9]" "$out/cars" || fail "a drive began before its car had come"
# The last car of each drive, by its mass and its front bar.
driven=$(while read -r file; do
    bar=$(grep -a "^anti_roll" "$file" | tail -n 2 | head -n 1 | sed 's/.*= *//')
    echo "$(grep -a "^sprung_mass" "$file" | tail -n 1 | sed 's/.*= *//') $bar"
done < <(sed -n 's/^recording: //p' "$out/cars") | tr '\n' ' ')
[ "$driven" = "1194 55000 880 12000 " ] || late "the cars and front bars of the two drives were $driven"
[ "$(ls "$player/setups")" = $'gt3\ngt3.txt' ] || late "the GT3's setup is in $(ls "$player/setups")"
is_set "car = roadster" "after the last change"
