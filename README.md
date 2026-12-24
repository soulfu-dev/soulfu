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
The game is written in Rust and runs on Windows. The original C version, with the ports to Linux and Android, is in the history of this repository, up to commit `ac68403`.

Install [Rust](https://rustup.rs) with the Visual Studio C++ build tools it asks for, and run this in the project directory:
```
cargo run --release
```
There are no DLLs or submodules to get: windows, input, sound and OpenGL come straight from the system. The first start also makes `datafile.sdf` from the `datadir` and `language` folders. After changing something in those, make it again with:
```
cargo run --release -- --pack
```

+ To play it somewhere else, copy `target/release/soulfu.exe` and `datafile.sdf` to the same folder.
+ The settings are kept in `.soulfu/CONFIG.DAT`, in your user folder. By default, player 1 uses a gamepad: without one, choose the keyboard in the Controls menu.
+ Add `--features devtool` to have the development tools (hold down the C key in the main menu to see the button).

### Testing the game
```
cargo test
```
This checks the parts of the engine, and then plays whole games by itself, without opening a window: menus, one and four players, fighting, saving and loading. Every frame has to be the same as in the recorded games: what's drawn, where everybody is, the dice and the sound. In the end there's a list of what passed, which also goes to `target/playtest/relatorio.md` (both are in Portuguese).

+ `cargo test -- --include-ignored` also opens the real game for a moment, to see if the window, the sound card and closing it work.
+ `cargo test --features devtool` tests the development tools instead.
+ `cargo test --test playtest -- four_players` only plays the games with that in their name.
+ If you change how the game works on purpose, or something in `datadir`, the recorded games won't match anymore. Check that the differences are what you wanted, and then `cargo test --test playtest -- --record` makes them the right ones (do it with `--features devtool` too).
+ To add a game, put its keys and clicks in a new `.txt` file in `tests/playtest`, and use `--record`. The format is explained in `src/playtest/mod.rs`.

They don't test real gamepads, how it sounds, or the final picture on the screen.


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
+ As noted above, AI has been improved significantly. Your helpers can now fight a bit better against bumpy enemies (like rats or slimes). Apprentices can cast spells in an intelligent manner. Some TALK commands are implemented, e.g. hold your ground, charge, follow, go to the nearest door. The work is in progress, so expect even more changes.
+ Background music has been enabled. It was already there, composed by Aaron.
+ Support for resolutions up to 1920x1080. No stretching, no black stripes.
+ Rough translation to French, German, Italian and Spanish made with DeepL. Polish translation is much better as I speak Polish natively. Polish language-specific font characters have been added. Not all text has been translated, though.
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
+ proper translation - add language-specific font characters, translate books and monster names, etc.
+ network game - Aaron wrote a bunch of code for this feature, so I guess it could be made usable with relatively little effort,
+ port to platforms other than PC *(xmeadow confirms that build is possible for RG351 handheld console)*,
+ a new spell Drain - Aaron left some notes and an image (=ODRAIN.PCX), so maybe it could be finished,
+ new areas - judging from music files Aaron left, he had in mind designing Airship, Desert, Forest and Mountain areas,
+ even better AI - Apprentices could use a Gonne (G'nome's gun) and open chests or doors on demand, Kittens/Puppies could stop drowning so easily, heart collection AI could be refactored and extended to other characters, etc.
+ new weapons - maybe a spear, a trident?

But it's easier said than done.

Take a look at **notes/Master To Do List.txt** for even more ideas by Aaron himself.

## Trivia
+ Build with `--features devtool` to enable development tools inside the game. Hold down the C key to make a relevant button appear.
+ Luck gives you bonus to money and damage. You can find better stuff in chests, too.
+ Fortune cookies bring you luck.
+ Soldier can have one extra companion.
+ Mystic can turn undead by praying.
+ D'warf is immune to poison and petrification,
+ Successful taming requires three things - Tripe, high max HP of tamer and low HP of monster. Hit the monster a few times to soften it.
+ Unholy weapons make you hungry faster.
+ The spell Levitate can be used to create flying weapons.
