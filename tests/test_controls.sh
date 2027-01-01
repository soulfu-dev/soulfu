#!/usr/bin/env bash
# Key bindings in the Controls window with two players on one keyboard
# (tests/controls/rebind.txt):  a slot listens for the next key, Escape cancels,
# clicking a listening slot empties it, and a key taken by another slot moves.
# Then a game pad's buttons, sticks and triggers (tests/controls/gamepad.txt), a
# joystick that SDL doesn't know (tests/controls/joystick.txt), and the same with
# a mapping for it in the player's GAMEPADS.TXT (tests/controls/mapped.txt).
# Checks the names the window shows and the CONFIG.DAT that's saved.
#
#     tests/test_controls.sh
#
# The logs and screenshots go to <build dir>/test-output/controls*.

. "$(dirname "$0")/lib.sh"

require_game_pair

out="$TEST_OUTPUT/controls"
echo "Controls"
"$TESTS_DIR/run_game.sh" "$TESTS_DIR/controls/rebind.txt" "$out"
check_run "the game" $? "$out"
expect_log "the game" "$out" "Text: Press key"
expect_log "the game" "$out" "Text: LShift"

# Byte n of CONFIG.DAT, and keyboard slot s of player p (2 bytes, high first)
config="$out/home/.soulfu/CONFIG.DAT"
byte() { od -An -tu1 -j "$1" -N1 "$config" 2> /dev/null | tr -d ' '; }
key() { echo $(( $(byte $((256 + $1 * 32 + $2 * 2))) * 256 + $(byte $((256 + $1 * 32 + $2 * 2 + 1))) )); }
expect_key() {  # what, player, slot, wanted scancode
    local got
    got="$(key "$2" "$3")"
    if [ "$got" = "$4" ]; then pass "$1"; else fail "$1: scancode $got, want $4"; fi
}

if [ "$(byte 311)" = "1" ]; then pass "player 2 is saved on the keyboard"; else fail "player 2's device is $(byte 311)"; fi
expect_key "Escape cancels, player 1 keeps Left" 0 0 24             # U
expect_key "player 1's Right got E" 0 1 8
expect_key "a listening slot empties when clicked again" 0 2 0
expect_key "player 1's ActionR got Y, after player 2's slot listened" 0 3 28
expect_key "player 1's Items got Left Shift" 0 4 225
expect_key "player 2 took W away from player 1" 0 5 0
expect_key "...and has it" 1 0 26
expect_key "player 2's Right, that stopped listening, is empty" 1 1 0
expect_key "T went nowhere" 1 2 0
expect_key "player 1's other keys stay" 0 8 7                           # D

out="$TEST_OUTPUT/controls-pad"
echo "Controls with a game pad"
"$TESTS_DIR/run_game.sh" "$TESTS_DIR/controls/gamepad.txt" "$out"
check_run "the game" $? "$out"
config="$out/home/.soulfu/CONFIG.DAT"
for name in A "RStick L" "RStick Up" LT "DPad Left"; do
    expect_log "the game" "$out" "Text: $name"
done
expect_button() {  # what, slot, wanted
    local got
    got="$(byte $((256 + 32 + 18 + $2)))"
    if [ "$got" = "$3" ]; then pass "$1"; else fail "$1: button $got, want $3"; fi
}
if [ "$(byte 311)" = "2" ]; then pass "player 2 is saved on joystick 1"; else fail "player 2's device is $(byte 311)"; fi
expect_button "A is button 1" 0 1
expect_button "the right stick pushed left is 24" 1 24
expect_button "...pushed up 25" 2 25
expect_button "the left trigger is 26" 3 26
expect_button "the pad's left is 22" 4 22

out="$TEST_OUTPUT/controls-joystick"
echo "Controls with a joystick that SDL doesn't know"
"$TESTS_DIR/run_game.sh" "$TESTS_DIR/controls/joystick.txt" "$out"
check_run "the game" $? "$out"
config="$out/home/.soulfu/CONFIG.DAT"
expect_log "the game" "$out" "Read "
for name in "Button 1" "Axis 3-" "Axis 4+" "Button 12"; do
    expect_log "the game" "$out" "Text: $name"
done
expect_button "its first button is 1" 0 1
expect_button "axis 3 pushed down is 36" 1 36
expect_button "axis 4 pushed up is 39" 2 39
expect_button "the first axis moves, and the last button is 12" 3 12
guid="$(sed -n 's/.*Virtual Flight Stick, GUID \([0-9a-f]*\).*/\1/p' "$out/LOGFILE.TXT" | head -1)"
if [ -n "$guid" ]; then pass "the log has the joystick's GUID"; else fail "the log has no GUID for the joystick"; fi

out="$TEST_OUTPUT/controls-mapped"
echo "Controls with a mapping in GAMEPADS.TXT"
SOULFU_GAMEPADS_TXT="$guid,Test Mapped Stick,a:b3,b:b2,x:b1,y:b0,leftx:a0,lefty:a1,rightx:a2,righty:a3,lefttrigger:a4,righttrigger:a5," \
    "$TESTS_DIR/run_game.sh" "$TESTS_DIR/controls/mapped.txt" "$out"
check_run "the game" $? "$out"
config="$out/home/.soulfu/CONFIG.DAT"
expect_log "the game" "$out" "game pad mappings from $out/home/.soulfu/GAMEPADS.TXT"
expect_log "the game" "$out" "(game pad), GUID $guid"
expect_log "the game" "$out" "Text: A"
expect_log "the game" "$out" "Text: RStick L"
expect_button "its fourth button is A, 1" 0 1
expect_button "its third axis is the right stick, 24 pushed left" 1 24

finish
