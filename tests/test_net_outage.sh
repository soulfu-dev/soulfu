#!/usr/bin/env bash
# A network game whose connection goes away (tests/net/outage_*.txt): for 2 seconds
# while the client walks, when its character must stop, and go on afterwards; then for
# good, when both sides must notice. The client comes back and gets its character.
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

wait_command() {    # until the client has run a command
    local _
    for _ in $(seq 1200); do
        grep -qs "tick [0-9]*: $1" "$out-client/LOGFILE.TXT" && return
        kill -0 "$client_pid" 2> /dev/null || return
        sleep 0.1
    done
}

echo "Network game on 127.0.0.1:$host_port, through $port"
start_link $port $host_port "30 5 0" "$out-link.txt"
rm -f "$out-host/LOGFILE.TXT" "$out-client/LOGFILE.TXT"
SOULFU_NET_HOST=$host_port SOULFU_NET_NAME=Hosty "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/outage_host.txt" "$out-host" &
host_pid=$!
wait_await "$out-host" 1
run_client outage_client.txt "$out-client" &
client_pid=$!
wait_command key
sleep 1
touch "$out-link.txt.cut"
sleep 2
rm -f "$out-link.txt.cut"
wait_command move
touch "$out-link.txt.cut"
wait $client_pid
client_status=$?
wait_await "$out-host" 3
rm -f "$out-link.txt.cut"
run_client join_again.txt "$out-again"
again_status=$?
wait $host_pid
host_status=$?

check_run host "$host_status" "$out-host"
check_run client "$client_status" "$out-client"
check_run "returning client" "$again_status" "$out-again"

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
expect_log client "$out-client" "No longer showing the host's game"
nth=$(awk '/tick [0-9]+: players/ { n++ } /tick [0-9]+: await/ && ++waits == 2 { print n+1; exit }' "$out-host/LOGFILE.TXT")
expect_players host "$out-host" "${nth:-0}" "1" "the character was put away"
expect_players host "$out-host" $((${nth:-0} + 1)) "1 2" "and is back when the client is"
expect_players "returning client" "$out-again" 1 "1 2" "the client sees both"

finish
