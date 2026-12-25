#!/usr/bin/env bash
# Joining and leaving in the middle of a network game (source/network.c and
# datadir/NETSLOT.SRC). The host starts a game alone, a client joins it, makes
# a character and leaves; comes back and gets the character back; the host saves.
# Then a second host loads that save, and the client gets its character again.
#
#     tests/test_net_join.sh
#
# Logs and screenshots go to <build dir>/test-output/net-join-*.

. "$(dirname "$0")/lib.sh"

require_file "$GAME"
require_file "$DATAFILE"
if [ "${SOULFU_TEST_DISPLAY:-}" != "host" ] && ! command -v xvfb-run > /dev/null; then
    echo "xvfb-run is needed (package xvfb), or set SOULFU_TEST_DISPLAY=host." >&2
    exit 2
fi

port=$((20000 + RANDOM % 20000))
out="$TEST_OUTPUT/net-join"

start_host() {      # script, output dir
    rm -f "$2/LOGFILE.TXT"
    SOULFU_NET_HOST=$port SOULFU_NET_NAME=Hosty "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/$1" "$2" &
    host_pid=$!
}
echo "Network game on 127.0.0.1:$port"
start_host join_host.txt "$out-host"
wait_await "$out-host" 1
run_client join_first.txt "$out-first"
first_status=$?
wait_await "$out-host" 3
run_client join_again.txt "$out-again"
again_status=$?
wait $host_pid
host_status=$?

check_run host "$host_status" "$out-host"
check_run "first client" "$first_status" "$out-first"
check_run "returning client" "$again_status" "$out-again"
expect_players host "$out-host" 1 "1 2" "a client joined a running game and made a character"
expect_players host "$out-host" 2 "1" "the character was put away when it left"
expect_players host "$out-host" 3 "1 2" "and is back when the client is"
expect_players "returning client" "$out-again" 1 "1 2" "the client sees both"
expect_log host "$out-host" "Clienty (player 2) left: left"
expect_log "returning client" "$out-again" "Joined the network game as player 2"
expect_log "returning client" "$out-again" "Disconnected from the network game: the host closed the game"

save="$out-host/home/.soulfu/SAVE1.DAT"
if [ ! -s "$save" ]; then
    fail "the host saved no game"
    finish
fi
pass "the host saved the game"

port=$((port + 1))
SOULFU_SAVE="$save" start_host join_load.txt "$out-load"
wait_await "$out-load" 1
run_client join_again.txt "$out-saved"
saved_status=$?
wait $host_pid
load_status=$?

check_run "loading host" "$load_status" "$out-load"
check_run "its client" "$saved_status" "$out-saved"
expect_players "loading host" "$out-load" 1 "1" "player 2 is away when a save is loaded"
expect_players "loading host" "$out-load" 2 "1 2" "and is back when a client joins"
expect_players "its client" "$out-saved" 1 "1 2" "the client sees both"

finish
