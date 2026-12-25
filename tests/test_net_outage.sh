#!/usr/bin/env bash
# A network game whose connection goes away (tests/net/outage_*.txt): for 2 seconds
# while the client walks, when its character must stop, and go on afterwards; then for so
# long that both sides give up on it. When the connection is back, the client joins again
# by itself and gets its character, in the room where the host is by then.
#
#     tests/test_net_outage.sh
#
# Logs and screenshots go to <build dir>/test-output/net-outage-*.

. "$(dirname "$0")/lib.sh"

require_game_pair
require_file "$BADLINK"

host_port=$((20000 + RANDOM % 20000))
port=$((host_port + 20000))         # The relay's, which run_client joins
out="$TEST_OUTPUT/net-outage"

echo "Network game on 127.0.0.1:$host_port, through $port"
start_link $port $host_port "30 5 0" "$out-link.txt"
rm -f "$out-host/LOGFILE.TXT" "$out-client/LOGFILE.TXT"
SOULFU_NET_HOST=$host_port SOULFU_NET_NAME=Hosty "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/outage_host.txt" "$out-host" &
host_pid=$!
wait_await "$out-host" 1
run_client outage_client.txt "$out-client" &
client_pid=$!
wait_command "$out-client" key $client_pid
sleep 1
touch "$out-link.txt.cut"
sleep 2
rm -f "$out-link.txt.cut"
wait_command "$out-client" move $client_pid
touch "$out-link.txt.cut"
wait_await "$out-host" 3             # The host has noticed...
wait_await "$out-client" 3           # ...and so has the client
rm -f "$out-link.txt.cut"
wait $client_pid
client_status=$?
wait $host_pid
host_status=$?

check_run host "$host_status" "$out-host"
check_run client "$client_status" "$out-client"

# How player 2 got on: walked, stood for so many looks (320 ms each), walked
walk=$(awk '/tick [0-9]+: await/ { n++ } n == 1 && /Player 2 at/ { sub(/.* at /, ""); print }' "$out-host/LOGFILE.TXT" | awk '
    NR > 1 {
        moved = sqrt(($1-x)^2 + ($2-y)^2) > 0.5
        if(moved && first && stood >= longest) { longest = stood; after = 0 }
        if(moved) { first = 1; stood = 0; after++ } else stood++
    }
    { x = $1; y = $2 }
    END { print longest+0, after+0 }')
read -r stood after <<< "$walk"
if [ "$stood" -ge 4 ] && [ "$stood" -le 8 ] && [ "$after" -ge 2 ]; then
    pass "player 2 stopped while the connection was gone ($stood looks), and walked on ($after looks)"
else
    fail "player 2 stood still for $stood looks (want 4 to 8), then walked for $after (want 2 or more)"
fi
expect_log host "$out-host" "Clienty (player 2) left: connection lost"
expect_log client "$out-client" "Disconnected from the network game: connection lost"
expect_log client "$out-client" "Trying to join again"
if grep -q "No longer showing the host's game" <(sed '/Test script asked to quit/,$d' "$out-client/LOGFILE.TXT"); then
    fail "the client went back to its menu"
else
    pass "the client went on showing the game"
fi
joins=$(grep -c "Joined the network game as player 2" "$out-client/LOGFILE.TXT")
if [ "$joins" -eq 2 ]; then pass "it joined again, as the same player"; else fail "it joined $joins times as player 2 (want 2)"; fi
nth=$(awk '/tick [0-9]+: players/ { n++ } /tick [0-9]+: await/ && ++waits == 2 { print n+1; exit }' "$out-host/LOGFILE.TXT")
expect_players host "$out-host" "${nth:-0}" "1" "the character was put away"
expect_players host "$out-host" $((${nth:-0} + 1)) "1 2" "and is back when the client is"
expect_players client "$out-client" 1 "1 2" "the client sees both"
expect_log client "$out-client" "In the host's room 2"
moved=$(awk '/tick [0-9]+: players/ { n++ } /Player 2 at/ { x[n] = $(NF-2); y[n] = $(NF-1) }
    END { printf "%d", sqrt((x[2]-x[1])^2 + (y[2]-y[1])^2) }' "$out-client/LOGFILE.TXT")
if [ "$moved" -ge 2 ]; then pass "and can walk again ($moved units)"; else fail "it only moved $moved units afterwards"; fi

finish
