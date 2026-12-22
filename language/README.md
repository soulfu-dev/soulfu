# SoulFu languages

Each file here holds the phrases of one language, in UTF-8, one per line:

```
# A comment
MAIN_MENU = Main Menu
PLAYER = "Player "
BUY_10 = Buy \x07 ($10)
```

- Text with spaces at either end goes in double quotes.
- `\xNN` puts in a raw code of the game font (07 is the coin), `\\` a backslash.

The build (`cmake/PackData.cmake`) turns every file into a `.LAN` file for the game
with `slc`, and adds the keys to `DEFINE.TXT` as `LANG_<KEY>`, so scripts write
`StringLanguage(LANG_MAIN_MENU)`.

## The master file: ENGLISH.txt

`ENGLISH.txt` lists every key. A key's phrase number is its position in the file
(counting keys from 1), and the `.LAN` files store phrases by number. Some scripts
use a key as the start of a table, such as `LANG_MONSTER_GREAT_RAT + subtype` for the
four rats, and a few helpers still get phrase numbers, so:

- add new keys only at the end of the file;
- never remove, reorder or insert keys. An `UNUSED_<n>` key is a free slot that
  may be given a new name and phrase.

A key may set the most characters its phrase can have, for phrases drawn in a fixed
space such as a button or a column of labels: `SCREEN[8] = Screen :`. The build
fails when any language's phrase is longer.

## Translations

The other files use the keys of `ENGLISH.txt`, in any order. A key left out falls
back to the English phrase (`slc` reports how many), so a file only needs the
phrases that are translated. A key that `ENGLISH.txt` doesn't have is an error.

The game font (`datadir/=ASCII.PCX`) has ASCII, the Polish letters, the Latin-1
lowercase letters (à-ÿ), ¡, ¿ and ©. It has no accented capitals: `slc` writes those
without the accent (É as E), and the German Ä, Ö, Ü as Ae, Oe, Ue. ß becomes ss and
typographic quotes and dashes become plain ones. Any other character is an error.

Black window text (the speech bubble's quotes and tips, the fortune cookie) uses
`datadir/=BOOKTXT.PCX`: the book font, with book-style copies of the window font's
letters above 0x7F (the book font has picture tiles there). After adding letters to
`=ASCII.PCX`, rebuild it with `language/make_booktxt.py`.

Phrases drawn in a fixed space carry a limit in `ENGLISH.txt`, such as
`QUIT[16]` for the main menu buttons; `slc` fails on a translation that is longer.

## Adding a language

The game knows a language by its number: `LANGUAGE.SRC` registers each `.LAN` file
(`SystemSet(SYS_LANGUAGEFILE, <number>, 0, "FILE:<NAME>.LAN")`), and the main menu
(`WMAIN.SRC`) has a flag for each. Add a `<NAME>.txt` here, register it in both, and
add a flag picture.
