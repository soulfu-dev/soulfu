#!/usr/bin/env bash
# Data tool round-trip tests.
#
#   - Every datadir file name fits the 8.3 names the SDF archive stores.
#   - The build's staging directory holds every datadir file unchanged, and
#     unpacking datafile.sdf with sdp gives back exactly the staging directory
#     (datadir plus the compiled .RUN and converted .LAN files).
#     DEFINE.TXT is staged with the LANG_<KEY> phrase numbers added at the end.
#   - slc converts every language file, falls back to English for missing keys,
#     maps text onto the game font and rejects bad files.
#   - slc converts every book source as staged, translations keep the English
#     page count, and the book format checks its page sizes and letters.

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
        case "$name" in *.RUN|*.LAN|DEFINE.TXT) [ "$1" = "$REPO_ROOT/datadir" ] && continue ;; esac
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
define_size=$(wc -c < "$REPO_ROOT/datadir/DEFINE.TXT")
if cmp -s -n "$define_size" "$REPO_ROOT/datadir/DEFINE.TXT" "$DATA_STAGE/DEFINE.TXT" \
    && grep -q '^#define LANG_MAIN_MENU 1$' "$DATA_STAGE/DEFINE.TXT"; then
    pass "staged DEFINE.TXT is datadir's with the LANG_ phrase numbers added"
else
    fail "staged DEFINE.TXT should be datadir's with the LANG_ phrase numbers added"
