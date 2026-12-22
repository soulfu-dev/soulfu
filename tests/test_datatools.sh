#!/usr/bin/env bash
# Data tool round-trip tests.
#
#   - Every datadir file name fits the 8.3 names the SDF archive stores.
#   - Unpacking datafile.sdf with sdp gives back every file in datadir unchanged
#     (compiled .RUN and converted .LAN files are compared against their builds).
#   - Converting each language file to .LAN and back with slc gives the same text.

. "$(dirname "$0")/lib.sh"

SDP="$REPO_ROOT/sdp/sdp"
SLC="$REPO_ROOT/slc/slc"
DATAFILE="$REPO_ROOT/datafile.sdf"
require_file "$SDP"
require_file "$SLC"
require_file "$DATAFILE"
make_temp_dir

echo "Data file names"
long_names=$(cd "$REPO_ROOT/datadir" && ls | LC_ALL=C grep -Ev '^[^.]{1,8}\.[^.]{3}$' || true)
if [ -z "$long_names" ]; then
    pass "all names fit 8.3"
else
    fail "these names do not fit 8.3 and would be truncated in the archive:"
    echo "$long_names" | sed 's/^/        /'
fi

echo "sdp (data packer)"
if "$SDP" -u -n -i "$DATAFILE" -o "$TEST_TMP/unpacked" > "$TEST_TMP/sdp.log" 2>&1; then
    pass "unpacked datafile.sdf"
else
    fail "sdp could not unpack datafile.sdf"
    tail -5 "$TEST_TMP/sdp.log"
fi

missing=0
changed=0
for f in "$REPO_ROOT"/datadir/*; do
    name=$(basename "$f")
    if [ ! -f "$TEST_TMP/unpacked/$name" ]; then
        [ $missing -lt 5 ] && note "missing from archive: $name"
        missing=$((missing + 1))
    elif ! cmp -s "$f" "$TEST_TMP/unpacked/$name"; then
        [ $changed -lt 5 ] && note "changed in archive: $name"
        changed=$((changed + 1))
    fi
done
extra=$(comm -13 <(cd "$REPO_ROOT/datadir" && ls | LC_ALL=C sort) <(cd "$TEST_TMP/unpacked" && ls | LC_ALL=C sort))
if [ $missing -eq 0 ] && [ $changed -eq 0 ] && [ -z "$extra" ]; then
    pass "archive holds exactly the files in datadir, unchanged"
else
    fail "archive does not match datadir ($missing missing, $changed changed)"
    [ -n "$extra" ] && note "only in archive: $(echo $extra | head -c 200)"
    note "datafile.sdf may be stale: run 'make'."
fi

echo "slc (language converter)"
for txt in "$REPO_ROOT"/language/*.txt; do
    name=$(basename "$txt" .txt)
    if "$SLC" --to-lan "$txt" -o "$TEST_TMP/$name.LAN" > /dev/null 2>&1 \
        && "$SLC" --to-txt "$TEST_TMP/$name.LAN" -o "$TEST_TMP/$name.txt" > /dev/null 2>&1 \
        && cmp -s "$txt" "$TEST_TMP/$name.txt"; then
        pass "$name round-trips"
    else
        fail "$name does not round-trip through .LAN"
    fi
done

echo "Language files"
english_lines=$(wc -l < "$REPO_ROOT/language/ENGLISH.txt")
for txt in "$REPO_ROOT"/language/*.txt; do
    lines=$(wc -l < "$txt")
    if [ "$lines" -eq "$english_lines" ]; then
        pass "$(basename "$txt") has $lines lines, like ENGLISH.txt"
    else
        fail "$(basename "$txt") has $lines lines but ENGLISH.txt has $english_lines (lines are matched by number)"
    fi
done

finish
