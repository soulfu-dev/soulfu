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
//      src_functionize             - Fill in all of the function jumps for a RUN file (helper)
//      src_compilerize_file        - Compiles a SRC file in the datafile (DEVTOOL)
//      src_headerize_file          - Generates the header of a SRC file in the datafile (DEVTOOL)
//      src_stage_compile           - Wrapper for headerize, compilerize, and functionize

//-----------------------------------------------------------------------------------------------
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
signed char src_load_defines(void)
{
    // <ZZ> This function sets up the compiler with the global #define's and #property's of
    //      DEFINE.TXT.  It returns TRUE if it worked okay, or FALSE if not.
    static const struct src_host host = { src_host_log, src_host_find_run };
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
    sdf_index_set_data(index, newdata);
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
        free(sdf_index_get_data(index));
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
signed char src_functionize(unsigned char* index, char* filename)
{
    // <ZZ> This function fills in the CallFunction addresses for a single file.  If it finds
    //      an error, the file is deleted...  This is the last stage of SRC compilation, sorta
    //      like a linker stage...  Returns FALSE if it had trouble, TRUE if not.
    unsigned char* datastart;
    unsigned char* data;
    unsigned char* lastdata;
    unsigned char* calladdress;
    unsigned char* addresslocation;
    unsigned short number_of_functions;
    unsigned short number_of_strings;
    unsigned char opcode;
    unsigned short offset;
    int i, j;
    unsigned char newfilename[9], newfiletype;


    // Log what we're doing
    #ifdef DEVTOOL
        log_message("INFO:     Functionizing %s.RUN", filename);
    #endif
    found_error = FALSE;


    // Figure out where our data is, and where it stops
    data = sdf_index_get_data(index);
    lastdata = data + (sdf_read_unsigned_int(index+4) & 0x00FFFFFF);
    datastart = data;


    // Skip over the header data for this RUN file...
    data+=MAX_FAST_FUNCTION<<1;  // Skip the fast function lookups...
    number_of_functions = sdf_read_unsigned_short(data);
    data+=2;
    number_of_strings = sdf_read_unsigned_short(data);
    data+=2;
    repeat(i, number_of_functions)
    {
        // Check the name to see if it's one of the fast functions...
        j = -1;
        if(strcmp(data+2, "SPAWN") == 0) j = FAST_FUNCTION_SPAWN;
        else if(strcmp(data+2, "REFRESH") == 0) j = FAST_FUNCTION_REFRESH;
        else if(strcmp(data+2, "EVENT") == 0) j = FAST_FUNCTION_EVENT;
        else if(strcmp(data+2, "AISCRIPT") == 0) j = FAST_FUNCTION_AISCRIPT;
        else if(strcmp(data+2, "BUTTONEVENT") == 0) j = FAST_FUNCTION_BUTTONEVENT;
        else if(strcmp(data+2, "GETNAME") == 0) j = FAST_FUNCTION_GETNAME;
        else if(strcmp(data+2, "UNPRESSED") == 0) j = FAST_FUNCTION_UNPRESSED;
        else if(strcmp(data+2, "FRAMEEVENT") == 0) j = FAST_FUNCTION_FRAMEEVENT;
        else if(strcmp(data+2, "MODELSETUP") == 0) j = FAST_FUNCTION_MODELSETUP;
        else if(strcmp(data+2, "DEFENSERATING") == 0) j = FAST_FUNCTION_DEFENSERATING;
        else if(strcmp(data+2, "SETUP") == 0) j = FAST_FUNCTION_SETUP;
        else if(strcmp(data+2, "DIRECTUSAGE") == 0) j = FAST_FUNCTION_DIRECTUSAGE;
        else if(strcmp(data+2, "ENCHANTUSAGE") == 0) j = FAST_FUNCTION_ENCHANTUSAGE;
// !!!BAD!!!
// !!!BAD!!!
// !!!BAD!!!  More fast functions go here...
// !!!BAD!!!
// !!!BAD!!!
// !!!BAD!!!
        if(j != -1)
        {
            // It is a fast function, so fill in the look up table with it's entry point...
            *(datastart+j) = *(data);
            *(datastart+j+1) = *(data+1);
        }
        // Go to the next entry
        data+=2;                // Skip the address
        data+=strlen(data)+1;   // Skip the name and 0
        data+=strlen(data)+1;   // Skip the return and any arguments and 0
    }
    repeat(i, number_of_strings)
    {
        // Check each string...
        offset = sdf_read_unsigned_short(data);
        if(data[2] == 'F' && data[3] == 'I' && data[4] == 'L' && data[5] == 'E' && data[6] == ':')
        {
            // It's a weird "FILE:BLAH.BLA" type of string
            {
                unsigned char* file_idx_ptr = (unsigned char*) sdf_find_index(data+2+5);
                if(file_idx_ptr)
                {
                    int file_num = sdf_find_index_by_data(sdf_index_get_data(file_idx_ptr));
                    #ifdef VERBOSE_COMPILE
                        log_message("INFO:     Found file %s as file_num %d", data+2+5, file_num);
                    #endif
                    sdf_write_unsigned_int(datastart+offset, (unsigned int) file_num);
                    // Change the push opcode from 229 (4-byte int) to 233 (file data ref)
                    if(offset > 0) *(datastart+offset-1) = 233;
                }
                else
                {
                    #ifdef VERBOSE_COMPILE
                        log_message("INFO:       File %s couldn't be found", data+2+5);
                    #endif
                    if(sdf_fix_filename(data+2+5, newfilename, &newfiletype))
                    {
                        if(newfiletype == SDF_FILE_IS_RUN)
                        {
                            // Probably in a spawn, so we don't need to kill the file...
                            #ifdef VERBOSE_COMPILE
                                log_message("INFO:     Writing a NULL value for RUN file");
                            #endif
                            sdf_write_unsigned_int(datastart+offset, 0);
                            if(offset > 0) *(datastart+offset-1) = 233;
                        }
                    else
                    {
                        log_message("ERROR:  %s :  File %s couldn't be found", filename, data+2+5);
                        found_error = TRUE;
                    }
                }
                else
                {
                    log_message("ERROR:  %s : File %s couldn't be found", filename, data+2+5);
                    found_error = TRUE;
                }
            }
            }  // Close file_idx_ptr block
        }
        else
        {
            // It's a normal "BLAH BLAH BLAH" type of string
            #ifdef VERBOSE_COMPILE
               log_message("INFO:     Found string %s at 0x%x", data+2, (data+2));
            #endif
            sdf_write_unsigned_int(datastart+offset, (unsigned int)((data+2) - datastart));
            // Change push opcode from 229 (4-byte int) to 232 (file-relative pointer)
            if(offset > 0) *(datastart+offset-1) = 232;
        }


        // Go to the next entry
        data+=2;                // Skip the address
        data+=strlen(data)+1;   // Skip the name and 0
    }


    // Now we're at the start of the opcodes...   Go through every opcode, looking for
    // OPCODE_CALLFUNCTION, and stick in the correct address...
    while(data < lastdata && found_error == FALSE)
    {
        // Read the opcode
        opcode = *data;
        #ifdef VERBOSE_COMPILE
            log_message("INFO:       FUNC-OP:  0x%02x  at  0x%04x", opcode, data-datastart);
        #endif
        data++;
        if(opcode == OPCODE_CALLFUNCTION)
        {
            // Make sure there's still data left to read, before reading the extension...
            if(data < lastdata-19)
            {
                // Check for errors in the extension...
                addresslocation = data;


                // Spit out debug info...
                #ifdef VERBOSE_COMPILE
                    log_message("INFO:       Function %s at 0x%04x", data+16, data-datastart+16);
                    log_message("INFO:         Address at: 0x%04x", data-datastart);
                    log_message("INFO:         Return at: 0x%04x", data-datastart+4);
                    log_message("INFO:         Arguments at: 0x%04x", data-datastart+8);
                    log_message("INFO:         File Start at: 0x%04x", data-datastart+12);
                #endif


                // Skip the call address, return address, argument address, and filestart address...
                // Data should now be at the function name
                data+=16;


                // Get target file start for offset calculations
                {
                unsigned char* target_file_start = src_mega_find_function(data, filename, SRC_REQUEST_FILESTART);

                // Fill in the call address (offset from target file start)
                calladdress = src_mega_find_function(data, filename, SRC_REQUEST_OFFSET);
                sdf_write_unsigned_int(addresslocation, calladdress ? (unsigned int)(calladdress - target_file_start) : 0);


                // Error check...
                if(calladdress == NULL)
                {
                    #ifdef VERBOSE_COMPILE
                        log_message("INFO:       Couldn't find function %s", data);
                    #endif
                    // Don't destroy file, because a null address should just be ignored...
                }



                // Fill in the argument address...   +1 to ignore return value...
                calladdress = src_mega_find_function(data, filename, SRC_REQUEST_ARGUMENTS)+1;
                sdf_write_unsigned_int(addresslocation+8, target_file_start ? (unsigned int)(calladdress - target_file_start) : 0);


                // Fill in the filestart address (store file number instead of pointer)
                if(target_file_start) {
                    sdf_write_unsigned_int(addresslocation+12, (unsigned int) sdf_find_index_by_data(target_file_start));
                } else {
                    sdf_write_unsigned_int(addresslocation+12, 65535);
                }


                // Skip the function name and the trailing zero
                data+=strlen(data)+1;


                // Fill in the return address...
                sdf_write_unsigned_int(addresslocation+4, (unsigned int)(data - datastart));
                }  // Close the target_file_start block
            }
            else
            {
                log_message("ERROR:  Ran out of data while parsing %s.RUN", filename);
                found_error = TRUE;
            }
        }
        else
        {
            // Skip over the extensions of the boring non-function opcodes...
            if(opcode == OPCODE_JUMP || opcode == OPCODE_IFFALSEJUMP) data+=2;
            if((opcode & 224) == 160) data+=1;              // integer.property...
            if((opcode & 224) == 224)
            {
                // Extended information...
                if(opcode == 227) data++;                   // 1 byte integer
                if(opcode == 228) data+=2;                  // 2 byte integer
                if(opcode == 229) data+=4;                  // 4 byte integer
                if(opcode == 230) data+=4;                  // 4 byte float
                if(opcode == 232) data+=4;                  // 4 byte file-relative pointer
                if(opcode == 233) data+=4;                  // 4 byte file data ref
            }
        }
        i++;
    }


    // Delete the RUN file if there are any linking errors...
    if(found_error)
    {
        log_message("FOUND:    Found error functionizing %s.RUN", filename);
        free(datastart);
        *(index+4) = SDF_FILE_IS_UNUSED;
        return FALSE;
    }
    return TRUE;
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
                sofarsogood = src_functionize(index, filename) & sofarsogood;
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
