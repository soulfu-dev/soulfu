#!/usr/bin/env bash
# Headless smoke tests: runs the game under Xvfb with each script in
# tests/smoke/*.txt (see source/testhook.c for the script format).
#
#     tests/test_smoke.sh [script names...]
#
# A run passes when the game exits normally after the script's "quit", the log
# has no ERROR lines and contains every "#expect <text>" line of the script.
# Logs and screenshots go to tests/output/<script name>/.

. "$(dirname "$0")/lib.sh"

require_file "${SOULFU_BINARY:-$REPO_ROOT/soulfu}"
require_file "$REPO_ROOT/datafile.sdf"
if [ "${SOULFU_TEST_DISPLAY:-}" != "host" ] && ! command -v xvfb-run > /dev/null; then
    echo "xvfb-run is needed (package xvfb), or set SOULFU_TEST_DISPLAY=host." >&2
    exit 2
fi

if [ $# -gt 0 ]; then
    scripts=()
    for name in "$@"; do scripts+=("$TESTS_DIR/smoke/${name%.txt}.txt"); done
else
    scripts=("$TESTS_DIR"/smoke/*.txt)
fi

for script in "${scripts[@]}"; do
    name=$(basename "$script" .txt)
    out="$TESTS_DIR/output/$name"
    echo "Smoke test: $name"
    "$TESTS_DIR/run_game.sh" "$script" "$out"
    status=$?
    log="$out/LOGFILE.TXT"

    if [ $status -eq 0 ]; then
        pass "game exited normally"
    elif [ $status -eq 124 ]; then
        fail "game timed out"
    else
        fail "game exited with status $status"
        tail -5 "$out/stderr.txt" | sed 's/^/        /'
    fi

    if [ ! -f "$log" ]; then
        fail "no LOGFILE.TXT"
        continue
    fi
    if grep -q "Test script asked to quit" "$log"; then
        pass "script ran to the end"
    else
        fail "script did not reach its quit command"
        tail -5 "$log" | sed 's/^/        /'
    fi
    if grep -q "ERROR" "$log"; then
        fail "log has errors:"
        grep "ERROR" "$log" | head -10 | sed 's/^/        /'
    else
        pass "no errors in the log"
    fi
    while IFS= read -r expected; do
        if grep -qF -- "$expected" "$log"; then
            pass "log contains \"$expected\""
        else
            fail "log does not contain \"$expected\""
        fi
    done < <(sed -n 's/^#expect //p' "$script")
    if grep -q "runtime error\|AddressSanitizer\|LeakSanitizer" "$out/stderr.txt"; then
        fail "sanitizer reports in stderr.txt:"
        grep -m5 "runtime error\|SUMMARY" "$out/stderr.txt" | sed 's/^/        /'
    fi
done

finish
