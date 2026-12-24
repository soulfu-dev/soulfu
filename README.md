# SoulFu: Back From The Dead

> A 3D action role-playing hack and slash dungeon crawler made by Aaron Bishop, the creator of Egoboo.

<div align="center">

![logo](soulfu_bftd.png)

[![Matrix](https://img.shields.io/matrix/soulfu%3Amatrix.org?label=Matrix)](https://matrix.to/#/#soulfu:matrix.org)

</div>

---

## Why is the subtitle so gloomy?
Well, the game seems to be forgotten among developers. I decided to make some effort to change status quo and wanted to show it by adding the unofficial "Back From The Dead" subtitle. I hope my work will be a seed of further development of the game.

## How to contribute?
1. Fork the repository.
2. Implement your idea. If you implement more than one feature, it is a good practice to create a separate branch for each feature.
3. Create a new pull request.
4. If I like the changes, I will merge them. If not... well, don't worry. You can develop your fork of SoulFu on your own :)

Having said that, I need to say that any help is really appreciated. Programmers, level designers, 2D/3D artists, translators, testers, etc. If you do not know where to start, just ask...

> [!IMPORTANT]
> If you REALLY want to contribute, create a pull request related to a **SINGLE feature** with **NO side effects**. Do not work on the branch requested to be pulled before resolving the pull request! Preferably, just create a separate feature branch for your implementation. Please read [the manual](https://git-scm.com/book/en/v2/Git-Branching-Basic-Branching-and-Merging) if in doubt.

> [!CAUTION]
> **Non-compliance** to the rule above may lead to **REJECTION of the pull request**!

## Building the game
Clone the repository; the data tools (`ssc`, `sdp`, `slc`) are part of it, so no submodules are needed for the desktop build:
```sh
git clone <repolink> soulfu
```
In a clone from before the tools were merged in, where `ssc`, `sdp` and `slc` were submodules, run `git submodule deinit -f ssc sdp slc` before pulling.

You need a C compiler, CMake 3.25 or newer, Ninja, pkg-config, and the development files of SDL2, libogg, libvorbis, libjpeg and OpenGL. Then:
```sh
cmake --preset release
cmake --build --preset release
./build/release/soulfu
```
This builds the data tools (`ssc`, `sdp`, `slc`), compiles the scripts, packs `build/release/datafile.sdf` and builds the game. The game looks for `datafile.sdf` in the current directory, next to the executable, in `../share/soulfu` relative to it, and at its install path.

| Preset | What it builds |
| --- | --- |
| `release` | optimised build with the system libraries |
| `dev` | debug build with the in-game development tools (hold C in game) and the extra tools `s3mc` and `sbca` |
| `asan` | debug build with AddressSanitizer and UndefinedBehaviorSanitizer |
| `linux-i386` | 32-bit x86 Linux on a 64-bit machine (needs the i386 libraries) |
| `windows-x64`, `windows-x86` | Windows cross build with MinGW-w64; downloads and builds SDL2, libogg, libvorbis and libjpeg-turbo itself |

`cmake --list-presets` lists them. Without presets, the usual `cmake -B build && cmake --build build` works too. The options are `SOULFU_DEVTOOL`, `SOULFU_SANITIZE`, `SOULFU_EXTRA_TOOLS`, `SOULFU_DEPS` (`SYSTEM` or `BUNDLED`), `SOULFU_VERSION` and `SOULFU_BUILD_GAME` (`OFF` builds only the data tools and `datafile.sdf`; the Android build uses it).

The game keeps its settings and saves in `~/.soulfu` (`%USERPROFILE%\.soulfu` on Windows). Set `SOULFU_HOME` to keep them somewhere else, for example next to a portable copy of the game.

### Packages
```sh
cd build/release && cpack                  # Linux: .deb and .tar.gz in packages/
cd build/windows-x64 && cpack              # Windows: NSIS installer (needs makensis) and .zip
```
For a Debian package that installs the game in `/usr/games`, configure with `-DCMAKE_INSTALL_BINDIR=games`. `cmake --install build/release --prefix /usr` installs the game directly.

### Examples

<details>
<summary>Debian / Ubuntu</summary>

```sh
sudo apt install build-essential cmake ninja-build pkg-config \
    libsdl2-dev libogg-dev libvorbis-dev libjpeg-dev libgl-dev
cmake --preset release
cmake --build --preset release
```
</details>

<details>
<summary>Arch Linux</summary>

There is a package in AUR: [soulfu-git](https://aur.archlinux.org/packages/soulfu-git). To build by hand:
```sh
sudo pacman -S base-devel cmake ninja sdl2-compat libogg libvorbis libjpeg-turbo libglvnd
cmake --preset release
cmake --build --preset release
```
</details>

<details>
<summary>Fedora</summary>

```sh
sudo dnf install gcc cmake ninja-build pkgconf-pkg-config \
    SDL2-devel libogg-devel libvorbis-devel libjpeg-turbo-devel mesa-libGL-devel
cmake --preset release
cmake --build --preset release
```
</details>

<details>
<summary>Windows (cross-compiling from Linux)</summary>

Install MinGW-w64 (Debian/Ubuntu: `mingw-w64`) and, for the installer, NSIS (`nsis`). The first configure downloads pinned, checksum-verified releases of SDL2, libogg, libvorbis and libjpeg-turbo and builds them, which takes a few minutes.
```sh
cmake --preset windows-x64
cmake --build --preset windows-x64
cd build/windows-x64 && cpack
```
The game needs only `SDL2.dll` next to `soulfu.exe`; the other libraries are linked in.
</details>

<details>
<summary>Windows with MSYS2</summary>

In a MinGW 64-bit shell:
```sh
pacman -S git mingw-w64-x86_64-gcc mingw-w64-x86_64-cmake mingw-w64-x86_64-ninja \
    mingw-w64-x86_64-pkgconf mingw-w64-x86_64-SDL2 mingw-w64-x86_64-libogg \
    mingw-w64-x86_64-libvorbis mingw-w64-x86_64-libjpeg-turbo
cmake --preset release
cmake --build --preset release
```
Clone the repository inside MSYS2, so script files keep Unix line endings. Copy `SDL2.dll` from `/mingw64/bin` next to the game to run it outside MSYS2.
</details>

<details>
<summary>Android</summary>

Check out the SDL2 submodule (`git submodule update --init android/app/src/main/cpp/SDL2`) and build with Gradle; it builds `datafile.sdf` with CMake first, so `cmake` and a host C compiler are needed too:
```sh
cd android
./gradlew assembleDebug
```
Set `ANDROID_NDK_HOME` to build with a particular NDK; otherwise the Gradle plugin's default NDK is used. The version name and code come from `git describe` and the commit count.

The app copies `datafile.sdf` out of the APK on the first start and after every update. The config and saves are in the app's internal storage (`files/.soulfu`), which Android backs up.
</details>

<details>
<summary>Nix / NixOS</summary>

The flake provides a development shell with everything needed (`experimental-features = nix-command flakes` in `nix.conf`):
```sh
nix develop
cmake --preset release
cmake --build --preset release
./build/release/soulfu
```
</details>

## Touch controls

On a touch screen (Android, or a touch screen laptop or tablet) the screen also works as a game pad: it is listed as one more joystick in the Controls window, so pick it there like any game pad (with no game pad connected it is Joystk 1, which player 1 uses by default). In the game, a stick on the lower left moves and five buttons on the lower right act as joystick buttons 1-5 (by default left hand, right hand, special 1, special 2 and items). A small button on the upper right opens the pause menu, like the Escape key (or Back on Android). A tap on a window clicks it, also where the stick is; holding a finger still on an item for half a second uses it, like a right click. A drag over the world turns the camera and a pinch zooms. A tap on a text field, such as a name or the address of a network game, opens Android's keyboard; other systems' keyboards have to be opened by hand. While the Controls window waits for a new button, the five buttons show there too. The only thing that needs a real keyboard is the roguelike minigame in one of the books (number pad). `SOULFU_TOUCH=1` turns the touch joystick on from the start where SDL doesn't report a touch screen.

## Network play (work in progress)

Network co-op is being rebuilt: one player's game hosts and is the authority, the others join it as clients (up to four players). So far a client sees the host's game (rooms, characters, particles, sounds and music) with a camera of its own, chat works, and the client's player 1 controls (keyboard or game pad) drive a player in the host's game: the client with peer number N is player N+1 there. Each client creates its own character and has its own status, inventory, shop and book windows, at its own screen size and window scale: the scripts of those windows run on the host, with the client's mouse and keyboard, and the client draws them. Their text is in the host's language. Choose Network Game in the main menu to host a game or join one: type the host's address there (`<address>[:<port>]`, UDP 17859 by default). The host's menu shows its address on the local network and who has joined; New Game or Load Game starts, and clients wait in their menu until then. The name and address are kept in `NETWORK.TXT` next to `CONFIG.DAT`; `SOULFU_NET_PORT` changes the port the menu hosts on. Without the menu, start one copy with `SOULFU_NET_HOST=` (or `SOULFU_NET_HOST=<port>`; the default is UDP 17859) and another with `SOULFU_NET_JOIN=<address>[:<port>]`, each with a `SOULFU_NET_NAME`. Both need the same `datafile.sdf`. Joins, departures and chat show in the message window, and the main menu says why joining failed or a game ended. Start a game on the host: clients get a character creation window of their own, and after the host's Start Game they show the host's game and their controls move those characters. Escape on the client leaves the host's game. The party changes rooms together.

To let others join over the internet, the host chooses Open to the internet in that menu (or sets `SOULFU_NET_INTERNET=1`). The game asks the router to open the port, with UPnP or NAT-PMP, and shows the address to give to the others. It never does this by itself, because the port is then open to anyone who knows the address, and the connection isn't encrypted. The port is closed when the host stops hosting; if the game crashes, most routers close it within an hour. If it doesn't work, the menu says why:
+ no answer from the router, or it didn't open the port: turn on UPnP in the router's settings, or forward UDP port 17859 to the host there. A firewall on the host's computer has to let the game in, too.
+ the router has no public address: it's behind another router, or the internet provider shares one address among its customers (CGNAT). Somebody else should host, or everybody can join the same VPN.

Players can come and go at any time. Whoever joins a running game makes a character in a window with a Start Game button of its own, and appears next to another player. When somebody leaves or loses the connection, their character disappears but is kept: a client with the same name gets it back, next to another player, even if its old connection hasn't timed out yet (8 to 10 seconds) or it comes back from another address, as a phone does that leaves the Wi-Fi. Only the host saves and loads games. A saved game has everybody's characters and the names of their players, so they get them back there too; a character from an older save goes to the first client who joins. If all four characters are taken but somebody is away, a new client gets the character of the one who's away. A local player the host had in that slot gets it back when the client leaves.

On a bad connection, lost packets are made up for: the game works with 200 ms ping and 15% of the packets lost each way, though the client's picture stops now and then. If the connection goes away, a client's character stops walking after a quarter of a second, and goes on when it's back within about 8 seconds; after that the client keeps the last picture and tries to join again by itself for about a minute (`SOULFU_NET_RETRY=<seconds>` changes that, 0 turns it off). It gets its character back, next to another player, also if the party is in another room by then. Escape stops the waiting. A client doesn't try again when the host quit, or threw it out. When a client leaves a network game, its `LOGFILE.TXT` says how often and how long its picture stood still. A client's own character reacts after the ping plus about a tenth of a second, as the host moves it.

## Running the tests
After building, run `ctest --preset release`. The script compiler, data tool and headless game smoke tests are described in [tests/README.md](tests/README.md). The smoke tests need `xvfb-run` (package `xvfb` on Debian/Ubuntu).

## Downloads and CI
Every push and pull request is built and tested by [GitHub Actions](.github/workflows/ci.yml): Linux release and sanitizer builds with the tests, Windows 64- and 32-bit builds (the 64-bit one runs the smoke tests under Wine), Linux packages for amd64, arm64 and i386, and an Android debug APK. The packages of each run can be downloaded from its page for 14 days. Every push to `master` that passes replaces the [latest](../../releases/tag/latest) pre-release with its packages.

## What has been done till now?
+ Tools for handling **datafile.sdf** (the archive where all game data is stored) have been implemented. Maybe they are not of the highest quality, but they get work done. To be precise:
  + data packer/unpacker,
  + 3D model converter,
  + language file converter,
  + music converter,
  + bytecode analyser,
  + script compiler.
+ A few mods have been merged:
  + Squire AI by Poobah *[note: AI has been largely modified since the original release of Poobah's AI]*,
  + Mana Regeneration by Xuln *[note: it has been extended to Apprentices]*,
  + Saving System by Xuln *[note: some issues leading to loss of game progress have been fixed]*,
  + Sky Box by MiR,
  + Arena by bravebebe.
+ 64 bit platform support by xmeadow.
+ Each source file is compiled on its own instead of all of them being included into soulfu.c. Each `source/<name>.c` shares what other files need through `source/<name>.h`, and `soulfu.h` includes them all; a new source file goes into `source/sources.cmake`.
+ The game draws with OpenGL 3.3 core (OpenGL ES 3.0 on Android, without gl4es) through `source/gfx.c`: vertex buffers and shaders instead of immediate mode and the fixed-function pipeline. The display macros call it, so the drawing code is unchanged; `tests/compare_renderer.sh` checks it against the old renderer.
+ A new network transport (`source/net.c`) on [ENet](https://github.com/lsalzman/enet) (in `thirdparty/enet`): a host and up to three clients over UDP, with a join handshake that checks the protocol version and `datafile.sdf`, reliable and unreliable messages, and timeouts. It replaces Aaron's unfinished peer-to-peer code; see Network play above.
+ Clients of a network game show the host's game (`source/mirror.c`): 31 snapshots a second with only what changed since the last one the client confirmed (`source/netsnap.c`), drawn 80 ms in the past so that movement stays smooth.
+ Clients of a network game have their own windows (`source/winshare.c`): character creation, inventory, shops and books run on the host for each player, are drawn on that player's computer, and get its mouse and keyboard. Clients also have the map of the whole dungeon.
+ A network menu (`datadir/WNETGAME.SRC`) to host, join and wait for the others, in all languages, instead of the old server browser.
+ The host's router is asked to let others join over the internet (`source/portmap.c`, UPnP and NAT-PMP).
+ Players can join, leave and come back in the middle of a network game (`datadir/NETSLOT.SRC`), and saved games remember whose characters are whose.
+ Scripts see memory at 32-bit addresses (source/scriptmem.c), so values that hold memory - files, objects, strings - fit a script integer on 64-bit machines too, instead of the earlier workarounds that kept pointers on the side.
+ As noted above, AI has been improved significantly. Your helpers can now fight a bit better against bumpy enemies (like rats or slimes). Apprentices can cast spells in an intelligent manner. Some TALK commands are implemented, e.g. hold your ground, charge, follow, go to the nearest door. The work is in progress, so expect even more changes.
+ Background music has been enabled. It was already there, composed by Aaron.
+ Support for resolutions up to 1920x1080. No stretching, no black stripes.
+ Rough translation to French, German, Italian and Spanish made with DeepL. Polish translation is much better as I speak Polish natively. Polish language-specific font characters have been added. The language files are UTF-8 with a key per phrase ([language/README.md](language/README.md)); monster, item and spell names are translated too, and so are the books the game hands out (the guide, the magic catalogue, the bestiary, the arms book and the roguelike minigame). The fonts have the accented letters, capitals included, of all six languages.
+ Elf has been rebalanced. The initial HP, strength and intelligence have been lowered. Taming, especially mountable monsters, is easier. The bow equipped initially by Elf is magical.
+ Some bug fixing has been done around G'nome Copter. Now it can be built by G'nome at intelligence of 30.
+ Port to SDL2.
+ Much better joystick support thanks to MiyanoOsu.
+ Syntax definition for Sublime to add syntax highlighting for SoulFu scripting language (by Sky).

## What could be done?
I do not promise anything as the project is done in my free time. I have some ideas, though:
+ avoid recompilation of unchanged scripts by the script compiler,
+ a standalone room editor *(in progress by xmeadow)*,
+ conversion of 3D models along with skeletal animation data *(in progress by xmeadow)*,
+ proper translation - a native speaker's review of the French, German, Italian and Spanish texts,
+ network game - the transport, remote players' input, showing the host's game on the clients, the clients' windows, and joining and leaving in the middle of a game, and the menus are done (see Network play); as is opening the router's port for joining over the internet; next are hosting behind a shared address, which needs a server in between,
+ port to platforms other than PC *(xmeadow confirms that build is possible for RG351 handheld console)*,
+ a new spell Drain - Aaron left some notes and an image (=ODRAIN.PCX), so maybe it could be finished,
+ new areas - judging from music files Aaron left, he had in mind designing Airship, Desert, Forest and Mountain areas,
+ even better AI - Apprentices could use a Gonne (G'nome's gun) and open chests or doors on demand, Kittens/Puppies could stop drowning so easily, heart collection AI could be refactored and extended to other characters, etc.
+ new weapons - maybe a spear, a trident?

But it's easier said than done.

Take a look at **notes/Master To Do List.txt** for even more ideas by Aaron himself.

## Trivia
+ Build with the `dev` preset (or `-DSOULFU_DEVTOOL=ON`) to enable development tools inside the game. Hold down the C key to make a relevant button appear.
+ Luck gives you bonus to money and damage. You can find better stuff in chests, too.
+ Fortune cookies bring you luck.
+ Soldier can have one extra companion.
+ Mystic can turn undead by praying.
+ D'warf is immune to poison and petrification,
+ Successful taming requires three things - Tripe, high max HP of tamer and low HP of monster. Hit the monster a few times to soften it.
+ Unholy weapons make you hungry faster.
+ The spell Levitate can be used to create flying weapons.
