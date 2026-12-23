# Shared helpers for the test scripts.  Source this file, don't run it.
#
# The scripts are normally run by ctest, which passes the paths below. To run
# one by hand, point SOULFU_BUILD_DIR at the build directory (default: build/release,
# the directory of the "release" CMake preset).

set -u

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TESTS_DIR="$REPO_ROOT/tests"

BUILD_DIR="${SOULFU_BUILD_DIR:-$REPO_ROOT/build/release}"
SSC="${SOULFU_SSC:-$BUILD_DIR/tools/ssc}"
SDP="${SOULFU_SDP:-$BUILD_DIR/tools/sdp}"
SLC="${SOULFU_SLC:-$BUILD_DIR/tools/slc}"
DATAFILE="${SOULFU_DATAFILE:-$BUILD_DIR/datafile.sdf}"
DATA_STAGE="${SOULFU_DATA_STAGE:-$BUILD_DIR/data}"
GAME="${SOULFU_BINARY:-$BUILD_DIR/soulfu}"
TEST_OUTPUT="${SOULFU_TEST_OUTPUT:-$BUILD_DIR/test-output}"
export SOULFU_DATAFILE="$DATAFILE" SOULFU_BINARY="$GAME"

FAILURES=0

pass() { printf '  ok    %s\n' "$*"; }
fail() { printf '  FAIL  %s\n' "$*"; FAILURES=$((FAILURES + 1)); }
note() { printf '        %s\n' "$*"; }

# Creates a temporary directory that is removed when the script exits,
# unless KEEP_TEST_OUTPUT is set.
make_temp_dir() {
    TEST_TMP="$(mktemp -d "${TMPDIR:-/tmp}/soulfu-test.XXXXXX")"
    if [ -z "${KEEP_TEST_OUTPUT:-}" ]; then
        trap 'rm -rf "$TEST_TMP"' EXIT
    else
        echo "Keeping test output in $TEST_TMP"
    fi
}

require_file() {
    if [ ! -e "$1" ]; then
        echo "Missing $1 - build first (cmake --build $BUILD_DIR)." >&2
        exit 2
    fi
}

# For the scripts that run two copies of the game (test_net_*.sh)
check_run() {
    local who="$1" status="$2" out="$3"
    if [ "$status" -eq 0 ]; then
        pass "$who exited normally"
    else
        fail "$who exited with status $status"
        tail -5 "$out/stderr.txt" 2> /dev/null | sed 's/^/        /'
    fi
    if [ ! -f "$out/LOGFILE.TXT" ]; then
        fail "$who wrote no LOGFILE.TXT"
        return
    fi
    if grep -q "ERROR" "$out/LOGFILE.TXT"; then
        fail "$who's log has errors:"
        grep "ERROR" "$out/LOGFILE.TXT" | head -10 | sed 's/^/        /'
    else
        pass "no errors in $who's log"
    fi
    if grep -q "runtime error\|AddressSanitizer\|LeakSanitizer" "$out/stderr.txt" 2> /dev/null; then
        fail "sanitizer reports in $who's stderr.txt:"
        grep -m5 "runtime error\|SUMMARY" "$out/stderr.txt" | sed 's/^/        /'
    fi
}

expect_log() {
    local who="$1" out="$2" text="$3"
    if grep -qF -- "$text" "$out/LOGFILE.TXT" 2> /dev/null; then
        pass "$who's log: \"$text\""
    else
        fail "$who's log lacks \"$text\""
    fi
}

# Late frames run commands a few ticks late, so these count commands, not ticks.
wait_await() {      # output dir, n: until the host has reached its nth "await"
    local _
    for _ in $(seq 240); do
        [ "$(grep -cs "tick [0-9]*: await" "$1/LOGFILE.TXT")" -ge "$2" ] 2> /dev/null && return
        kill -0 "$host_pid" 2> /dev/null || return
        sleep 0.5
    done
}
run_client() {      # script, output dir
    SOULFU_NET_JOIN=127.0.0.1:$port SOULFU_NET_NAME=Clienty "$TESTS_DIR/run_game.sh" "$TESTS_DIR/net/$1" "$2"
}
# Which players had a character at the nth "players" command: "1 2"
players() {         # output dir, n
    awk -v want="$2" '/tick [0-9]+: / { on = /: players/; n += on }
        on && n == want && /Player [0-9] at / { printf "%s%s", sep, $3; sep = " " }' "$1/LOGFILE.TXT" 2> /dev/null
}
expect_players() {  # who, output dir, n, wanted, what for
    local got
    got=$(players "$2" "$3")
    if [ "$got" = "$4" ]; then pass "$5 ($1 has players $got)"; else fail "$5 ($1 has players '$got', want '$4')"; fi
}

finish() {
    if [ "$FAILURES" -ne 0 ]; then
        echo "$FAILURES check(s) failed."
        exit 1
    fi
    echo "All checks passed."
}
