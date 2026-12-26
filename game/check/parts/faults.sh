# Pages: a fault as a pause opens, the third of which stops the drive, and a start from there

printf '%s\n' "4000 key 19 1" "4050 key 19 0" "4500 key 41 1" "4550 key 41 0" "5000 key 19 1" "5050 key 19 0" \
    "5500 key 41 1" "5550 key 41 0" "6000 key 19 1" "6050 key 19 0" "6500 key 41 1" "6550 key 41 0" "6600 key 19 1" \
    "6650 key 19 0" "7300 key 40 1" "7350 key 40 0" "9000 quit 0 0" > "$out/stopped.hands"
handed stopped --recordings "$out/recordings" --fault-at-pause
finish stopped 2700 3
[ "$(jumps stopped)" = "Fault Fault Fault Reset " ] || late "the jumps were: $(jumps stopped)"
replays stopped 7
