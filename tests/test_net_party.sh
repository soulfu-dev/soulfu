#!/usr/bin/env bash
# Everybody sees the hits of those on other computers (datadir/WPARTY.SRC): a host and
# two clients, one of which leaves (tests/net/party_*.txt).
#
#     tests/test_net_party.sh
#
# Logs and screenshots go to <build dir>/test-output/net-party-*.

. "$(dirname "$0")/lib.sh"

require_game_pair

port=$((20000 + RANDOM % 20000))
out="$TEST_OUTPUT/net-party"

echo "Network game on 127.0.0.1:$port"
rm -f "$out-host/LOGFILE.TXT" "$out-leaves/LOGFILE.TXT"
SOULFU_NET_HOST=$port SOULFU_NET_NAME=Hosty "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/party_host.txt" "$out-host" &
host_pid=$!
wait_await "$out-host" 1
pids=()
for name in leaves stays; do
    SOULFU_NET_JOIN=127.0.0.1:$port SOULFU_NET_NAME=$name \
        "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/party_$name.txt" "$out-$name" &
    pids+=($!)
    # One after the other, so that the first one is player 2
    for _ in $(seq 240); do
        grep -qs "$name joined as player" "$out-host/LOGFILE.TXT" && break
        sleep 0.25
    done
done
wait "${pids[0]}"; leaves_status=$?
wait "${pids[1]}"; stays_status=$?
wait $host_pid; host_status=$?

check_run host "$host_status" "$out-host"
check_run "first client" "$leaves_status" "$out-leaves"
check_run "second client" "$stays_status" "$out-stays"

# The hits on the screen at the nth "texts" command.  Player 1 has 101, 2 has 102...  Empty
# mana bars look like no hits, so several 0 are one.
hits() {            # name, n
    tr -d '\r' < "$out-$1/LOGFILE.TXT" | awk -v want="$2" '/tick [0-9]+: / { on = /: texts/; n += on }
        on && n == want && /Text: (0|10[123])\/[0-9]+$/ { sub(/.*Text: /, ""); sub(/\/.*/, ""); print }' | sort -n |
        awk '$1 > 0 || !zero++' | xargs
}
expect_hits() {     # name, n, wanted, what for
    local got
    got=$(hits "$1" "$2")
    if [ "$got" = "$3" ]; then pass "$4 ($1 shows $got)"; else fail "$4 ($1 shows '$got', want '$3')"; fi
}
expect_hits host 1 "101 102 103" "the host sees everybody's hits once"
expect_hits leaves 1 "101 102 103" "so does player 2"
expect_hits stays 1 "101 102 103" "and player 3"
expect_hits host 2 "101 103" "player 2 is gone"
expect_hits stays 2 "101 103" "for the other client too"
expect_hits host 3 "0" "who was defeated has no hits, and our own window doesn't show any"
expect_hits stays 3 "0" "the same for the client"

finish
