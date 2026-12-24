#!/usr/bin/env bash
# The network menu (datadir/WNETGAME.SRC): one game hosts from the menu, another
# joins with the name and address in its menu and waits; the host starts a
# game, goes back to the menu, stops hosting and hosts again; the client joins
# that too, and leaves (tests/net/menu_*.txt).  The first time, the host also has
# a fake router (tests/test_portmap.c) open its port to the internet.
#
#     tests/test_net_menu.sh
#
# Logs and screenshots go to <build dir>/test-output/net-menu-*.

. "$(dirname "$0")/lib.sh"

require_file "$GAME"
require_file "$DATAFILE"
ROUTER="${SOULFU_FAKE_ROUTER:-$BUILD_DIR/tests/test_portmap}"
require_file "$ROUTER"
if [ "${SOULFU_TEST_DISPLAY:-}" != "host" ] && ! command -v xvfb-run > /dev/null; then
    echo "xvfb-run is needed (package xvfb), or set SOULFU_TEST_DISPLAY=host." >&2
    exit 2
fi

port=$((20000 + RANDOM % 20000))
out="$TEST_OUTPUT/net-menu"

echo "Network game on 127.0.0.1:$port"
rm -f "$out-host/LOGFILE.TXT"
router_port=$((port + 1))
${SOULFU_EMULATOR:-} "$ROUTER" serve $router_port 280 > "$out-router.txt" 2> /dev/null &
router_pid=$!
trap 'kill $router_pid 2> /dev/null' EXIT
SOULFU_NET_ROUTER=127.0.0.1:$router_port SOULFU_NET_PORT=$port SOULFU_NETWORK_TXT="name=Hosty" \
    "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/menu_host.txt" "$out-host" &
host_pid=$!
wait_await "$out-host" 1
SOULFU_NETWORK_TXT="name=Cliento
address=127.0.0.1:$port" \
    "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/menu_client.txt" "$out-client"
client_status=$?
wait $host_pid
host_status=$?

check_run host "$host_status" "$out-host"
check_run client "$client_status" "$out-client"
expect_log host "$out-host" "Hosting a network game on UDP port $port as Hosty"
expect_log host "$out-host" "Clientx joined as player 2"
expect_players host "$out-host" 1 "1 2" "both play"
expect_players client "$out-client" 1 "1 2" "the client sees both"
expect_log client "$out-client" "Opening the on-screen keyboard"
expect_log client "$out-client" "No longer showing the host's game"
expect_log client "$out-client" "Disconnected from the network game: the host closed the game"

joins=$(grep -c "Joined the network game as player 2" "$out-client/LOGFILE.TXT")
if [ "$joins" -eq 2 ]; then pass "the client joined twice"; else fail "the client joined $joins times (want 2)"; fi
expect_log host "$out-host" "Clientx (player 2) left: left"

# The router's port is open until the host stops hosting...
expect_log host "$out-host" "Internet play: the router (UPnP) opened UDP port $port"
router_did=$(tr -d '\r' < "$out-router.txt" | paste -sd' ')
if [ "$router_did" = "ready opened $port for 127.0.0.1:$port closed $port" ]; then
    pass "the router opened the port and closed it again"
else
    fail "the router did '$router_did'"
fi

settings=$(tr -d '\r' < "$out-client/home/.soulfu/NETWORK.TXT" | paste -sd' ')
if [ "$settings" = "name=Clientx address=127.0.0.1:$port" ]; then
    pass "the client remembers its name and the address"
else
    fail "the client's NETWORK.TXT has '$settings'"
fi

finish
