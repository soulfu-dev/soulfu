# Tests

```sh
make            # build the game and datafile.sdf first
make test       # everything below
```

| Command | What it checks |
| --- | --- |
| `make test-tools` | `tests/test_scripts.sh`: every `datadir/*.SRC` compiles, compiling twice gives identical output, and the `.RUN` files match `tests/golden/scripts.sha256`.<br>`tests/test_datatools.sh`: data file names fit 8.3, `datafile.sdf` holds exactly the files in `datadir`, language files survive a round trip through `.LAN`, and every language file has as many lines as `ENGLISH.txt`. |
| `make test-smoke` | Runs the game under Xvfb with each script in `tests/smoke/`. A run passes when the game quits normally at the end of the script, the log has no `ERROR` lines and contains every `#expect` line of the script. |
| `make asan` | Builds `soulfu-asan` with AddressSanitizer and UndefinedBehaviorSanitizer. Run the smoke tests with it: `SOULFU_BINARY=./soulfu-asan ASAN_OPTIONS=detect_leaks=0 make test-smoke` |

The smoke tests need `xvfb-run` (Debian/Ubuntu package `xvfb`) and a Mesa OpenGL driver. Set `SOULFU_TEST_DISPLAY=host` to watch them on your own display instead.

## When the golden test fails

`tests/golden/scripts.sha256` records the compiled form of every script. It changes whenever a script or the compiler changes. If the change is intended, refresh it and commit the new file with your change:

```sh
tests/test_scripts.sh --update
```

If you didn't touch any script, the compiler's output changed: check that this was intended.

## Smoke test output

Each run leaves `LOGFILE.TXT`, `stderr.txt` and screenshots in `tests/output/<script>/`. CI uploads that directory as the `smoke-test-output` artifact. `languages` takes a screenshot of the main menu in every language, which helps when checking translated layouts.

## Writing a smoke test script

Scripts are run by the test hooks in `source/testhook.c`, which only act when these environment variables are set:

- `SOULFU_INPUT=<file>`: the script to replay
- `SOULFU_SEED=<n>`: fixed game seed (`tests/run_game.sh` uses 1)
- `SOULFU_QUIT_AFTER=<n>`: quit after n ticks as a safety net

Each line starts with a tick (16 ms game ticks since the main loop started), followed by a command. Coordinates are virtual screen coordinates, which are 533×300 at the 1280×720 test resolution.

```
#expect Starting game        # the log must contain this text
1300 click 258 103           # left click (the cursor moves there first)
1400 move 100 100            # move the cursor
1500 key W 120               # hold W for 120 ticks (default: one frame)
1600 shot town.ppm           # screenshot of the next frame
1700 quit
```

To find coordinates, add a `shot` and look at the picture: the virtual x is pixel x × 533 / 1280 and the virtual y is pixel y × 300 / 720.

`tests/run_game.sh` gives each run its own `HOME` with a test `CONFIG.DAT`: a 1280×720 window, with player 1 on the keyboard (WASD to move, U/I/J/K for actions, Escape for the menu).

Character creation isn't controlled by `SOULFU_SEED` yet, so the starting character can differ between runs. Don't write scripts that depend on the character class.

## Known gaps

- The sanitizer build turns off the alignment and negative-shift checks. The old code reads packed data through casts everywhere. Fixing that means replacing those reads with `memcpy`-based helpers.
- Leak checking is off (`detect_leaks=0`).
- Timing is wall-clock based, so ticks are approximate on a slow machine. Leave generous gaps between steps.
