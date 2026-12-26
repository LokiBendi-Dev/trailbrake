# Pages: two drives within a second, and one whose file can't be written before one whose can

hands_twice=("4000 key 19 1" "4050 key 19 0" "${again[@]}")
printf '%s\n' "${hands_twice[@]}" "4900 quit 0 0" > "$out/twice.hands"
handed twice --recordings "$out/recordings"
finish twice 450
grep -qx "Start at tick 0" "$out/twice" || late "there was no second drive"
replays twice 0 0
echo "in the way" > "$out/blocked"
printf '%s\n' "${hands_twice[@]}" "8000 quit 0 0" > "$out/late.hands"
handed late --recordings "$out/blocked"
await late "^Start at tick 0"
rm "$out/blocked"
finish late 3000
[ "$(grep -c "this drive isn't recorded: " "$out/late.err")" = 1 ] || late "a failed recording isn't told once"
replays late 0
