#!/usr/bin/env bash
# Two copies of the game on one machine, one hosting a network game on a
# loopback port and one joining it (source/network.c). Each says something in
# chat; the host starts a game with the client as player 2, which names its
# character and uses its inventory in windows of its own; the client's
# keyboard walks that player, then takes the party through the town's gate;
# the client shows all of it; then the client quits, then the host
# (tests/net/host.txt and client.txt).
#
#     tests/test_net_game.sh [<name> "<delay> <jitter> <loss>" <times> <ms>]
#
# With arguments, the connection is bad (see lib.sh, start_link), and the client's
# picture may stand still at most that many times and that many ms in all.
#
# Passes when both exit normally without ERROR lines in their logs, the client
# joined as player 2, each one got the other's chat message, player 2 walked
# in the host's game while player 1 stood still, the client showed everyone
# where the host had them and went along to the next room, and the host saw the
# client leave. Logs and screenshots go to <build dir>/test-output/net-host and
# net-client (net-<name>-host... with arguments).

. "$(dirname "$0")/lib.sh"

require_game_pair

# A port that's unlikely to be in use; both copies use the loopback address.
port=$((20000 + RANDOM % 20000))
name="${1:-}"
host_out="$TEST_OUTPUT/net${name:+-$name}-host"
client_out="$TEST_OUTPUT/net${name:+-$name}-client"
join_port=$port
if [ -n "$name" ]; then
    require_file "$BADLINK"
    join_port=$((port + 20000))
    start_link $join_port $port "$2" "$TEST_OUTPUT/net-$name-link.txt"
    echo "Delay, jitter (ms) and loss (%) each way: $2"
fi

echo "Network game on 127.0.0.1:$port"
rm -f "$host_out/LOGFILE.TXT"
SOULFU_NET_HOST=$port SOULFU_NET_NAME=Hosty \
    "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/host.txt" "$host_out" &
host_pid=$!
# Let the host get to its main loop first; the client only keeps trying for 8 s.
# From when it has joined, both scripts count ticks together (await).
for _ in $(seq 60); do
    grep -qs "Starting main loop" "$host_out/LOGFILE.TXT" && break
    sleep 1
done
SOULFU_NET_JOIN=127.0.0.1:$join_port SOULFU_NET_NAME=Clienty \
    "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/client.txt" "$client_out"
client_status=$?
wait $host_pid
host_status=$?

check_run host "$host_status" "$host_out"
check_run client "$client_status" "$client_out"
expect_log host "$host_out" "Hosting a network game on UDP port $port as Hosty"
expect_log client "$client_out" "Joined the network game as player 2"
expect_log host "$host_out" "Clienty joined as player 2"
expect_log host "$host_out" "Chat from Clienty: Hello from the client"
expect_log client "$client_out" "Chat from Hosty: Hello from the host"
expect_log host "$host_out" "Clienty plays as player 2"
expect_log client "$client_out" "Showing the host's windows"
expect_log client "$client_out" "In the host's room 1 (The Town)"
expect_log client "$client_out" "In the host's room 2"
expect_log client "$client_out" "snapshots, "
expect_log host "$host_out" "Clienty (player 2) left: left"

# The client typed the end of its character's name into a window that runs on
# the host. Its own CONFIG.DAT remembers the name (player 1's), the host's
# keeps what it had for player 2.
saved_name() {
    dd if="$1/home/.soulfu/CONFIG.DAT" bs=1 skip="$2" count=16 2> /dev/null | tr '\0' '\n' | head -1
}
character=$(saved_name "$client_out" 112)
if [[ "$character" == *zap ]]; then
    pass "the client named its character $character"
else
    fail "the client's CONFIG.DAT has the name '$character' (want one ending with zap)"
fi
character=$(saved_name "$host_out" 144)
if [[ "$character" == *zap ]]; then
    fail "the client's character name is in the host's CONFIG.DAT"
else
    pass "the host's CONFIG.DAT was left alone"
fi

# "Player N at x y z" lines from the two "players" commands
position() {
    grep "Player $2 at" "${3:-$host_out}/LOGFILE.TXT" 2> /dev/null | sed -n "$1p" | sed 's/.* at //'
}
moved() {
    # Distance on the ground between the first and second position of player $1
    local a b
    a=$(position 1 "$1"); b=$(position 2 "$1")
    [ -n "$a" ] && [ -n "$b" ] || { echo -1; return; }
    echo "$a $b" | awk '{ dx = $4 - $1; dy = $5 - $2; printf "%d\n", sqrt(dx*dx + dy*dy) }'
}
p1=$(moved 1)
p2=$(moved 2)
if [ "$p2" -ge 20 ]; then
    pass "player 2 walked $p2 units on the host, by the client's keyboard"
else
    fail "player 2 moved $p2 units on the host (want 20 or more; -1: no character)"
fi
if [ "$p1" -ge 0 ] && [ "$p1" -lt 2 ]; then
    pass "player 1 (the host's) stood still"
else
    fail "player 1 moved $p1 units (-1: no character)"
fi

# The client's first "players" is from when everyone stands where the host's
# second one has them.
for player in 1 2; do
    there=$(position 2 $player)
    here=$(position 1 $player "$client_out")
    if [ -n "$there" ] && [ -n "$here" ] && echo "$there $here" |
            awk '{ exit !(($4-$1)^2 + ($5-$2)^2 + ($6-$3)^2 < 4) }'; then
        pass "the client shows player $player where the host has it ($here)"
    else
        fail "the client shows player $player at '$here', the host has it at '$there'"
    fi
done

if [ -n "$name" ]; then expect_still client "$client_out" "$3" "$4"; fi

finish
