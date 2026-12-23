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
//
//    web:   http://www.aaronbishopgames.com
//    email: aaron@aaronbishopgames.com
// <ZZ> This file connects the game to the shared script compiler in script/ (see
//      script/src_compiler.h) and links compiled scripts:
//      src_load_defines            - Reads the global defines from DEFINE.TXT in the datafile
//      src_functionize_file        - Links a RUN file in the datafile
//      src_compilerize_file        - Compiles a SRC file in the datafile (DEVTOOL)
//      src_headerize_file          - Generates the header of a SRC file in the datafile (DEVTOOL)
//      src_stage_compile           - Wrapper for headerize, compilerize, and functionize

//-----------------------------------------------------------------------------------------------
#include "soulfu.h"

static void src_host_log(const char* line)
{
    log_message("%s", line);
}

//-----------------------------------------------------------------------------------------------
static unsigned char* src_host_find_run(const char* name, unsigned int* size)
{
    // <ZZ> Gives the compiler the RUN data of a script in the datafile...
    unsigned char* index = sdf_find_filetype((char*) name, SDF_FILE_IS_RUN);
    if(index == NULL) return NULL;
    *size = sdf_read_unsigned_int(index+4) & 0x00FFFFFF;
    return sdf_index_get_data(index);
}

//-----------------------------------------------------------------------------------------------
static int src_host_file_number(const char* name)
{
    // <ZZ> Gives the linker the number of a file in the datafile, for FILE:NAME.EXT strings...
    unsigned char* index = sdf_find_index((char*) name);
    if(index == NULL) return -1;
    return sdf_find_index_by_data(sdf_index_get_data(index));
}

//-----------------------------------------------------------------------------------------------
static int src_host_run_file_number(const unsigned char* run_data)
{
    return sdf_find_index_by_data((unsigned char*) run_data);
}

//-----------------------------------------------------------------------------------------------
signed char src_load_defines(void)
{
    // <ZZ> This function sets up the compiler with the global #define's and #property's of
    //      DEFINE.TXT.  It returns TRUE if it worked okay, or FALSE if not.
    static const struct src_host host = { src_host_log, src_host_find_run, src_host_file_number, src_host_run_file_number };
    unsigned char* index;

    src_set_host(&host);
    index = sdf_find_index("DEFINE.TXT");
    if(index == NULL)
    {
        log_message("ERROR:  DEFINE.TXT could not be found in the database");
        return FALSE;
    }
    return src_define_setup(sdf_index_get_data(index), sdf_read_unsigned_int(index+4) & 0x00FFFFFF);
}

//-----------------------------------------------------------------------------------------------
#ifdef DEVTOOL
static signed char src_store_run(unsigned char* filename, const unsigned char* run_data, unsigned int run_size)
{
    // <ZZ> This function puts a header or compiled RUN file into the datafile, replacing any
    //      RUN file of the same name.  It returns TRUE if it worked.
    unsigned char* index;
    unsigned char* newdata;
    int j;

    index = sdf_find_filetype(filename, SDF_FILE_IS_RUN);
    if(index == NULL && sdf_extra_files <= 0)
    {
        log_message("ERROR: %s : No room left to add file, program must be restarted", filename);
        return FALSE;
    }
    newdata = malloc(run_size);
    if(newdata == NULL)
    {
        log_message("ERROR: %s : Not enough memory for the RUN file", filename);
        return FALSE;
    }
    memcpy(newdata, run_data, run_size);
    if(index == NULL)
    {
        index = sdf_get_new_index();
    }
    else
    {
        free(sdf_index_get_data(index));
    }
    sdf_index_set_data(index, newdata, run_size);
    sdf_write_unsigned_int(index+4, run_size);
    *(index+4) = SDF_FILE_IS_RUN;
    repeat(j, 8) { *(index+8+j) = 0; }
    memcpy(index+8, filename, strlen(filename));
    return TRUE;
}

//-----------------------------------------------------------------------------------------------
static void src_delete_run(unsigned char* filename)
{
    // <ZZ> This function removes a RUN file from the datafile, after a failed compile.
    unsigned char* index = sdf_find_filetype(filename, SDF_FILE_IS_RUN);
    if(index != NULL)
    {
        unsigned char* data = sdf_index_get_data(index);
        sdf_index_set_data(index, NULL, 0);
        free(data);
        *(index+4) = SDF_FILE_IS_UNUSED;
    }
}

//-----------------------------------------------------------------------------------------------
signed char src_headerize_file(unsigned char* index, unsigned char* filename)
{
    // <ZZ> This function generates the header (the start of the RUN file) for a SRC file in
    //      the datafile.  Index is the SRC file's index.  Returns TRUE if it worked.
    const unsigned char* run_data;
    unsigned int run_size;

    if(src_headerize(sdf_index_get_data(index), sdf_read_unsigned_int(index+4) & 0x00FFFFFF,
                     (char*) filename, &run_data, &run_size))
    {
        return src_store_run(filename, run_data, run_size);
    }
    src_delete_run(filename);
    return FALSE;
}

