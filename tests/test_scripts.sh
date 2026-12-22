#!/usr/bin/env bash
# Script compiler golden test.
#
# Compiles every datadir/*.SRC with ssc and compares the SHA-256 of each .RUN
# file with tests/golden/scripts.sha256.  Also checks that two compilations give
# identical output.  ssc also links the scripts and fails on any missing function
# or file, so the scripts are compiled in a copy of datadir with the language
# files and books, as the build does (cmake/PackData.cmake).
#
# A difference means either the compiler changed (check that it was intended) or
# a script changed.  After an intended change, refresh the golden file with:
#
#     tests/test_scripts.sh --update

. "$(dirname "$0")/lib.sh"

GOLDEN="$TESTS_DIR/golden/scripts.sha256"
require_file "$SSC"
require_file "$SLC"
make_temp_dir

STAGE="$TEST_TMP/stage"
mkdir -p "$STAGE"
find "$REPO_ROOT/datadir" -maxdepth 1 -type f ! -name '*.RUN' ! -name '*.LAN' -exec cp {} "$STAGE" \;
ENGLISH="$REPO_ROOT/language/ENGLISH.txt"
for txt in "$REPO_ROOT"/language/*.txt; do
    name=$(basename "$txt" .txt)
    base=()
    [ "$name" = ENGLISH ] || base=(--base "$ENGLISH")
    if ! "$SLC" --to-lan "$txt" "${base[@]}" -o "$STAGE/$name.LAN" > "$TEST_TMP/slc.log" 2>&1; then
        fail "slc could not convert $name.txt"
        cat "$TEST_TMP/slc.log"
        finish
    fi
done
if ! "$SLC" --defines "$ENGLISH" -o "$TEST_TMP/langdefs.txt" > "$TEST_TMP/slc.log" 2>&1; then
    fail "slc could not write the phrase numbers"
    cat "$TEST_TMP/slc.log"
    finish
fi
cat "$TEST_TMP/langdefs.txt" >> "$STAGE/DEFINE.TXT"
# The books (B*.DAT), as the build converted them from language/books
require_file "$DATA_STAGE"
cp "$DATA_STAGE"/B*.DAT "$STAGE"/

compile() {
    mkdir -p "$1"
    if ! "$SSC" -c -i "$STAGE" -o "$1" > "$1.log" 2>&1; then
        fail "ssc exited with an error (log: $1.log)"
        tail -20 "$1.log"
        finish
    fi
}

echo "Script compiler"
compile "$TEST_TMP/first"
compile "$TEST_TMP/second"

if diff -rq "$TEST_TMP/first" "$TEST_TMP/second" > /dev/null; then
    pass "two compilations give identical output"
else
    fail "compiler output differs between runs:"
    diff -rq "$TEST_TMP/first" "$TEST_TMP/second" | head -10
fi

src_count=$(find "$REPO_ROOT/datadir" -maxdepth 1 -name '*.SRC' | wc -l)
run_count=$(find "$TEST_TMP/first" -maxdepth 1 -name '*.RUN' | wc -l)
if [ "$src_count" -eq "$run_count" ]; then
    pass "every script compiled ($run_count files)"
else
    fail "$src_count scripts but $run_count compiled files"
fi

(cd "$TEST_TMP/first" && LC_ALL=C sha256sum -- *.RUN | LC_ALL=C sort -k2) > "$TEST_TMP/actual.sha256"

if [ "${1:-}" = "--update" ]; then
    mkdir -p "$(dirname "$GOLDEN")"
    cp "$TEST_TMP/actual.sha256" "$GOLDEN"
    echo "Updated $GOLDEN"
    exit 0
fi

if [ ! -f "$GOLDEN" ]; then
    fail "no golden file; create it with: tests/test_scripts.sh --update"
elif diff -u "$GOLDEN" "$TEST_TMP/actual.sha256" > "$TEST_TMP/golden.diff"; then
    pass "compiled scripts match the golden checksums"
else
    fail "compiled scripts differ from the golden checksums:"
    grep '^[-+][0-9a-f]' "$TEST_TMP/golden.diff" | awk '{print "        " $1 " " $2}' | sort -k2 | head -20
    note "If this change is intended, run: tests/test_scripts.sh --update"
fi

finish
