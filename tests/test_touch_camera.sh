#!/usr/bin/env bash
# Turning and zooming the camera by touch, and touches that shouldn't do that: near
# misses of the buttons, sloppy taps and stray fingers (tests/touch/camera.txt).
#
#     tests/test_touch_camera.sh
#
# The log and screenshots go to <build dir>/test-output/touch-camera.

. "$(dirname "$0")/lib.sh"

require_game_pair

out="$TEST_OUTPUT/touch-camera"
echo "Touch camera"
SOULFU_FIXED_STEP=1 "$TESTS_DIR/run_game.sh" "$TESTS_DIR/touch/camera.txt" "$out"
check_run "the game" $? "$out"

# The nth "controls" line: turn, tilt, distance and buttons ("-" for none)
declare -A turn tilt distance buttons
n=0
while read -r t u d b; do
    n=$((n + 1))
    turn[$n]=$t; tilt[$n]=$u; distance[$n]=$d; buttons[$n]=$b
done < <(tr -d '\r' < "$out/LOGFILE.TXT" | sed -n 's/.*Camera turn \([0-9.]*\) tilt \([0-9.]*\) distance \([0-9.]*\), buttons *\(.*\)/\1 \2 \3 \4/p')

# How far it turned from one line to another, in degrees either way
turned() {
    awk -v a="${turn[$1]:-0}" -v b="${turn[$2]:-0}" 'BEGIN { d = a-b; if(d < 0) d = -d; if(d > 180) d = 360-d; print d }'
}
expect_between() {  # what, value, least, most
    if awk -v v="$2" -v a="$3" -v b="$4" 'BEGIN { exit !(v >= a && v <= b) }'; then
        pass "$1: $2"
    else
        fail "$1: $2 (want $3 to $4)"
    fi
}
expect_buttons() {  # what, line, wanted
    if [ "${buttons[$2]:-}" = "$3" ]; then pass "$1: button ${3:-none}"; else fail "$1: button '${buttons[$2]:-}', want '$3'"; fi
}

if [ $n -ne 17 ]; then fail "$n lines about the controls, want 17"; fi
expect_between "a drag over half the screen turns, at once" "$(turned 1 2)" 80 95
expect_between "...and no more once the finger holds still" "$(turned 2 3)" 0 0.5
expect_between "a slow drag counts in full" "$(turned 3 4)" 17 21
expect_between "a flick goes on a little" "$(turned 5 6)" 3 60
expect_between "a sloppy tap turns nothing" "$(turned 6 7)" 0 0
expect_between "a touch between the buttons presses one of them" "${buttons[8]:-0}" 1 4
expect_buttons "a near miss on the left" 9 3
expect_between "a touch in the corner presses button 1 or 2" "${buttons[10]:-0}" 1 2
expect_buttons "a near miss at the top" 11 4
expect_between "none of them turns the camera" "$(turned 7 12)" 0 0
expect_between "...or zooms" "${distance[12]:-0}" 34.9 35.1
expect_between "a drag goes on in spite of a stray tap" "$(turned 12 13)" 49 55
expect_between "...which doesn't zoom" "${distance[13]:-0}" 34.9 35.1
expect_buttons "a drag that ends on a button" 14 ""
expect_between "a pinch zooms in" "${distance[16]:-99}" 12 20
expect_between "...without turning" "$(turned 15 16)" 0 0.5
expect_between "...and the zoom stays" "$(awk -v a="${distance[16]:-0}" -v b="${distance[17]:-99}" 'BEGIN { print (a > b) ? a-b : b-a }')" 0 0.1

finish
