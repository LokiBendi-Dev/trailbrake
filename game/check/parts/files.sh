# Files with mistakes, before a window opens

refused() { # EXPECTED ARGS..
    local expected=$1 status=0
    shift
    timeout -k 5 30 $CHECK_GAME "$@" > "$out/refused" 2>&1 || status=$?
    sed 's/^/  /' "$out/refused"
    [ "$status" = 1 ] && grep -q "$expected" "$out/refused" || fail "$* ended with $status and not with $expected"
}
printf '[chassis]\nsprung_mass 900\n' > "$out/broken"
refused "broken: line 2: " --car "$out/broken"
refused "broken: " --track "$out/broken"
refused "can't read the track file $out/missing: " --track "$out/missing"
