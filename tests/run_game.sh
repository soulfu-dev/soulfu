#!/usr/bin/env bash
# Runs the game once with a test script, in a scratch directory with its own HOME.
#
#     tests/run_game.sh <script.txt> <output dir>
#
# The output directory receives LOGFILE.TXT, any screenshots (converted to PNG
# when ImageMagick or Python PIL is available) and the game's stderr.
#
# Environment:
#   SOULFU_BINARY        game binary to run (default: build/release/soulfu)
#   SOULFU_DATAFILE      data file to use (default: build/release/datafile.sdf)
#   SOULFU_EMULATOR      command that runs the binary, such as "wine" for a
#                        Windows build (split on spaces)
#   SOULFU_TEST_DISPLAY  "host" to use the current display instead of Xvfb
#   SOULFU_SAVE          saved game to put in slot 1 (the game writes
#                        its own to <output dir>/home/.soulfu/SAVE1.DAT)
#   SOULFU_NETWORK_TXT   text of the NETWORK.TXT to start with (name=, address=)
#   SOULFU_GAMEPADS_TXT  text of the player's GAMEPADS.TXT (game pad mappings)
#   SOULFU_TIMEOUT       seconds before the run is killed (default: 300)
#   SOULFU_HIDE_JOYSTICKS  0 to let the game see the joysticks plugged into the
#                        computer (default: 1, only the virtual ones of the tests)
#
# The game gets joystick events without the focus (SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS):
# the window of a game under Xvfb may not have it.
#
# The script may also set up the run with header lines:
#   #env NAME=VALUE      environment variable for the game
#   #config OFFSET HEX   patch a byte of the test CONFIG.DAT (after the defaults below)
#
# Exit code is the game's exit code (124 on timeout).

set -u

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
script="$(realpath "$1")"
out="$2"
binary="$(realpath "${SOULFU_BINARY:-$REPO_ROOT/build/release/soulfu}")"
datafile="$(realpath "${SOULFU_DATAFILE:-$REPO_ROOT/build/release/datafile.sdf}")"

rm -rf "$out"
mkdir -p "$out/home/.soulfu"
# Absolute, because the game runs from inside it and gets SOULFU_HOME below it.
out="$(cd "$out" && pwd)"
ln -s "$datafile" "$out/datafile.sdf"

# Test configuration: the default CONFIG.DAT with a fixed 1280x720 window
# (screen size 6, not fullscreen) and player 1 on the keyboard, because there
# is no joystick in CI.
config="$out/home/.soulfu/CONFIG.DAT"
cp "$REPO_ROOT/datadir/CONFIG.DAT" "$config"
if [ -n "${SOULFU_SAVE:-}" ]; then
    cp "$SOULFU_SAVE" "$out/home/.soulfu/SAVE1.DAT"
fi
if [ -n "${SOULFU_NETWORK_TXT:-}" ]; then
    printf '%s\n' "$SOULFU_NETWORK_TXT" > "$out/home/.soulfu/NETWORK.TXT"
fi
if [ -n "${SOULFU_GAMEPADS_TXT:-}" ]; then
    printf '%s\n' "$SOULFU_GAMEPADS_TXT" > "$out/home/.soulfu/GAMEPADS.TXT"
fi
patch_byte() { printf "\\x$2" | dd of="$config" bs=1 seek="$1" conv=notrunc status=none; }
patch_byte 68 06    # screen size
patch_byte 72 00    # fullscreen off
patch_byte 279 01   # player 1 device: keyboard
while read -r offset value; do
    patch_byte "$offset" "$value"
done < <(sed -n 's/^#config  *\([0-9][0-9]*\)  *\([0-9a-fA-F][0-9a-fA-F]\).*/\1 \2/p' "$script")
script_env=()
while IFS= read -r assignment; do
    script_env+=("$assignment")
done < <(sed -n 's/^#env  *\([A-Za-z_][A-Za-z0-9_]*=.*\)/\1/p' "$script")

# Under Wine each game gets a copy of the prefix: games on different displays that share
# one crash each other (X errors: BadWindow).
if [[ "${SOULFU_EMULATOR:-}" == *wine* ]] && [ -n "${WINEPREFIX:-}" ]; then
    (
        flock 9
        if [ ! -e "$WINEPREFIX/system.reg" ]; then
            WINEDLLOVERRIDES="mscoree,mshtml=" $SOULFU_EMULATOR wineboot -i > /dev/null 2>&1
            # It's written when Wine's server ends, a few seconds later
            for _ in $(seq 60); do [ -e "$WINEPREFIX/system.reg" ] && break; sleep 1; done
        fi
    ) 9> "$WINEPREFIX.lock"
    own_prefix="$(mktemp -d "$WINEPREFIX.XXXXXX")"
    cp -a --reflink=auto "$WINEPREFIX/." "$own_prefix/"
    export WINEPREFIX="$own_prefix"
    drop_prefix() {
        if command -v wineserver > /dev/null; then wineserver -k; wineserver -w; else sleep 5; fi
        rm -rf "$own_prefix"
    } 2> /dev/null
    trap drop_prefix EXIT
fi

run() {
    (
        cd "$out" || exit 1
        HOME="$out/home" XDG_CONFIG_HOME="" SOULFU_HOME="$out/home" \
        SOULFU_INPUT="$script" SOULFU_SEED="${SOULFU_SEED:-1}" SOULFU_QUIT_AFTER="${SOULFU_QUIT_AFTER:-20000}" \
        SDL_AUDIODRIVER="${SDL_AUDIODRIVER:-dummy}" SOULFU_HIDE_JOYSTICKS="${SOULFU_HIDE_JOYSTICKS:-1}" \
        SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS=1 \
        env ${script_env[@]+"${script_env[@]}"} timeout "${SOULFU_TIMEOUT:-300}" "$@" \
            bash -c '"$@"; status=$?; echo $status > exit-status; exit $status' game ${SOULFU_EMULATOR:-} "$binary" > stderr.txt 2>&1
    )
}

if [ "${SOULFU_TEST_DISPLAY:-}" = "host" ]; then
    run
else
    # -a alone lets two runs that start together pick the same display.
    run xvfb-run -a -n $((100 + RANDOM % 20000)) -s "-screen 0 1280x720x24"
fi
status=$?
# xvfb-run also fails if its X server is gone before it can stop it, so go by the game itself.
# (There's no such file if the game didn't start or was stopped.)
if [ -s "$out/exit-status" ]; then status=$(cat "$out/exit-status"); fi
rm -f "$out/exit-status"

# Convert screenshots so they can be viewed in a browser or CI artifacts.
for ppm in "$out"/*.ppm; do
    [ -e "$ppm" ] || break
    png="${ppm%.ppm}.png"
    if command -v magick > /dev/null; then
        magick "$ppm" "$png" && rm "$ppm"
    elif command -v convert > /dev/null; then
        convert "$ppm" "$png" && rm "$ppm"
    elif python3 -c 'import PIL' 2> /dev/null; then
        python3 -c 'import sys; from PIL import Image; Image.open(sys.argv[1]).save(sys.argv[2])' "$ppm" "$png" && rm "$ppm"
    fi
done
rm -f "$out/datafile.sdf"
exit $status
