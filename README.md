# SoulFu Script Compiler

A compiler for SoulFu game scripts, written in C. This tool processes script files and generates executable bytecode for the SoulFu game engine.

## Features

- Compiles SoulFu script files (.SRC) into runnable bytecode (.RUN)
- Handles preprocessing, tokenization, and opcode generation
- Supports function definitions, variables, and control structures
- Includes buffer management utilities for file I/O

## Building

The project uses a Makefile for building:

```bash
make
```

This will compile the executable `ssc`.

To clean up build artifacts:

```bash
make clean
```

## Usage

Basic usage:

```bash
./ssc [options] input_file
```

The compiler reads a script file, processes it, and outputs compiled bytecode.

### Command-line Options

- `-h` or `--help`: Display help information
- `-o <output>`: Specify output filename
- (Add more options based on your main.c implementation)

## License

This project is part of the SoulFu game ecosystem. Please refer to the original SoulFu project for licensing information.
