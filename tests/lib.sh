# Shared helpers for the test scripts.  Source this file, don't run it.

set -u

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TESTS_DIR="$REPO_ROOT/tests"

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
        echo "Missing $1 - run 'make' first." >&2
        exit 2
    fi
}

finish() {
    if [ "$FAILURES" -ne 0 ]; then
        echo "$FAILURES check(s) failed."
        exit 1
    fi
    echo "All checks passed."
}
