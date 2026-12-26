# Pages: another drive, which leaves the session's alone

# Three down is "Another drive". The first Enter opens it, and Escape closes it.
printf '%s\n' "3800 key 81 1" "3850 key 81 0" "3900 key 81 1" "3950 key 81 0" "4000 key 81 1" "4050 key 81 0" \
    "4100 key 40 1" "4150 key 40 0" "5000 key 6 1" "5050 key 6 0" \
    "6500 key 41 1" "6550 key 41 0" "7000 key 19 1" "7050 key 19 0" "8500 quit 0 0" > "$out/sample.hands"
handed sample --sample-page --recordings "$out/recordings"
finish sample 1300
[ "$steps" -le 2000 ] || late "the session's car drove while a page showed another drive"
replays sample 0
