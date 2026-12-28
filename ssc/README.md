# SoulFu Script Compiler

A compiler for SoulFu game scripts, written in C. This tool processes script files and generates executable bytecode for the SoulFu game engine.

## Features

- Compiles SoulFu script files (.SRC) into runnable bytecode (.RUN)
- Handles preprocessing, tokenization, and opcode generation
- Supports function definitions, variables, and control structures
- Checks that the compiled scripts link: fails on calls to missing functions and on
  `FILE:` strings naming files that don't exist

The compiler itself is the library in [`../script`](../script/src_compiler.h), which the
game also uses for its in-game recompile; `main.c` is the command-line front end.

## Building

The CMake build of the repository builds `ssc` (`build/<preset>/tools/ssc`) along with
the game. On its own, the Makefile still works:

```bash
make
```

This will compile the executable `ssc`.

To clean up build artifacts:

```bash
make clean
```

## Usage

The SoulFu Script Compiler processes all `.SRC` files in a specified input directory and generates corresponding `.RUN` files in an output directory.

### Basic Syntax

```bash
./ssc [options]
```

### Command-line Options

- `-h`           Display help information and exit
- `-c`           Compile (required to perform compilation)
- `-f`           Force recompilation of all scripts (use with `-c`)
- `-i <path>`    Specify input directory path (default: "sfd")
- `-o <path>`    Specify output directory path (default: same as input path)

### Examples

Display help:
```bash
./ssc -h
```

Compile all `.SRC` files in the default input directory ("sfd") and output to the same directory:
```bash
./ssc -c
```

Compile all `.SRC` files in a custom input directory and output to a different directory:
```bash
./ssc -c -i my_scripts -o compiled_output
```

Force recompilation of all `.SRC` files even if their `.RUN` files appear up to date:
```bash
./ssc -c -f -i my_scripts -o compiled_output
```

On a full rebuild, the compiler processes all `.SRC` files found in the input directory. It performs three passes:
1. Headerization (preprocessing)
2. Compilerization (full compilation); the `.RUN` files are written after this pass
3. A link check, on copies in memory: the same linking the game does when it loads the
   scripts. It looks for the files that `FILE:` strings name in the input directory,
   taking `NAME.RGB` from `NAME.JPG` or `NAME.PCX`, `NAME.RAW` from `NAME.OGG` and
   `NAME.RDY` from `NAME.DDD`, as the game decompresses them. The input directory must
   therefore hold the whole data set, including the `.LAN` language files.

Note: Compilation is skipped (only the link check runs) when every `.RUN` file exists,
is non-empty and is newer than `DEFINE.TXT`, every `.SRC` file and the `ssc` executable.
Otherwise, all scripts are recompiled. Use `-c -f` to force a rebuild.

Any error in any pass gives exit code 4, after reporting every error found.

## License

This project is part of the SoulFu game ecosystem. Please refer to the original SoulFu project for licensing information.
