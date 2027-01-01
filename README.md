# SoulFu: Back From The Dead

<div align="center">

![SoulFu: Back From The Dead](soulfu_bftd.png)

**A free 3D hack and slash dungeon crawler for one to four players, on Windows, Linux and Android.**

[Download](https://github.com/soulfu-dev/soulfu/releases/tag/latest) · [How to play](#how-to-play) · [Playing together](#playing-together) · [Chat with us](https://matrix.to/#/#soulfu:matrix.org)

</div>

Pick a hero, stock up in town, hire some helpers and fight your way through dungeons that are different every time. Swing swords, shoot bows, cast spells, tame monsters and ride them, build a kart, and try not to starve.

SoulFu was made by Aaron Bishop, the creator of Egoboo, and then forgotten for years. We brought it back from the dead: it runs on today's computers and phones, and it keeps getting better.

| ![A hero in the town, in front of the castle](docs/images/town.jpg) | ![A fight with a skulton, a porc and other monsters](docs/images/fight.jpg) |
| :---: | :---: |
| ![The inventory](docs/images/inventory.jpg) | ![Two players in a network game](docs/images/network.jpg) |

## Download

Get the file for your system from the **[latest release](https://github.com/soulfu-dev/soulfu/releases/tag/latest)**:

| System | File |
| --- | --- |
| Windows | `…-win64.exe` (installer) or `…-win64.zip` (just unpack it); `win32` for old 32-bit Windows |
| Debian, Ubuntu, Mint | `…_amd64.deb` |
| Arch Linux | [soulfu-git](https://aur.archlinux.org/packages/soulfu-git) from the AUR |
| Other Linux | `…-linux-amd64.tar.gz` |
| Android 8 or newer | `…-android-arm64-debug.apk`; Android asks you to allow installing apps from outside the store |

For Linux on ARM or 32-bit computers, take `arm64` or `i386` instead of `amd64`. The release always has the newest version, which is built automatically after every change.

## How to play

> [!IMPORTANT]
> **No game pad on your computer?** Before your first game, open **Controls** in the main menu and choose **Keyboard** for player 1. Otherwise Local Game won't start.

Choose **Local Game**, make a character and press **Start Game**. Up to four players can share one computer, each with their own game pad or keys.

| | Keyboard |
| --- | --- |
| Walk | W A S D |
| Use what's in your left / right hand | U / I |
| Jump | J |
| Talk to your helpers | K |
| Inventory | O; keep it pressed and press other buttons to use things |
| Turn the camera | drag with the mouse, or 7 and 9 on the number pad |
| Zoom | `+` and `-` |
| Menu: save or quit | Escape |
| Pause | F9 |

You can change the keys and game pad buttons under **Controls**: click a slot and press the key or button you want (Escape cancels, a second click empties the slot). A key that another slot had, also another player's, moves to the new one. If your game pad's sticks or buttons come out wrong, it may be one SDL doesn't know: put a mapping for it (from a tool such as the [SDL2 Gamepad Tool](https://generalarcade.com/gamepadtool/)) into `GAMEPADS.TXT` in the game's `.soulfu` folder, next to `CONFIG.DAT`. The game's `LOGFILE.TXT` lists each joystick with the GUID a mapping starts with. On a phone or tablet there's a stick on the left and buttons on the right: 1 and 2 for your hands, 3 to jump, 4 to talk and 5 for the inventory. Drag anywhere else to turn the camera and pinch to zoom ([more about touch controls](docs/TOUCH.md)).

### Good to know
+ You get hungry, so buy a food ration before you leave the town, or hunt.
+ You can only save in a town.
+ Hire helpers in the castle's training room: jump on the post.
+ Only two of the eight classes are open at first. For the others, choose **Be Nice!** in the main menu and type the sentence it asks for, each time you start the game. It costs nothing but a good deed.
+ Light wounds heal easily, heavy ones don't. Enchantments tie up some of your mana while they last.
+ Read the books you find. One of them is a game of its own.
+ Luck gives you bonus to money and damage. You can find better stuff in chests, too.
+ Fortune cookies bring you luck.
+ Soldier can have one extra companion.
+ Mystic can turn undead by praying.
+ D'warf is immune to poison and petrification.
+ Successful taming requires three things - Tripe, high max HP of tamer and low HP of monster. Hit the monster a few times to soften it.
+ Unholy weapons make you hungry faster.
+ The spell Levitate can be used to create flying weapons.

## Playing together

Up to four players can also play over a network, each on their own computer or phone.

1. Everybody installs **the same version** of the game. Different versions can't play together.
2. One player chooses **Network Game** and **Host Game**. The game shows the address the others need.
3. The others choose **Network Game**, type that address and choose **Join Game**.
4. The host starts a new or saved game, and everybody makes a character.

To play over the internet, the host also chooses **Open to the internet**. That doesn't work with every router or internet provider; [here is what you can do then](docs/NETWORK.md).

Friends can join, leave and come back at any time, and get their character back. The host saves the game for everybody.

## What's new since the original
+ Network play for up to four players
+ An Android version with touch controls
+ Saved games
+ Six languages: English, French, German, Italian, Polish and Spanish
+ Background music that Aaron wrote, but that was never switched on
+ Smarter helpers, who listen to orders like "follow" and "hold your ground"
+ An arena, a sky, and mana that comes back by itself
+ Sharp graphics up to 1920x1080, and better support for game pads

There's a [longer list](docs/CHANGES.md), with the technical changes too.

## Get involved

Come and talk to us on [Matrix](https://matrix.to/#/#soulfu:matrix.org), and tell us about bugs and ideas in the [issues](https://github.com/soulfu-dev/soulfu/issues). Programmers, artists, level designers, translators and testers are all welcome:

+ [How to contribute](CONTRIBUTING.md), with ideas for what to do
+ [Building the game](docs/BUILDING.md)
+ [Wiki](https://github.com/soulfu-dev/soulfu/wiki), about how the game works inside

## Credits

SoulFu was made by **Aaron Bishop**: programming, art, animation, music, sounds and voices. The full credits are in the [original manual](Manual.htm). Xmeadow, Poobah, Xuln, MiR, bravebebe, MiyanoOsu, Sky and others have added to it since.
