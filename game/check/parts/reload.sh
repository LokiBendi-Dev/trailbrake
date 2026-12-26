# Pages: the car's file read on the start screen, and as a drive ends

cp content/cars/roadster.car "$out/test.car"
printf '%s\n' "3950 key 62 1" "3960 key 62 0" "4000 key 19 1" "4050 key 19 0" "4380 key 62 1" "4390 key 62 0" \
    "${again[@]}" "6500 quit 0 0" > "$out/reload.hands"
handed reload --car "$out/test.car" --recordings "$out/recordings"
finish reload 1900
[ "$(grep -c "^Reload at tick" "$out/reload")" = 2 ] || late "the car wasn't read twice"
[ "$(grep -c "^Start at tick 0" "$out/reload")" = 1 ] || late "there was no second drive"
# The second car arrives in whichever drive is on by then.
sed -n 's/^recording: //p' "$out/reload" > "$out/files"
[ "$(wc -l < "$out/files")" = 2 ] || late "two drives left $(wc -l < "$out/files") recordings"
while read -r file; do
    bazel-bin/sim/replay/tool/tool play "$file" --on "$track" | grep "^the same states" || fail "$file comes out differently"
done < "$out/files"
