# SLC - SoulFu LANguage Converter

A command-line utility for converting between SoulFu language file formats (`.LAN` and `.TXT`).

## Overview

SoulFu is a role-playing game, and this tool helps convert its language files between the binary `.LAN` format and plain text `.TXT` format. The converter reads and writes files according to the SoulFu language file specification.

## Building

To compile the program, simply run:

```bash
make
```

This will generate an executable named `slc`.

To clean up the build:

```bash
make clean
```

## Usage

```
slc [options]
```

### Options

- `-h`                   Show help message
- `--to-txt <lan_file>`  Convert a `.LAN` file to `.TXT` format
- `--to-lan <txt_file>`  Convert a `.TXT` file to `.LAN` format
- `-o <file>`            Specify output file name (optional)

### Examples

1. Convert `english.lan` to text format:
   ```bash
   ./slc --to-txt english.lan
   ```
   This creates `english.lan.TXT` by default.

2. Convert `french.txt` to binary format with a custom output name:
   ```bash
   ./slc --to-lan french.txt -o french.lan
   ```

3. Show help:
   ```bash
   ./slc -h
   ```

## File Formats

- **.LAN files**: Binary format containing a header with line offsets followed by null-terminated strings
- **.TXT files**: Plain text format with each phrase on a new line

The converter handles the translation between these formats while preserving all text content.

## License

This project is provided as-is. Refer to the original SoulFu game for more information about language files.
