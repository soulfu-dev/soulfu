#!/usr/bin/env bash
# A client that sends nonsense to a real host (tests/test_badlink.c, "garbage"):
# random messages of every kind, random keys, clicks and settings, and packets that
# aren't even ENet's. The host starts a game with it as player 2 and walks; then a
# real client joins (tests/net/garbage_*.txt). The sanitizer build also checks that
# the host reads and writes nothing it shouldn't.
#
#     tests/test_net_garbage.sh
#
# Logs and screenshots go to <build dir>/test-output/net-garbage-*.

. "$(dirname "$0")/lib.sh"

require_game_pair
require_file "$BADLINK"

port=$((20000 + RANDOM % 20000))
out="$TEST_OUTPUT/net-garbage"

echo "Network game on 127.0.0.1:$port"
rm -f "$out-host/LOGFILE.TXT"
SOULFU_NET_HOST=$port SOULFU_NET_NAME=Hosty "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/garbage_host.txt" "$out-host" &
host_pid=$!
wait_await "$out-host" 1
hash=$(sed -n 's/.*Datafile hash is \([0-9a-f]*\).*/\1/p' "$out-host/LOGFILE.TXT")
$EMULATE "$BADLINK" garbage "$port" "$hash" 20 > "$out.txt" 2> /dev/null
wait_await "$out-host" 3
run_client garbage_client.txt "$out-client"
client_status=$?
wait $host_pid
host_status=$?

sent=$(tr -d '\r' < "$out.txt" | sed -n 's/^sent \([0-9]*\) .*/\1/p')
if [ "${sent:-0}" -ge 500 ] && grep -q "still there" "$out.txt"; then
    pass "$sent garbled messages were sent, and the host stayed connected"
else
    fail "the sender said: $(tr -d '\r' < "$out.txt" | paste -sd' ')"
fi
check_run host "$host_status" "$out-host"
check_run client "$client_status" "$out-client"
expect_log host "$out-host" "Garbo plays as player 2"
expect_log client "$out-client" "In the host's room"
if [[ "$(players "$out-host" 1)" == 1* ]]; then pass "the host plays"; else fail "the host has no character"; fi
if [[ "$(players "$out-client" 1)" == 1* ]]; then pass "the client sees it"; else fail "the client doesn't see it"; fi

finish
