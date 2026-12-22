# SLC - SoulFu LANguage Converter

Turns the language files in [`../language`](../language/README.md) into the `.LAN`
files the game reads, and writes their phrase numbers for the scripts.

The language files are UTF-8, one `KEY = text` phrase per line. `ENGLISH.txt` is the
master list of keys: a key's phrase number is its position in that file. A
translation uses the same keys; any key it leaves out gets the English phrase. slc
maps the text onto the game font's character codes (accented capitals lose their
accent, since the font has none) and fails on a character the font can't show, on
keys that are duplicated or not in the master file, and on phrases longer than a
`KEY[n]` limit of the master file.

## Building

The CMake build of the repository builds `slc` (`build/<preset>/tools/slc`) and runs
it from `cmake/PackData.cmake`. On its own:

```bash
make
```

## Usage

```
slc --to-lan ENGLISH.txt -o ENGLISH.LAN
slc --to-lan FRENCH.txt --base ENGLISH.txt -o FRENCH.LAN
slc --defines ENGLISH.txt -o LANGDEFS.TXT
slc --to-txt FRENCH.LAN -o FRENCH.dump
slc --book books/FRENCH/GUIDE.txt --language FRENCH --fonts books/FONTS.txt -o B1GUIDE.DAT
```

- `--to-lan <file>` converts a language file; `--base <file>` names the master file
  when converting a translation.
- `--defines <file>` writes `#define LANG_<KEY> <number>` for every key of the master
  file (not `UNUSED_<n>` ones); the build appends them to `DEFINE.TXT`.
- `--to-txt <file>` dumps a `.LAN` file, one phrase per line, in font codes.
- `--book <file>` converts a book's pages into the game's book file (375 bytes a page);
  `--language` and `--fonts` say which letters of `FONTS.txt` it may use. The format
  is described in [language/README.md](../language/README.md#books).
- `-o <file>` names the output file.

The `.LAN` format is described in [lan-format.txt](lan-format.txt).

## License

This project is provided as-is. Refer to the original SoulFu game for more information about language files.
