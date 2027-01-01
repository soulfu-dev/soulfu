# What has changed since the original game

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
+ A new network transport (`source/net.c`) on [ENet](https://github.com/lsalzman/enet) (in `thirdparty/enet`): a host and up to three clients over UDP, with a join handshake that checks the protocol version and `datafile.sdf`, reliable and unreliable messages, and timeouts. It replaces Aaron's unfinished peer-to-peer code; see [Network play](NETWORK.md).
+ Clients of a network game show the host's game (`source/mirror.c`): 31 snapshots a second with only what changed since the last one the client confirmed (`source/netsnap.c`), drawn 80 ms in the past so that movement stays smooth. They follow the host's speed, as its game runs slower on a slow computer.
+ Clients of a network game have their own windows (`source/winshare.c`): character creation, inventory, shops and books run on the host for each player, are drawn on that player's computer, and get its mouse and keyboard. Clients also have the map of the whole dungeon.
+ A network menu (`datadir/WNETGAME.SRC`) to host, join and wait for the others, in all languages, instead of the old server browser.
+ The host's router is asked to let others join over the internet (`source/portmap.c`, UPnP and NAT-PMP).
+ Players can join, leave and come back in the middle of a network game (`datadir/NETSLOT.SRC`), and saved games remember whose characters are whose.
+ Scripts see memory at 32-bit addresses (source/scriptmem.c), so values that hold memory - files, objects, strings - fit a script integer on 64-bit machines too, instead of the earlier workarounds that kept pointers on the side.
+ AI has been improved significantly. Your helpers can now fight a bit better against bumpy enemies (like rats or slimes). Apprentices can cast spells in an intelligent manner. Some TALK commands are implemented, e.g. hold your ground, charge, follow, go to the nearest door. The work is in progress, so expect even more changes.
+ Background music has been enabled. It was already there, composed by Aaron.
+ Support for resolutions up to 1920x1080. No stretching, no black stripes.
+ Translation to six languages: English, French, German, Italian, Spanish and Polish. The language files are UTF-8 with a key per phrase ([language/README.md](../language/README.md)); monster, item and spell names are translated too, and so are the books the game hands out (the guide, the magic catalogue, the bestiary, the arms book and the roguelike minigame). The fonts have the accented letters, capitals included, of all six languages.
+ Elf has been rebalanced. The initial HP, strength and intelligence have been lowered. Taming, especially mountable monsters, is easier. The bow equipped initially by Elf is magical.
+ Some bug fixing has been done around G'nome Copter. Now it can be built by G'nome at intelligence of 30.
+ Port to SDL2.
+ Much better joystick support thanks to MiyanoOsu.
+ Syntax definition for Sublime to add syntax highlighting for SoulFu scripting language (by Sky).
+ Controls (`source/binding.c`): a clicked slot takes the next key or button, which moves there from whatever slot had it (also another player's), Escape cancels, and keys and buttons show by name. Game pads that SDL knows, also from the mappings of [SDL_GameControllerDB](https://github.com/mdqinc/SDL_GameControllerDB) in `datadir/GAMEPADS.DAT` and the player's own `GAMEPADS.TXT`, have the same buttons and sticks whatever order they report them in; on other joysticks each way of each axis can be bound.
