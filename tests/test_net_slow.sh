#!/usr/bin/env bash
# A host whose computer is too slow for the game, which then runs slower than it
# should (tests/net/slow_*.txt): the client's picture must follow it smoothly.
#
#     tests/test_net_slow.sh
#
# Logs and screenshots go to <build dir>/test-output/net-slow-*.

. "$(dirname "$0")/lib.sh"

require_game_pair

port=$((20000 + RANDOM % 20000))
out="$TEST_OUTPUT/net-slow"

echo "Network game on 127.0.0.1:$port"
rm -f "$out-host/LOGFILE.TXT"
SOULFU_NET_HOST=$port SOULFU_NET_NAME=Hosty "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/slow_host.txt" "$out-host" &
host_pid=$!
wait_await "$out-host" 1
run_client slow_client.txt "$out-client"
client_status=$?
wait $host_pid
host_status=$?

check_run host "$host_status" "$out-host"
check_run client "$client_status" "$out-client"
expect_players client "$out-client" 2 "1 2" "both play"
expect_still_between client "$out-client" 60 1000

finish