//-----------------------------------------------------------------------------------------------
signed char src_compilerize_file(unsigned char* index, unsigned char* filename)
{
    // <ZZ> This function compiles a SRC file in the datafile, replacing its header with the
    //      compiled RUN file.  Index is the SRC file's index.  Returns TRUE if it worked.
    const unsigned char* run_data;
    unsigned int run_size;

    if(src_compilerize(sdf_index_get_data(index), sdf_read_unsigned_int(index+4) & 0x00FFFFFF,
                       (char*) filename, &run_data, &run_size))
    {
        return src_store_run(filename, run_data, run_size);
    }
    src_delete_run(filename);
    return FALSE;
}
#endif

//-----------------------------------------------------------------------------------------------
signed char src_functionize_file(unsigned char* index, char* filename)
{
    unsigned char* data;
    // <ZZ> This function links a RUN file in the datafile with the shared linker.  If it finds
    //      an error, the file is deleted...  Returns FALSE if it had trouble, TRUE if not.
    #ifdef DEVTOOL
        log_message("INFO:     Functionizing %s.RUN", filename);
    #endif
    if(src_functionize(sdf_index_get_data(index), sdf_read_unsigned_int(index+4) & 0x00FFFFFF, filename, NULL))
    {
        return TRUE;
    }
    data = sdf_index_get_data(index);
    sdf_index_set_data(index, NULL, 0);
    free(data);
    *(index+4) = SDF_FILE_IS_UNUSED;
    return FALSE;
}

//-----------------------------------------------------------------------------------------------
signed char compiler_error = FALSE;
signed char src_stage_compile(unsigned char stage, unsigned char mask)
{
    // <ZZ> This function performs one of the three compilation stages for every SRC file we've
    //      got.  If it hits any errors, it returns FALSE, otherwise it returns TRUE.
    //      mask tells us if we want to recompile all files (SDF_ALL) or only the ones
    //      that've been updated (SDF_FLAG_WAS_UPDATED).
    int i;
    unsigned char  filename[9];
    unsigned char  filetype;
    signed char    sofarsogood;
    unsigned char* index;


    // Go through each file in the index
    log_message("INFO:   Performing stage %d of compilation...", stage);
    sofarsogood = TRUE;
    repeat(i, sdf_num_files)
    {
        index = sdf_index + (i<<4);

        // Check the type of file to decompress, then hand off to a subroutine...
        if( *(index+4) & mask)
        {
            sdf_get_filename(i, filename, &filetype);
            if(stage == SRC_HEADERIZE && filetype == SDF_FILE_IS_SRC)
            {
                #ifdef DEVTOOL
                    sofarsogood = src_headerize_file(index, filename) & sofarsogood;
                #else
                    log_message("ERROR:  Tried to headerize (should only do in devtool)");
                #endif
            }
            if(stage == SRC_COMPILERIZE && filetype == SDF_FILE_IS_SRC)
            {
                #ifdef DEVTOOL
                    sofarsogood = src_compilerize_file(index, filename) & sofarsogood;
                #else
                    log_message("ERROR:  Tried to compilerize (should only do in devtool)");
                #endif
            }
            if(stage == SRC_FUNCTIONIZE && filetype == SDF_FILE_IS_RUN)
            {
                sofarsogood = src_functionize_file(index, filename) & sofarsogood;
            }
        }
    }
    if(sofarsogood == FALSE)
    {
        log_message("INFO:   Had trouble with at least one of the files...");
        compiler_error = TRUE;  // for displaying error message
    }
    else                     log_message("INFO:   Completed stage %d of compilation...", stage);
    return sofarsogood;
}

//-----------------------------------------------------------------------------------------------
signed char src_compile_archive(unsigned char stage)
{
  signed char retval = TRUE;

  if(SRC_FUNCTIONIZE == stage)
    while( !src_stage_compile(stage, SDF_ALL) );  // Keep linking until all of the errors go away...
#ifdef DEVTOOL
  else
    retval = src_stage_compile(stage, SDF_ALL);
#endif

  return retval;
};

#ifdef DEVTOOL
void fast_run_script(unsigned char *file_start, unsigned int fast_function, unsigned char *object_data)
{
#ifdef SRC_BACKTRACE
    sprintf(backtrace_stack[backtrace_level], "%s ", ff_map[fast_function >> 1]);
#endif
    current_object_data = object_data;
    current_object_item = 0;
    fast_run_offset = sdf_read_unsigned_short(file_start+fast_function);
    if(fast_run_offset != 0)
    {
        if(looking_for_fast_function) {fast_function_found = TRUE;}
        looking_for_fast_function = FALSE;
        run_script(file_start+fast_run_offset, file_start, 0, NULL, 0, NULL);
        if(current_object_data != object_data)
        {
            sprintf(DEBUG_STRING, "CURRENT_OBJECT WAS CORRUPTED!!!");
        }
    }
}
#else
// Function without corruption check
void fast_run_script(unsigned char *file_start, unsigned int fast_function, unsigned char *object_data)
{
#ifdef SRC_BACKTRACE
    sprintf(backtrace_stack[backtrace_level], "%s ", ff_map[fast_function >> 1]);
#endif
    current_object_data = object_data;
    current_object_item = 0;
    fast_run_offset = sdf_read_unsigned_short(file_start+fast_function);
    if(fast_run_offset != 0)
    {
        if(looking_for_fast_function) {fast_function_found = TRUE;}
        looking_for_fast_function = FALSE;
        run_script(file_start+fast_run_offset, file_start, 0, NULL, 0, NULL);
    }
}
#endif
