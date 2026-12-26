# Told to quit by a signal

start signal 30 --script drive
sleep 2
kill -TERM "$(pgrep -P "$running")"
finish signal 1000

echo "== Closed, with the devices"
start closed 30
sleep 2
window kill
finish closed 0
grep -qx 'recording: none' "$out/closed" && [ ! -e "$XDG_DATA_HOME" ] || fail "a game without a drive left a recording"