fi
engine_phrases=$(grep -h '^#define LANG_' "$REPO_ROOT"/source/*.h)
if [ -z "$engine_phrases" ] || grep -qvxF -f "$DATA_STAGE/DEFINE.TXT" <<< "$engine_phrases"; then
    fail "the engine's LANG_ phrase numbers (source/*.h) don't match language/ENGLISH.txt"
else
    pass "the engine's LANG_ phrase numbers match language/ENGLISH.txt"
fi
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
ENGLISH="$REPO_ROOT/language/ENGLISH.txt"
for txt in "$REPO_ROOT"/language/*.txt; do
    name=$(basename "$txt" .txt)
    base=()
    [ "$name" = ENGLISH ] || base=(--base "$ENGLISH")
    if "$SLC" --to-lan "$txt" "${base[@]}" -o "$TEST_TMP/$name.LAN" > "$TEST_TMP/slc.log" 2>&1 \
        && cmp -s "$TEST_TMP/$name.LAN" "$DATA_STAGE/$name.LAN"; then
        pass "$name.txt converts, as staged ($(grep -o '[0-9]* untranslated' "$TEST_TMP/slc.log" || echo master))"
    else
        fail "$name.txt does not convert to the staged $name.LAN"
        grep ERROR "$TEST_TMP/slc.log" | head -5 | sed 's/^/        /'
    fi
done

# slc_case <description> <expected: ok|error> <master text> [<translation text>]
slc_case() {
    local description=$1 expected=$2
    printf '%s\n' "$3" > "$TEST_TMP/case-master.txt"
    if [ $# -ge 4 ]; then
        printf '%s\n' "$4" > "$TEST_TMP/case-tr.txt"
        "$SLC" --to-lan "$TEST_TMP/case-tr.txt" --base "$TEST_TMP/case-master.txt" -o "$TEST_TMP/case.LAN" > "$TEST_TMP/case.log" 2>&1
    else
        "$SLC" --to-lan "$TEST_TMP/case-master.txt" -o "$TEST_TMP/case.LAN" > "$TEST_TMP/case.log" 2>&1
    fi
    local status=$?
    if { [ "$expected" = ok ] && [ $status -eq 0 ]; } || { [ "$expected" = error ] && [ $status -ne 0 ]; }; then
        pass "$description"
    else
        fail "$description (exit code $status)"
        sed 's/^/        /' "$TEST_TMP/case.log" | head -5
    fi
}
# lan_phrases <file.LAN>: the phrases, one per line, as hex
lan_phrases() {
    "$SLC" --to-txt "$1" -o "$TEST_TMP/case-dump.txt" > /dev/null 2>&1
    od -An -tx1 -v "$TEST_TMP/case-dump.txt" | tr -d ' \n'
}

slc_case "a key missing from the master is an error" error $'A = a' $'B = b'
slc_case "a duplicate key is an error" error $'A = a\nA = b'
slc_case "a character the font doesn't have is an error" error $'A = \xe2\x86\x92'
slc_case "a phrase over its length limit is an error" error $'A[3] = abc' $'A = abcd'
slc_case "a phrase within its length limit converts" ok $'A[3] = abc' $'A = abd'
slc_case "a missing key falls back to the master" ok $'A = one\nB = two' $'B = deux'
if [ "$(lan_phrases "$TEST_TMP/case.LAN")" = "$(printf 'one\ndeux\n' | od -An -tx1 -v | tr -d ' \n')" ]; then
    pass "the fallback phrase is the master's"
else
    fail "the fallback phrase is not the master's"
fi
slc_case "accents and quotes map onto the font" ok $'A = "\xc3\x89t\xc3\xa9 \xc3\x84\xc3\x9f \xc2\xbf\xc5\xbc\xc5\x9a \xc3\x86 \\x07 "'
if [ "$(lan_phrases "$TEST_TMP/case.LAN")" = "$(printf '\xc9t\xe9 \xc4\xa4 \xbf\xd7\xa2 AE \x07 \n' | od -An -tx1 -v | tr -d ' \n')" ]; then
    pass "accented capitals, ß, Polish and Latin-1 letters keep their font codes, Æ becomes AE"
else
    fail "unexpected font codes: $(lan_phrases "$TEST_TMP/case.LAN")"
fi

echo "slc (books)"
FONTS="$REPO_ROOT/language/books/FONTS.txt"
for txt in "$REPO_ROOT"/language/books/*/*.txt; do
    language=$(basename "$(dirname "$txt")")
    name=$(basename "$txt" .txt)
    if [ "$language" = ENGLISH ]; then
        dat=BK$name.DAT
    else
        dat=B$(awk -v l="$language" '$1 == l { print $2 }' "$FONTS")$name.DAT
    fi
    if "$SLC" --book "$txt" --language "$language" --fonts "$FONTS" -o "$TEST_TMP/book.DAT" > "$TEST_TMP/slc.log" 2>&1 \
        && cmp -s "$TEST_TMP/book.DAT" "$DATA_STAGE/$dat"; then
        pass "$language/$name.txt converts, as staged ($dat)"
    else
        fail "$language/$name.txt does not convert to the staged $dat"
        grep ERROR "$TEST_TMP/slc.log" | head -5 | sed 's/^/        /'
    fi
    # The pages face each other in pairs, so a translation keeps the English page count...
    english="$DATA_STAGE/BK$name.DAT"
    if [ "$language" != ENGLISH ] && [ "$(wc -c < "$DATA_STAGE/$dat")" != "$(wc -c < "$english")" ]; then
        fail "$language/$name.txt has $(( $(wc -c < "$DATA_STAGE/$dat") / 375 )) pages, English has $(( $(wc -c < "$english") / 375 ))"
    fi
done

# book_case <description> <expected: ok|error> <language> <book text>
book_case() {
    printf '%s\n' "$4" > "$TEST_TMP/case-book.txt"
    "$SLC" --book "$TEST_TMP/case-book.txt" --language "$3" --fonts "$FONTS" -o "$TEST_TMP/case.DAT" > "$TEST_TMP/case.log" 2>&1
    local status=$?
    if { [ "$2" = ok ] && [ $status -eq 0 ]; } || { [ "$2" = error ] && [ $status -ne 0 ]; }; then
        pass "$1"
    else
        fail "$1 (exit code $status)"
        sed 's/^/        /' "$TEST_TMP/case.log" | head -5
    fi
}
book_case "a line over 25 cells is an error" error ENGLISH $'=== 1\n12345678901234567890123456'
book_case "a page over 15 lines is an error" error ENGLISH "=== 1$(printf '\nx%.0s' $(seq 16))"
book_case "a letter outside the language's book font is an error" error GERMAN $'=== 1\n\xc5\x82'
book_case "letters, box pieces and raw codes convert" ok POLISH $'comment\n=== 1\n\xc4\x85\xc5\xbb\xe2\x94\x8c\xe2\xa0\x83'
# Page 1 is "ąŻ┌" and code 03, padded with spaces to 375 bytes: ą is the first Polish
# letter (slot 10 in FONTS.txt order), Ż the eleventh (slot 1A), ┌ is code CD...
expected=$(printf '\x10\x1a\xcd\x03' | od -An -tx1 -v | tr -d ' \n')$(printf ' %.0s' $(seq 371) | od -An -tx1 -v | tr -d ' \n')
if [ "$(od -An -tx1 -v "$TEST_TMP/case.DAT" | tr -d ' \n')" = "$expected" ]; then
    pass "a page is 375 bytes with letters in the slots, box pieces and raw codes in place"
else
    fail "unexpected book bytes: $(od -An -tx1 -v "$TEST_TMP/case.DAT" | tr -d ' \n' | head -c 40)"
fi

finish
