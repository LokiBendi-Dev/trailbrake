# A minimised window pauses

{ taps 3500:key:19; printf '%s\n' "4500 small 1 0" "5000 small 0 0" "7500 quit 0 0"; } > "$out/small.hands"
handed small --recordings "$out/recordings"
finish small 700
[ "$steps" -le 1300 ] || late "the game went on while it was minimised"
replays small 0
