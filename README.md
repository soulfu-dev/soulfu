# SoulFu Data Packer/Unpacker

A command-line utility for packing and unpacking SoulFu game data files (`.sdf` format).

## Overview

This tool allows you to:
- **Pack** a directory of game assets into a single `.sdf` data file
- **Unpack** an existing `.sdf` file back into individual files
- Handle various file types used by the SoulFu game with proper obfuscation

## Building

To compile the program, simply run:

```bash
make
```

This will generate the executable `sdfpacker` (or similar, depending on your Makefile configuration).

## Usage

```
sdfpacker [options]
```

### Options

| Option | Description |
|--------|-------------|
| `-h`   | Display help information |
| `-p`   | Pack a directory into an SDF file |
| `-u`   | Unpack an SDF file to a directory |
| `-i <path>` | Specify input path (directory for packing, SDF file for unpacking) |
| `-o <path>` | Specify output path (SDF file for packing, directory for unpacking) |
| `-n`   | Convert `\0` to LF and vice versa for text/SRC files (line ending conversion) |

### Default Paths

- When packing (`-p`): Input defaults to `sfd/`, output defaults to `datafile.sdf`
- When unpacking (`-u`): Input defaults to `datafile.sdf`, output defaults to `sfd/`

### Examples

1. **Pack a directory into an SDF file:**
   ```bash
   sdfpacker -p -i my_assets/ -o game.sdf
   ```

2. **Unpack an SDF file:**
   ```bash
   sdfpacker -u -i game.sdf -o extracted/
   ```

3. **Pack with line ending conversion for text files:**
   ```bash
   sdfpacker -p -n -i assets/ -o data.sdf
   ```

## Supported File Types

The tool recognizes the following file extensions:

| Extension | Type | Description |
|-----------|------|-------------|
| TXT       | Text files | Game text data |
| JPG       | JPEG images | Image assets |
| OGG       | OGG audio | Sound files |
| RGB       | RGB images | Color data |
| RAW       | Raw data | Binary data |
| SRF       | Surface files | Graphics surfaces |
| MUS       | Music files | Music data |
| DAT       | Data files | General game data |
| SRC       | Source files | Script files |
| RUN       | Run files | Executable data |
| PCX       | PCX images | Legacy image format |
| LAN       | Language files | Localization data |
| DDD       | 3D data files | 3D model data |
| RDY       | Ready files | Prepared data |
| TIL       | Tile files | Tilemap data |

## File Format Details

The `.sdf` format consists of:
1. **Header** (64 bytes): Contains magic strings and file count
2. **Index entries** (16 bytes each): Obfuscated metadata for each file
3. **File data**: Obfuscated content of all packed files

### Obfuscation

The tool applies different obfuscation constants to different parts of the data:
- Position/size data: `OBFUSCATEA` (97)
- Type information: `OBFUSCATEB` (11)
- Filename: `OBFUSCATEC` (53)
- File content: `OBFUSCATED` (37)

## Error Codes

The program returns the following exit codes:

| Code | Constant | Description |
|------|----------|-------------|
| 0    | `EC_NONE` | Success |
| 1    | `EC_NOACTION` | No action specified |
| 2    | `EC_NOFILE` | Input file not found |
| 3    | `EC_NODIR` | Input directory not found |
| 4    | `EC_BADARGS` | Invalid command-line arguments |
| 5    | `EC_BADMAGIC` | Invalid SDF magic string |
| 6    | `EC_DIREXISTS` | Output directory already exists |

## Notes

- The tool creates the output directory when unpacking (fails if it already exists)
- Line ending conversion (`-n` flag) only affects `TXT` and `SRC` file types
- File names in the index are limited to 8 characters (plus 3-character extension)
- All numeric values in the index are stored in big-endian format

## License

This tool is part of the SoulFu game project. See the game's documentation for licensing information.
