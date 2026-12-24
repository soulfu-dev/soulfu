#!/usr/bin/env bash
# A host and three clients, the last one with a terrible connection
# (tests/net/three_*.txt): the others mustn't notice.
#
#     tests/test_net_three.sh
#
# Logs and screenshots go to <build dir>/test-output/net-three-*.

. "$(dirname "$0")/lib.sh"

require_game_pair
require_file "$BADLINK"

port=$((20000 + RANDOM % 20000))
out="$TEST_OUTPUT/net-three"

echo "Network game on 127.0.0.1:$port"
start_link $((port + 20000)) $port "150 60 20" "$out-link.txt"
rm -f "$out-host/LOGFILE.TXT"
SOULFU_NET_HOST=$port SOULFU_NET_NAME=Hosty "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/three_host.txt" "$out-host" &
host_pid=$!
wait_await "$out-host" 1
pids=()
for name in Good1 Good2 Bad; do
    join=$port
    if [ $name = Bad ]; then join=$((port + 20000)); fi
    SOULFU_NET_JOIN=127.0.0.1:$join SOULFU_NET_NAME=$name \
        "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/three_client.txt" "$out-$name" &
    pids+=($!)
    # One after the other, so that the last one is player 4
    for _ in $(seq 240); do
        grep -qs "$name joined as player" "$out-host/LOGFILE.TXT" && break
        sleep 0.25
    done
done
statuses=()
for pid in "${pids[@]}" $host_pid; do
    wait $pid
    statuses+=($?)
done

check_run host "${statuses[3]}" "$out-host"
expect_players host "$out-host" 1 "1 2 3 4" "all four play"
i=0
for name in Good1 Good2 Bad; do
    check_run $name "${statuses[$i]}" "$out-$name"
    expect_players $name "$out-$name" 1 "1 2 3 4" "everyone sees everyone"
    i=$((i + 1))
done

# How the others' pictures did once everybody was there.  Before that, games that are
# still loading may keep the computer busy.
expect_still_between Good1 "$out-Good1" 15 1500
expect_still_between Good2 "$out-Good2" 15 1500

finish
