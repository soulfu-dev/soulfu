# Tests

The tests run with CTest from a build directory:

```sh
cmake --preset release && cmake --build --preset release
ctest --preset release            # everything
ctest --preset release -L tools   # only the tool tests
ctest --preset release -L smoke   # only the smoke tests
ctest --preset release -L net     # only the network tests
```

| Test | What it checks |
| --- | --- |
| `tools.scripts` | `tests/test_scripts.sh`: every `datadir/*.SRC` compiles and links (no missing functions or files; the scripts are compiled in a copy of `datadir` with the converted language files, as in the build), compiling twice gives identical output, and the `.RUN` files match `tests/golden/scripts.sha256`. |
| `tools.data` | `tests/test_datatools.sh`: data file names fit 8.3, the build's staging directory holds every `datadir` file unchanged, `datafile.sdf` holds exactly the staged files and repacking them gives an identical archive, the staged `DEFINE.TXT` has the `LANG_` phrase numbers added, every language file converts with `slc` to the staged `.LAN`, and small cases check slc's fallback to English, font mapping and errors. |
| `tools.scriptmem` | `tests/test_scriptmem.c`: the script memory map gives 64 KB aligned 32-bit addresses, turns addresses into pointers and back (block ends included), logs small numbers, negative numbers and unknown pointers, and forgets removed blocks. |
| `tools.binding` | `tests/test_binding.c`: key bindings (`source/binding.c`): a key or button given to a slot moves there from the slot that had it, the player's own or another keyboard player's; emptying a slot always works; Escape and keys the device doesn't have can't be bound; loading CONFIG.DAT never takes another player's key; a slot listens until a key (Escape cancels), its own joystick's button, or another slot listening; and the names shown for keys, game pad buttons and the axes of other joysticks fit the Controls window. |
| `net.transport` | `tests/test_net.c`: the network transport (`source/net.c`) with a host and clients in one process over 127.0.0.1: joining and peer numbers, names, 500 reliable messages in order, a 64 KB message, unreliable messages (never out of order) and one bigger than a UDP packet, what can't be sent, a full game, leaving, a kick, refused joins (other datafile, other protocol, wrong connect data, garbled or missing hello), bad addresses, the host quitting, the host choosing who gets which number, a crashed client coming back before its old connection timed out, and the 8 s timeout when nobody answers. Cross builds run it under the emulator too. |
| `net.badlink` | `tests/test_badlink.c`: the transport over a relay (`tests/badlink.c`) that loses, delays, reorders and doubles packets: reliable messages arrive once and in order, unreliable ones never out of order, joining with 20% lost each way, 2 and 6 seconds without a connection, one message that's lost again and again, a connection that's gone for good, a client that comes back from another address, and one that tries to push somebody out. |
| `net.snapshots` | `tests/test_netsnap.c`: the delta-compressed snapshots (`source/netsnap.c`): random changes to a table of objects sent to three clients over a link that loses up to 60% of the snapshots and 90% of the confirmations, with a client joining late and one replaced; every snapshot that arrives must leave the client with exactly what the host had. Also message sizes, cut-off messages and random bytes. |
| `net.game` | `tests/test_net_game.sh`: two copies of the game, one hosting on a loopback port (`SOULFU_NET_HOST`) and one joining it (`SOULFU_NET_JOIN`); each sends a chat message with the `say` test command (`tests/net/*.txt`), the host starts a game with the client as player 2, the client names its character, drags an item in its inventory and opens a book in windows that run on the host, and its keyboard walks that player. The test checks both got the other's chat, the client joined as player 2, the name the client typed is in its own `CONFIG.DAT` and not in the host's, player 2 walked in the host's game (from the `players` test command's positions) while the host's player 1 stood still, the client showed both where the host had them and followed the party through the town's gate into the next room, and the host saw the client leave. The client's screenshots are in `test-output/net-client`. Needs `xvfb-run` like the smoke tests. |
| `net.poor`, `net.awful` | `net.game` over a bad connection: 200 ms ping with 80 ms jitter, and 5% or 15% of the packets lost each way. All the same checks, and how often and how long the client's picture stood still. Screenshots are in `test-output/net-poor-*` and `net-awful-*`. |
| `net.outage` | `tests/test_net_outage.sh`: the connection goes away for 2 seconds while the client walks (its character stops, then walks on), then until both sides have given up on it (the character is put away). The host goes to another room meanwhile. When the connection is back, the client joins again by itself, gets its character in the new room, and can walk. |
| `net.giveup` | `tests/test_net_giveup.sh`: the connection goes away for good. One client tries to join again for a while (`SOULFU_NET_RETRY`) and goes back to its menu; another one's player presses Escape and quits meanwhile. |
| `net.slow` | `tests/test_net_slow.sh`: a host whose computer draws only some 10 pictures a second, so that its game runs slower than it should: the client's picture must follow it smoothly. |
| `net.respawn` | `tests/test_net_respawn.sh`: a client's action buttons in its windows: it changes what it holds in the inventory, and after the whole party was defeated, both players come back in town by pressing a button. |
| `net.party` | `tests/test_net_party.sh`: a host and two clients: everybody sees the hits of the others on their screen, also after one left and after the others were defeated. |
| `net.three` | `tests/test_net_three.sh`: a host and three clients, one of them with 300 ms ping and 20% lost each way: everybody sees everybody, and the other two don't notice (measured once all four play). Runs four copies of the game at once, which is too slow under Wine, so the Windows presets leave it out. |
| `net.garbage` | `tests/test_net_garbage.sh`: a client that sends the host thousands of random messages, keys, clicks, settings and packets while it starts a game and plays; then a real client joins. Most useful in the sanitizer build. |
| `net.join` | `tests/test_net_join.sh`: joining and leaving in the middle of a game (`tests/net/join_*.txt`). The host starts a game alone; a client joins, makes a character and leaves; it comes back and gets that character again; the host saves and quits. A second host loads the save, where the client's character is away until the client joins. Logs and screenshots are in `test-output/net-join-*`. |
| `net.menu` | `tests/test_net_menu.sh`: hosting and joining through the network menu (`tests/net/menu_*.txt`). The client edits its name and joins the address in its `NETWORK.TXT`; the host starts a game, goes back to the menu, stops hosting and hosts again; the first time, a fake router opens its port to the internet; the client taps its character's name in a window drawn by the host; it joins a second time and leaves. Logs and screenshots are in `test-output/net-menu-*`. |
| `net.portmap` | `tests/test_portmap.c`: opening the router's port for internet play (`source/portmap.c`), against a fake router in the same process: UPnP and NAT-PMP, taken ports, refusals, no public address, bad answers and no answer. No real router is asked. |
| `smoke.recompile` | DEVTOOL builds only (`dev`, `asan`): recompiles and relinks every script inside the game, as the in-game script editor does, and checks that every RUN file comes out exactly as ssc built it. Scripts with a `#requires devtool` line are only added for DEVTOOL builds. |
| `smoke.touch` | Plays with the touch controls (`source/touch.c`): forces the touch joystick on, taps through the menus, walks with the stick, presses a button and drags the camera. |
| `smoke.touch-camera` | `tests/test_touch_camera.sh`: how far drags, flicks and pinches turn and zoom the camera, and that near misses of the buttons, sloppy taps and stray fingers don't. |
| `smoke.touch-windows` | Uses the windows by touch alone: a text field (which asks for the on-screen keyboard), a new button in the Controls window, an item used by holding it, and the menu button. |
| `smoke.controls` | `tests/test_controls.sh`: two players on one keyboard in the Controls window (`tests/controls/rebind.txt`, issue #54): a clicked slot listens and shows "Press key", Escape cancels, a second click empties it, a key moves from player 1 to player 2, key names ("LShift"), and the keys in the CONFIG.DAT that Save Changes writes. Then a virtual game pad (`tests/controls/gamepad.txt`): A, the right stick pushed left and up, the left trigger and the pad's left are bound by name and saved with the numbers older bindings have. A virtual joystick that SDL doesn't know (`tests/controls/joystick.txt`): buttons by number, each way of an axis but the first two as a button (\"Axis 3-\"); and the same joystick with a mapping in the player's `GAMEPADS.TXT` (`tests/controls/mapped.txt`), which makes it a game pad. |
| `smoke.gamepad` | Plays with a virtual game pad that SDL knows (the test hook's `pad` commands): walks with the left stick, and its buttons, triggers and right stick reach the game as the buttons the bindings use. SDL maps this pad with the right stick on axes 2 and 3, which the game used to take for a trigger. |
| `smoke.<script>` | `tests/test_smoke.sh`: runs the game under Xvfb with `tests/smoke/<script>.txt`. The game sees only the tests' virtual joysticks, not the ones plugged into the computer (`SOULFU_HIDE_JOYSTICKS`, see `tests/run_game.sh`). A run passes when the game quits normally at the end of the script, the log has no `ERROR` lines and contains every `#expect` line of the script. |

For the sanitizer build, use the `asan` preset: `cmake --preset asan && cmake --build --preset asan && ctest --preset asan`.

The smoke tests need `xvfb-run` (Debian/Ubuntu package `xvfb`) and a Mesa OpenGL driver. Without `xvfb-run` they show up as disabled. Set `SOULFU_TEST_DISPLAY=host` to watch them on your own display instead.

The Windows presets run the same smoke tests under Wine (`ctest --preset windows-x64`, which needs `wine`, `xvfb-run` and a Mesa driver). They use a Wine prefix in the build directory, so `~/.wine` is left alone. Each game runs in a copy of that prefix, because games that share one can crash each other; the copy is removed afterwards. Run them without `ctest -j` if Mesa draws in software there: the timing goes wrong when the games are too slow.

To play over a bad connection yourself, start a host and then a relay: `build/release/tests/test_badlink relay 20001 17859 100 40 5 600 cut` passes packets from port 20001 to the host's 17859 for 600 seconds, 100 ms ± 40 later, losing 5% each way, and nothing at all while a file named `cut` exists. Join `127.0.0.1:20001`.

To run a script by hand, point it at the build directory (default `build/release`): `SOULFU_BUILD_DIR=build/dev tests/test_smoke.sh new_game`.

## When the golden test fails

`tests/golden/scripts.sha256` records the compiled form of every script. It changes whenever a script or the compiler changes. If the change is intended, refresh it and commit the new file with your change:

```sh
tests/test_scripts.sh --update
```

If you didn't touch any script, the compiler's output changed: check that this was intended.

## Smoke test output

Each run leaves `LOGFILE.TXT`, `stderr.txt` and screenshots in `<build dir>/test-output/<script>/`. CI uploads that directory as the `smoke-test-output-<job>` artifact, kept for 14 days. `languages` takes a screenshot of the main menu in every language, which helps when checking translated layouts.

## Writing a smoke test script

Scripts are run by the test hooks in `source/testhook.c`, which only act when these environment variables are set:

- `SOULFU_INPUT=<file>`: the script to replay
- `SOULFU_SEED=<n>`: fixed game seed (`tests/run_game.sh` uses 1)
- `SOULFU_QUIT_AFTER=<n>`: quit after n ticks as a safety net
- `SOULFU_FIXED_STEP=1`: every drawn frame advances exactly one tick (and 1/60 s of camera time), however long it took, so runs with the same seed and script draw the same pictures

`tests/run_game.sh` also sets `SOULFU_HOME`, which moves the game's `.soulfu` directory (config and saves) out of your home directory. Unlike `HOME`, it also works under Wine.

Each line starts with a tick (16 ms game ticks since the main loop started), followed by a command. Coordinates are virtual screen coordinates, which are 533×300 at the 1280×720 test resolution.

```
#expect Starting game        # the log must contain this text
#env SOULFU_TOUCH=1          # environment variable for the game
#config 279 02               # patch a CONFIG.DAT byte (here: player 1 uses joystick 1)
1300 click 258 103           # left click (the cursor moves there first)
1350 rclick 224 230          # right click (uses an inventory item, such as a book)
1400 move 100 100            # move the cursor
1420 press 100 100           # hold the left button, to drag something...
1450 release 140 100         # ...and drop it here
1500 key W 120               # hold W for 120 ticks (default: one frame)
1510 key Keypad_6            # SDL key names; _ stands for a space
1600 shot town.ppm           # screenshot of the next frame
1620 touch 0 down 70 230     # touch screen: finger 0-9, down/move/up, x, y
1630 touch 0 up 70 230
1650 recompile               # recompile all scripts and check nothing changed (DEVTOOL builds)
1660 await 2                 # stop counting ticks until 2 players are in the network game
1670 await -1                # ...or until there's nobody but us
1670 items                   # log what the players' characters carry (host only)
1675 defeat                  # take the players' characters out, as if defeated (host only)
1676 hurt 2 3                # set player 2's hits to 3 (host only)
1677 texts                   # log every text in the next frame
1680 controls                # log where the camera looks and which buttons are down
1700 quit
```

To find coordinates, add a `shot` and look at the picture: the virtual x is pixel x × 533 / 1280 and the virtual y is pixel y × 300 / 720.

`tests/run_game.sh` gives each run its own `HOME` with a test `CONFIG.DAT`: a 1280×720 window, with player 1 on the keyboard (WASD to move, U/I/J/K for actions, Escape for the menu).

Character creation isn't controlled by `SOULFU_SEED` alone, because it depends on timing: the starting character can differ between runs unless `SOULFU_FIXED_STEP` is set too. Don't write smoke scripts that depend on the character class.

## Comparing renderers

`tests/compare_renderer.sh <reference> [<binary>]` plays every scene in `tests/visual/*.txt` with two builds and compares their screenshots pixel by pixel. It uses a fixed seed and `SOULFU_FIXED_STEP`, so both draw the same frames. The reference is a game binary or a git commit; a commit is built once into `build/renderer-ref/<commit>`. The second binary defaults to `build/release/soulfu`. `build/renderer-compare/` gets both pictures of each shot and a diff picture with the differing pixels in red. The script fails if more than `SOULFU_DIFF_LIMIT` percent (default 0.5) of a shot's pixels differ by more than 16 in some channel. It needs Python with Pillow and isn't part of `ctest`.

It is for the move to the new renderer: run it against the last commit with the old one after each change, and add a scene to `tests/visual/` for anything the scenes don't show yet.

## Known gaps

- The sanitizer build turns off the alignment and negative-shift checks. The old code reads packed data through casts everywhere. Fixing that means replacing those reads with `memcpy`-based helpers.
- Leak checking is off (`detect_leaks=0`).
- Timing is wall-clock based, so ticks are approximate on a slow machine. Leave generous gaps between steps.
