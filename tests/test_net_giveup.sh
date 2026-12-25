#!/usr/bin/env bash
# Clients that lose the connection to a network game for good (tests/net/giveup_*.txt and
# cancel_client.txt): the first one tries to join again for a while and goes back to its
# menu; the second one's player presses Escape and quits meanwhile.
#
#     tests/test_net_giveup.sh
#
# Logs and screenshots go to <build dir>/test-output/net-giveup-*.

. "$(dirname "$0")/lib.sh"

require_game_pair
require_file "$BADLINK"

host_port=$((20000 + RANDOM % 20000))
port=$((host_port + 20000))         # The relay's, which run_client joins
out="$TEST_OUTPUT/net-giveup"

echo "Network game on 127.0.0.1:$host_port, through $port"
start_link $port $host_port "30 5 0" "$out-link.txt"
rm -f "$out-host/LOGFILE.TXT"
SOULFU_NET_HOST=$host_port SOULFU_NET_NAME=Hosty "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/giveup_host.txt" "$out-host" &
host_pid=$!
wait_await "$out-host" 1

client() {          # script, output dir: runs it, and cuts the connection when it says so
    local pid
    rm -f "$2/LOGFILE.TXT"
    run_client "$1" "$2" &
    pid=$!
    wait_command "$2" move $pid
    touch "$out-link.txt.cut"
    wait $pid
    client_status=$?
    rm -f "$out-link.txt.cut"
}
client giveup_client.txt "$out-client"
giveup_status=$client_status
wait_await "$out-host" 3
client cancel_client.txt "$out-cancel"
cancel_status=$client_status
wait $host_pid
host_status=$?

check_run host "$host_status" "$out-host"
check_run "first client" "$giveup_status" "$out-client"
check_run "second client" "$cancel_status" "$out-cancel"
for who in client cancel; do
    expect_log $who "$out-$who" "Trying to join again"
    expect_log $who "$out-$who" "No longer showing the host's game"
done
expect_log client "$out-client" "The host didn't answer in 8 seconds"
expect_log client "$out-client" "Gave up joining again"
expect_log cancel "$out-cancel" "Leaving the host's game"
if grep -q "Gave up joining again" "$out-cancel/LOGFILE.TXT"; then fail "cancel gave up by itself"; else pass "cancel left at once"; fi
expect_players host "$out-host" 1 "1" "the host plays on"

finish
