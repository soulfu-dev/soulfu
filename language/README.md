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
letters (à-ÿ and the accented capitals), ß, ¡, ¿ and ©. Æ and Œ are written AE and
OE, and typographic quotes and dashes become plain ones. Any other character is an
error. The accented capitals and ß are made by `language/make_fonts.py` from the
plain capitals and the lowercase accents; to add one, add it to its `CAPITALS` table
and to `font_chars` in `slc/main.c`.

Black window text (the speech bubble's quotes and tips, the fortune cookie) uses
`datadir/=BOOKTXT.PCX`: the book font, with book-style copies of the window font's
letters above 0x7F (the book font has picture tiles there). After adding letters to
`=ASCII.PCX`, rebuild it with `language/make_fonts.py`.

Phrases drawn in a fixed space carry a limit in `ENGLISH.txt`, such as
`QUIT[16]` for the main menu buttons; `slc` fails on a translation that is longer.

## Books

The books the player reads (`IBOOK.SRC` opens them) are in `books/<LANGUAGE>/`, one
file per book, each a series of fixed pages of 15 lines of 25 cells:

```
Anything before the first page is a comment.
=== page 1
 A World of Adventure!
⠃⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠄⠅
    The first and most
```

- A line starting with `===` starts a page; the rest of that line is ignored.
- Shorter lines and pages are padded with spaces.
- The book font's frame pieces are written as `┌ ▔ ┐ ├ ─ ┤ ▏ ┆ ▕ └ ▁ ┘`.
- Any other font code is a braille character: U+2800 plus the code, so ⠃ is code 03
  (the start of a rule) and the pictures in `BEAST.txt` are rows of braille. Copy
  those from `books/ENGLISH/` when translating.

The build turns `books/ENGLISH/<NAME>.txt` into `BK<NAME>.DAT` and a translation
into `B<language number><NAME>.DAT`, such as `B1GUIDE.DAT` for French; the game
opens the translation when there is one. A translation keeps the English page count
(the pages face each other in pairs), and only the books the game hands out need one:
GUIDE, MAGIC1, BEAST, ARMS and ROGUE.

`ROGUE.txt` is the dungeon game of "Ye Olde Book of Rogue". `WBOOK.SRC` draws the game
over its pages and keeps its state in them, so a translation keeps every text in its
place and copies the map and monster pages (6 and 7) unchanged. The game's messages
and names are on pages 8 to 11, one per line, where `*` is a monster's name and `#` a
number; a monster's name fits in 7 cells.

The book font (`datadir/=BOOKFNT.PCX`) has ASCII and picture tiles, but no room for
every language's letters. `books/FONTS.txt` lists, for each language, its number and
the letters its books use; `language/make_fonts.py` builds `=BOOK<number>.PCX`, a copy
of the book font with those letters in free codes, and the game draws that language's
books with it. A letter that is not listed may still be written if it has a plain
form (a capital without its accent, É as E); anything else is an error. After
changing `FONTS.txt`, run `make_fonts.py` and commit the pictures it writes.

## Adding a language

The game knows a language by its number: `LANGUAGE.SRC` registers each `.LAN` file
(`SystemSet(SYS_LANGUAGEFILE, <number>, 0, "FILE:<NAME>.LAN")`), and the main menu
(`WMAIN.SRC`) has a flag for each. Add a `<NAME>.txt` here, register it in both, and
add a flag picture. Its books, if any, need a line in `books/FONTS.txt`.
