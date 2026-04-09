# SoulFu Script Compiler

A compiler for SoulFu game scripts, written in C. This tool processes script files and generates executable bytecode for the SoulFu game engine.

## Features

- Compiles SoulFu script files (.sfs) into runnable bytecode
- Handles preprocessing, tokenization, and opcode generation
- Supports function definitions, variables, and control structures
- Includes buffer management utilities for file I/O

## Building

The project uses a Makefile for building:

```bash
make
```

This will compile the executable `soulfu_compiler` (or similar, depending on your Makefile configuration).

To clean up build artifacts:

```bash
make clean
```

## Usage

Basic usage:

```bash
./soulfu_compiler [options] input_file
```

The compiler reads a script file, processes it, and outputs compiled bytecode.

### Command-line Options

- `-h` or `--help`: Display help information
- `-o <output>`: Specify output filename
- (Add more options based on your main.c implementation)

## Project Structure

- `main.c` - Command-line interface and main program logic
- `soulfu_script.c` / `soulfu_script.h` - Core compiler implementation
- `buffer.c` / `buffer.h` - Buffer management utilities for file operations
- `Makefile` - Build configuration

## Dependencies

- Standard C library
- (List any external dependencies if present)

## License

This project is part of the SoulFu game ecosystem. Please refer to the original SoulFu project for licensing information.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Submit a pull request

## Acknowledgments

- Based on the original SoulFu game by Karon
- Thanks to all contributors and the open-source community
