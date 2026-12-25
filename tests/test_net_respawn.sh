#!/usr/bin/env bash
# A client's action buttons in its windows (tests/net/respawn_*.txt): it changes what it
# holds in the inventory, and comes back in town after everybody was defeated.
#
#     tests/test_net_respawn.sh
#
# Logs and screenshots go to <build dir>/test-output/net-respawn-*.

. "$(dirname "$0")/lib.sh"

require_game_pair

port=$((20000 + RANDOM % 20000))
out="$TEST_OUTPUT/net-respawn"

echo "Network game on 127.0.0.1:$port"
rm -f "$out-host/LOGFILE.TXT"
SOULFU_NET_HOST=$port SOULFU_NET_NAME=Hosty "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/respawn_host.txt" "$out-host" &
host_pid=$!
wait_await "$out-host" 1
run_client respawn_client.txt "$out-client"
client_status=$?
wait $host_pid
host_status=$?

check_run host "$host_status" "$out-host"
check_run client "$client_status" "$out-client"
items() { awk -v want="$1" '/tick [0-9]+: items/ { n++ } n == want && /Player 2 has/' "$out-host/LOGFILE.TXT" | tr -d '\r' | head -1; }
before=$(items 1); after=$(items 2)
if [ -n "$before" ] && [ -n "$after" ] && [ "$before" != "$after" ]; then
    pass "the client changed its items with a button"
else
    fail "the client's items are still '$before' (now '$after')"
fi
expect_players host "$out-host" 1 "1 2" "both play"
expect_players host "$out-host" 2 "" "everybody is defeated"
expect_players host "$out-host" 3 "" "nobody comes back without a button"
expect_players host "$out-host" 4 "1 2" "everybody comes back"

finish
