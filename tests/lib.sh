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

finish() {
    if [ "$FAILURES" -ne 0 ]; then
        echo "$FAILURES check(s) failed."
        exit 1
    fi
    echo "All checks passed."
}
