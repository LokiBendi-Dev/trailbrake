# Pages: what is held while one opens and closes

# The arrow up moves the focus from "Drive", so it doesn't drive until it is pressed anew. It is then held over a pause,
# where it moves nothing, so Enter goes on. A shift, a reset, a switch and a camera there do nothing, also not later.
options=(--manual)
hands arrow 2400 "3500 key 82 1" "4000 key 19 1" "4100 key 19 0" "5000 key 41 1" "5100 key 41 0" "5150 key 82 0" \
    "5200 key 41 1" "5300 key 41 0" "5400 key 82 1" "6000 key 19 1" "6100 key 19 0" "6200 key 8 1" "6250 key 8 0" \
    "6300 key 21 1" "6350 key 21 0" "6400 key 30 1" "6450 key 30 0" "6500 key 6 1" "6550 key 6 0" "6900 key 40 1" \
    "7000 key 40 0" "8000 quit 0 0"
options=()
file=$(recording_of arrow)
# The car starts at y = -40.
expect "$(state "$file" 900 y) < -39.9" "an arrow that the menu used drove the car"
expect "$(state "$file" $((steps - 10)) y 2) > $(state "$file" 1600 y 2) + 2" "an arrow held over a pause didn't drive on"
[ "$(state "$file" $((steps - 10)) seen_up)" = 0 ] || late "a shift in a pause counted later"
[ -z "$(switches arrow ABS)" ] || late "a key on a page switched ABS"
# The trigger drives on as it stands. The stick is down when the pause opens, so it moves nothing, and A goes on.
hands trigger 1700 "3600 axis 5 32767" "4000 button 6 1" "4100 button 6 0" "4500 axis 1 32767" "5000 button 6 1" \
    "5100 button 6 0" "6000 button 0 1" "6100 button 0 0" "7000 quit 0 0"
file=$(recording_of trigger)
expect "$(state "$file" 900 y) > -39" "a trigger that was pulled on a page didn't drive"
