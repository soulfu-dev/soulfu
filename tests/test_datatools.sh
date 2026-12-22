#!/usr/bin/env bash
# Data tool round-trip tests.
#
#   - Every datadir file name fits the 8.3 names the SDF archive stores.
#   - The build's staging directory holds every datadir file unchanged, and
#     unpacking datafile.sdf with sdp gives back exactly the staging directory
#     (datadir plus the compiled .RUN and converted .LAN files).
#   - Converting each language file to .LAN and back with slc gives the same text.

. "$(dirname "$0")/lib.sh"

require_file "$SDP"
require_file "$SLC"
require_file "$DATAFILE"
require_file "$DATA_STAGE"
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

# compare_dirs <expected> <actual> <description>
compare_dirs() {
    local missing=0 changed=0 name extra
    for f in "$1"/*; do
        name=$(basename "$f")
        case "$name" in *.RUN|*.LAN) [ "$1" = "$REPO_ROOT/datadir" ] && continue ;; esac
        if [ ! -f "$2/$name" ]; then
            [ $missing -lt 5 ] && note "missing: $name"
            missing=$((missing + 1))
        elif ! cmp -s "$f" "$2/$name"; then
            [ $changed -lt 5 ] && note "changed: $name"
            changed=$((changed + 1))
        fi
    done
    if [ $missing -eq 0 ] && [ $changed -eq 0 ]; then
        pass "$3"
    else
        fail "$3 ($missing missing, $changed changed)"
    fi
}

compare_dirs "$REPO_ROOT/datadir" "$DATA_STAGE" "staging directory holds every datadir file, unchanged"
compare_dirs "$DATA_STAGE" "$TEST_TMP/unpacked" "archive holds every staged file, unchanged"
extra=$(comm -13 <(cd "$DATA_STAGE" && ls | LC_ALL=C sort) <(cd "$TEST_TMP/unpacked" && ls | LC_ALL=C sort))
if [ -z "$extra" ]; then
    pass "archive holds nothing else"
else
    fail "archive has files that aren't staged: $(echo $extra | head -c 200)"
fi

"$SDP" -p -n -i "$DATA_STAGE" -o "$TEST_TMP/repacked.sdf" > /dev/null 2>&1
if cmp -s "$DATAFILE" "$TEST_TMP/repacked.sdf"; then
    pass "repacking the staged files gives an identical archive"
else
    fail "repacking the staged files gives a different archive (packing isn't reproducible)"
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
