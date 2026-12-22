//    SoulFu - 3D Rogue-like dungeon crawler
//    Copyright (C) 2007 Aaron Bishop
//
//    This program is free software: you can redistribute it and/or modify
//    it under the terms of the GNU General Public License as published by
//    the Free Software Foundation, either version 3 of the License, or
//    (at your option) any later version.
//
//    This program is distributed in the hope that it will be useful,
//    but WITHOUT ANY WARRANTY; without even the implied warranty of
//    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//    GNU General Public License for more details.
//
//    You should have received a copy of the GNU General Public License
//    along with this program.  If not, see <http://www.gnu.org/licenses/>.

// The SoulFu script compiler, shared by ssc and the game.
//
// Compiling a set of scripts:
//   1. src_set_host() with the callbacks below.
//   2. src_define_setup() with the contents of DEFINE.TXT.
//   3. src_headerize() every SRC file, and make each header available through
//      host.find_run under the script's name.
//   4. src_compilerize() every SRC file, and replace each header with the
//      compiled RUN data (host.find_run must return the newest data).
//
// The compiler keeps its state in globals and is not reentrant.

#ifndef SOULFU_SRC_COMPILER_H
#define SOULFU_SRC_COMPILER_H

#include "src_format.h"

struct src_host
{
    // Receives one log line, without a trailing newline. Errors start with "ERROR".
    void (*log)(const char* line);

    // Returns the RUN data (a header or a compiled file) of the script with the given
    // name (8 characters at most, no extension) and stores its size, or returns NULL.
    unsigned char* (*find_run)(const char* name, unsigned int* size);
};

void src_set_host(const struct src_host* host);

// Reads the global #define's and #property's from the text of DEFINE.TXT.
signed char src_define_setup(const unsigned char* define_text, unsigned int define_size);

// The two compile passes for one SRC file. filename is the script's name without
// extension. On success they return TRUE and point run_data/run_size at the result,
// which stays valid until the next headerize or compilerize call.
signed char src_headerize(const unsigned char* src_text, unsigned int src_size, char* filename,
                          const unsigned char** run_data, unsigned int* run_size);
signed char src_compilerize(const unsigned char* src_text, unsigned int src_size, char* filename,
                            const unsigned char** run_data, unsigned int* run_size);

// Looks up "FILE.FUNCTION" or "FUNCTION" (in filename, then GENERIC) and returns the
// information selected by request (SRC_REQUEST_*), or NULL.
unsigned char* src_mega_find_function(unsigned char* functionstring, unsigned char* filename, unsigned char request);

// Text reader: lines end with 0 (the datafile's text files) or '\n'.
void src_text_open(const unsigned char* text, unsigned int size);
signed char src_text_next_line(void);
signed char src_read_token(unsigned char* buffer);

// Property table (the x of window.x), filled by src_define_setup.
extern char property_token[MAX_PROPERTY][8];
extern char property_type[MAX_PROPERTY];
extern unsigned short property_offset[MAX_PROPERTY];
extern int obj_num_property;
void obj_reset_property(void);
void obj_add_property(char* tag, char type, char* offset);
int obj_get_property(char* token);

// Set when the last compile or link step found an error.
extern signed char found_error;

#endif
