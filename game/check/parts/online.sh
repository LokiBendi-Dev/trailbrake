# On a server: the pages, a race, and who can't play
# Alone: it has five games and three servers at once.

game/online.py "$CHECK_GAME" bazel-bin/backend/shaders "$CHECK_HANDS" "$PWD/bazel-bin/server/server" \
    "$PWD/bazel-bin/server/crowd/crowd" "$out/online" > "$out/online.txt" 2>&1 ||
    { cat "$out/online.txt"; late "playing on a server"; }
