// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const SDF_HEADER_SIZE: i32 = 64; // Size of the datafile.sdf header
pub const SDF_EXTRA_INDEX: i32 = 32768; // Allow up to (##/16) files to be sdf_add_file()'d to the index
pub const SDF_ALL: u8 = 255; // For decompressing all files...
pub const SDF_FLAG_WAS_UPDATED: u8 = 128; // Upper 4 bits...
pub const SDF_FLAG_NO_UPDATE: u8 = 64; // Upper 4 bits...
pub const SDF_FILETYPE_COUNT: i32 = 16; // The number of defined extensions
pub const SDF_FILE_IS_UNUSED: u8 = 0; // Lower 4 bits...  File was deleted (don't save index to disk)
pub const SDF_FILE_IS_TXT: u8 = 1; // Lower 4 bits...  File is a text or random naming file
pub const SDF_FILE_IS_JPG: u8 = 2; // Lower 4 bits...  File is a JPEG texture
pub const SDF_FILE_IS_OGG: u8 = 3; // Lower 4 bits...  File is an Ogg Vorbis sound
pub const SDF_FILE_IS_RGB: u8 = 4; // Lower 4 bits...  File is a decompressed texture (don't save)
pub const SDF_FILE_IS_RAW: u8 = 5; // Lower 4 bits...  File is a decompressed sound (don't save)
pub const SDF_FILE_IS_SRF: u8 = 6; // Lower 4 bits...  File is a Supercool Room Format File
pub const SDF_FILE_IS_MUS: i32 = 7; // Lower 4 bits...  File is a Music file (my format)
pub const SDF_FILE_IS_DAT: u8 = 8; // Lower 4 bits...  File is a Data file (raw data)
pub const SDF_FILE_IS_SRC: u8 = 9; // Lower 4 bits...  File is a script source file
pub const SDF_FILE_IS_RUN: u8 = 10; // Lower 4 bits...  File is a compiled script file
pub const SDF_FILE_IS_PCX: u8 = 11; // Lower 4 bits...  File is a PCX texture
pub const SDF_FILE_IS_LAN: u8 = 12; // Lower 4 bits...  File is a Language text file
pub const SDF_FILE_IS_DDD: u8 = 13; // Lower 4 bits...  File is a 3D model file
pub const SDF_FILE_IS_RDY: u8 = 14; // Lower 4 bits...  File is a 3D model file, ready for use
pub const SDF_MAX_FILES: i32 = 4096 + SDF_EXTRA_INDEX / 16;
pub const TEXT_SIZE: i32 = 131072;
pub const OBFUSCATEA: u8 = 97;
pub const OBFUSCATEB: u8 = 11;
pub const OBFUSCATEC: u8 = 53;
pub const OBFUSCATED: u8 = 37;

pub struct DatafileState {
    pub sdf_index: Ptr,
    /// A pointer to the current read position for sdf_open
    pub sdf_read_file: Ptr,
    /// FALSE until sdf_read_line has been called...
    pub sdf_read_first_line: i32,
    /// The current line number
    pub sdf_read_line_number: i32,
    /// The number of bytes left to read
    pub sdf_read_remaining: i32,
    /// Did we load the datafile yet?
    pub sdf_is_loaded: i32,
    /// The number of files in the datafile after it has been loaded
    pub sdf_num_files: i32,
    /// The number of files we can still add
    pub sdf_extra_files: i32,
    /// Has the datafile been decompressed?
    pub sdf_can_save: i32,
    pub sdf_dev_size: [i32; 16],
    pub sdf_should_save: [u8; 16],
    /// Do any files need decompressing?
    pub update_performed: bool,
    /// For updating files in the datafile...
    pub update_active: bool,
}

impl Default for DatafileState {
    fn default() -> Self {
        Self {
            sdf_index: NULL,
            sdf_read_file: NULL,
            sdf_read_first_line: 0,
            sdf_read_line_number: 0,
            sdf_read_remaining: 0,
            sdf_is_loaded: 0,
            sdf_num_files: 0,
            sdf_extra_files: 0,
            sdf_can_save: 0,
            sdf_dev_size: [0, TEXT_SIZE, 0, 0, 0, 0, 65536, 65536, 8192, TEXT_SIZE, 0, 0, 65536, 0, 2048000, 0],
            sdf_should_save: [0, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0],
            update_performed: false,
            update_active: false,
        }
    }
}

impl Game {
    /// Get file number from index pointer
    pub fn sdf_index_to_num(&self, index: Ptr) -> i32 {
        (index - self.datafile.sdf_index) as i32 >> 4
    }

    /// Get file data pointer from index pointer
    pub fn sdf_index_get_data(&self, index: Ptr) -> Ptr {
        let num = self.sdf_index_to_num(index);
        if (0..SDF_MAX_FILES).contains(&num) {
            return self.mem.u32(SDF_FILE_DATA_PTRS + num as u32 * 4);
        }
        NULL
    }

    /// Set file data pointer via index pointer
    pub fn sdf_index_set_data(&mut self, index: Ptr, data: Ptr) {
        let num = self.sdf_index_to_num(index);
        if (0..SDF_MAX_FILES).contains(&num) {
            self.mem.set_u32(SDF_FILE_DATA_PTRS + num as u32 * 4, data);
        }
    }

    /// Get/set by file number
    pub fn sdf_get_file_data(&self, num: i32) -> Ptr {
        if (0..SDF_MAX_FILES).contains(&num) {
            return self.mem.u32(SDF_FILE_DATA_PTRS + num as u32 * 4);
        }
        NULL
    }

    pub fn sdf_set_file_data(&mut self, num: i32, data: Ptr) {
        if (0..SDF_MAX_FILES).contains(&num) {
            self.mem.set_u32(SDF_FILE_DATA_PTRS + num as u32 * 4, data);
        }
    }

    /// This function reads an float value at the given memory location, assuming that
    /// the memory is stored in big endian format.  The function returns the value it
    /// read.
    pub fn sdf_read_float(&mut self, location: Ptr) -> f32 {
        let stack = self.mem.enter();
        let value = self.mem.alloca(4); // u32
                                        // !!!BAD!!!
                                        // !!!BAD!!!  This might not work...
                                        // !!!BAD!!!
        self.mem.set_u32(value, self.mem[location] as u32);
        self.mem.set_u32(value, self.mem.u32(value) << 8);
        self.mem.set_u32(value, self.mem.u32(value) | self.mem[location + 1] as u32);
        self.mem.set_u32(value, self.mem.u32(value) << 8);
        self.mem.set_u32(value, self.mem.u32(value) | self.mem[location + 2] as u32);
        self.mem.set_u32(value, self.mem.u32(value) << 8);
        self.mem.set_u32(value, self.mem.u32(value) | self.mem[location + 3] as u32);
        let result = self.mem.f32(value);
        self.mem.leave(stack);
        result
    }

    /// This function reads an unsigned integer at the given memory location, assuming that
    /// the memory is stored in big endian format.  The function returns the value it
    /// read.
    pub fn sdf_read_unsigned_int(&self, location: Ptr) -> u32 {
        let mut value = self.mem[location] as u32;
        value <<= 8;
        value |= self.mem[location + 1] as u32;
        value <<= 8;
        value |= self.mem[location + 2] as u32;
        value <<= 8;
        value |= self.mem[location + 3] as u32;
        value
    }

    /// This function writes an unsigned integer to the given memory location, assuming that
    /// the memory is stored in big endian format.
    pub fn sdf_write_unsigned_int(&mut self, location: Ptr, mut value: u32) {
        self.mem[location + 3] = value as u8;
        value >>= 8;
        self.mem[location + 2] = value as u8;
        value >>= 8;
        self.mem[location + 1] = value as u8;
        value >>= 8;
        self.mem[location] = value as u8;
    }

    /// This function reads an unsigned short at the given memory location, assuming that
    /// the memory is stored in big endian format.  The function returns the value it
    /// read.
    pub fn sdf_read_unsigned_short(&self, location: Ptr) -> u16 {
        let mut value = self.mem[location] as u16;
        value <<= 8;
        value |= self.mem[location + 1] as u16;
        value
    }

    /// This function writes an unsigned short to the given memory location, assuming that
    /// the memory is stored in big endian format.
    pub fn sdf_write_unsigned_short(&mut self, location: Ptr, mut value: u16) {
        self.mem[location + 1] = value as u8;
        value >>= 8;
        self.mem[location] = value as u8;
    }

    /// This function gets the filename and type of a file that has been loaded into datafile
    /// memory.  The function returns TRUE and fills in filename and filetype if it
    /// works, or it returns FALSE if it broke.  Index is the actual file number, starting
    /// from 0.  The filename buffer should be 9 characters long, while the filetype buffer
    /// should be a single character.  NULL can be passed to either filename or filetype
    /// if it isn't needed.
    pub fn sdf_get_filename(&mut self, num: i32, filename: Ptr) -> u8 {
        let mut filetype = Default::default();
        let index: Ptr;

        // make sure we have a non-empty archive
        if NULL == self.datafile.sdf_index {
            log!("ERROR:     sdf_get_filename() called with invalid archive");
            return filetype;
        }

        if num < self.datafile.sdf_num_files {
            index = self.datafile.sdf_index + ((num as u32) << 4);

            if filename != NULL {
                self.mem[filename] = self.mem[index + 8];
                self.mem[filename + 1] = self.mem[index + 9];
                self.mem[filename + 2] = self.mem[index + 10];
                self.mem[filename + 3] = self.mem[index + 11];
                self.mem[filename + 4] = self.mem[index + 12];
                self.mem[filename + 5] = self.mem[index + 13];
                self.mem[filename + 6] = self.mem[index + 14];
                self.mem[filename + 7] = self.mem[index + 15];
                self.mem[filename + 8] = 0;
            }
            filetype = self.mem[index + 4] & 15;

            return filetype;
        }
        filetype
    }

    /// This function tries to free() any memory taken up by the datafile.  It should be
    /// run automatically at program termination.
    pub fn sdf_unload(&mut self) {
        if NULL != self.datafile.sdf_index {
            // Go through each file in the index, and get rid of its memory
            for i in 0..self.datafile.sdf_num_files {
                let index = self.datafile.sdf_index + ((i as u32) << 4);

                let flags = self.mem[index + 4];
                if flags & 15 != SDF_FILE_IS_UNUSED {
                    let memory = self.mem.u32(SDF_FILE_DATA_PTRS + i as u32 * 4);
                    self.mem.set_u32(SDF_FILE_DATA_PTRS + i as u32 * 4, NULL);
                    self.mem.free(memory);
                }
            }

            // Now get rid of the index
            log!("INFO:     deallocation of the sdf archive file index");
            self.mem.free(self.datafile.sdf_index);
        }

        if self.datafile.sdf_is_loaded != 0 {
            log!("INFO:   DATAFILE.SDF unloaded correctly");
        }

        self.datafile.sdf_is_loaded = 0;
        self.datafile.sdf_can_save = 0;
    }

    /// This function clears a given flag for all of the files...  Flags may be or'd for
    /// multiple flags...
    pub fn sdf_flag_clear(&mut self, mut flag: u8) {
        // make sure we have a non-empty archive
        if NULL == self.datafile.sdf_index {
            log!("ERROR:     sdf_flag_clear() called with invalid archive");
            return;
        }

        // Go through each file in the index
        flag = !flag;
        for i in 0..self.datafile.sdf_num_files {
            let index = self.datafile.sdf_index + ((i as u32) << 4);

            self.mem[index + 4] &= flag;
        }
    }

    pub fn sdf_create(&mut self, num_files: u32) -> bool {
        let mut retval = false;

        // unload any previous sdf archive
        self.sdf_unload();

        if self.datafile.sdf_is_loaded == 0 {
            self.datafile.sdf_read_first_line = 0; // FALSE until sdf_read_line has been called...
            self.datafile.sdf_read_line_number = 0; // The current line number
            self.datafile.sdf_read_remaining = 0; // The number of bytes left to read
            self.datafile.sdf_num_files = num_files as i32; // The number of files in the datafile after it has been loaded
            self.datafile.sdf_extra_files = SDF_EXTRA_INDEX >> 4; // The number of files we can still add
            self.datafile.sdf_can_save = 0; // Has the datafile been decompressed?

            retval = true;
        }

        retval
    }

    pub fn sdf_allocate(&mut self) -> bool {
        // if there was a blank SDF before, create the index
        if NULL == self.datafile.sdf_index {
            // Get memory for the file index, 16 bytes per entry + some extra...
            log!("INFO:     first allocation of the sdf archive file index");
            self.datafile.sdf_index = self
                .mem
                .malloc(((self.datafile.sdf_num_files as u32) << 4) + ((self.datafile.sdf_extra_files as u32) << 4));
        }

        NULL != self.datafile.sdf_index
    }

    pub fn sdf_get_new_index(&mut self) -> Ptr {
        let mut retval: Ptr = NULL;

        // make sure that there is a valid index
        if self.sdf_allocate() {
            // return the last position
            retval = self.datafile.sdf_index + ((self.datafile.sdf_num_files as u32) << 4);

            // bump the counters
            self.datafile.sdf_num_files += 1;
            self.datafile.sdf_extra_files -= 1;
        }

        retval
    }

    /// This function attempts to add a file from disk to the memory resident copy of
    /// datafile.sdf, by creating an index for the new file and requesting memory for
    /// its contents.  This function doesn't reuse space from deleted files or realloc
    /// more index space, because that would be a hassle.  So...  Only SDF_EXTRA_INDEX/16
    /// files may be added to the index before closing the program.  The function returns
    /// FALSE if something blew up, or TRUE if the file was added correctly.  Note that
    /// the extension to the sdf_filename must be one of the valid types...  Also note that
    /// trying to replace an existing sdf_filename may cause it to be sdf_delete_file()'d.
    pub fn sdf_add_file(&mut self, sdf_filename: Ptr, mut input_filename: Ptr) -> bool {
        let stack = self.mem.enter();
        let filetype = self.mem.alloca(4); // u8
        let newfilename = self.mem.alloca(9); // [u8; 9]
        let temp = self.mem.alloca(256); // [u8; 256]
        let index: Ptr;

        if NULL == input_filename {
            input_filename = sdf_filename;
        }

        // Delete any existing files with the given name
        self.sdf_delete_file(sdf_filename);

        // Make sure we have room in the index for a new file
        let mut headersize: i32 = 0;
        let mut filesize: i32;
        let mut readchar: u8 = 0;
        let mut nextchar: i32;
        if self.datafile.sdf_extra_files > 0 {
            // Try to open the file on disk
            let openfile = self.fopen(input_filename, "rb");
            if openfile != NULL {
                // Convert the sdf_filename into the proper format
                if self.sdf_fix_filename(sdf_filename, newfilename, filetype) {
                    self.mem.set_str(temp, &self.mem.str(sdf_filename).to_string());

                    if self.mem[filetype] == SDF_FILE_IS_TXT
                        || self.mem[filetype] == SDF_FILE_IS_SRC
                        || self.mem[filetype] == SDF_FILE_IS_LAN
                    {
                        // 0D 0A pairs are turned into just 0, and a 0 is appended to the end...
                        filesize = 0;
                        if self.mem[filetype] == SDF_FILE_IS_LAN {
                            // 4 bytes linecount, 4 byte address 0
                            filesize = 8;
                            headersize += 2;
                        }
                        while {
                            nextchar = self.files.get(openfile);
                            nextchar
                        } != EOF
                        {
                            readchar = nextchar as u8;
                            if readchar != 0x0D {
                                filesize += 1;
                            } else {
                                if self.mem[filetype] == SDF_FILE_IS_LAN {
                                    filesize += 4;
                                    headersize += 1;
                                }
                            }
                        }
                        if readchar != 0x0A && readchar != 0x0D {
                            filesize += 1; // Extra byte for end 0
                        }
                    } else {
                        // Load the data exactly
                        self.files.seek(openfile, 0, SEEK_END);
                        filesize = self.files.tell(openfile);
                    }
                    // Go back to the start of the file...
                    self.files.seek(openfile, 0, SEEK_SET);

                    if filesize > 0 {
                        // Allocate memory for the new file
                        let mut allocsize = filesize;
                        if DEVTOOL {
                            // Allocate extra memory for certain file types, so we can edit 'em...
                            if filesize < self.datafile.sdf_dev_size[(self.mem[filetype] & 15) as usize] {
                                allocsize = self.datafile.sdf_dev_size[(self.mem[filetype] & 15) as usize];
                            }
                        }
                        let memory = self.mem.malloc(allocsize as u32);
                        if memory != NULL {
                            // Create a new index
                            index = self.sdf_get_new_index();

                            // Fill in the data
                            self.sdf_index_set_data(index, memory);
                            self.sdf_write_unsigned_int(index + 4, filesize as u32);
                            self.mem[index + 4] = self.mem[filetype] | SDF_FLAG_WAS_UPDATED;
                            for j in 0..8i32 {
                                self.mem[index + 8 + j as u32] = 0;
                            }
                            self.mem.copy(index + 8, newfilename, self.mem.strlen(newfilename) as u32);

                            // Clear out the data
                            self.mem.fill(memory, 0, allocsize as u32);

                            // Setup the header data for a language file...
                            if self.mem[filetype] == SDF_FILE_IS_LAN {
                                self.sdf_write_unsigned_int(memory, headersize as u32 - 1);
                                self.sdf_write_unsigned_int(memory + 4, (headersize as u32) << 2);
                            }

                            if self.mem[filetype] == SDF_FILE_IS_TXT
                                || self.mem[filetype] == SDF_FILE_IS_SRC
                                || self.mem[filetype] == SDF_FILE_IS_LAN
                            {
                                // Parse out 0D 0A pairs and put a 0 on the end
                                let mut line: i32 = 2;
                                let mut j: i32 = 0;
                                while {
                                    nextchar = self.files.get(openfile);
                                    nextchar
                                } != EOF
                                {
                                    readchar = nextchar as u8;
                                    if readchar != 0x0D {
                                        if readchar == 9 {
                                            readchar = b' ';
                                        }
                                        if readchar == 0x0A {
                                            readchar = 0;
                                            if self.mem[filetype] == SDF_FILE_IS_LAN && line < headersize {
                                                // Save the address of the new line...
                                                self.sdf_write_unsigned_int(
                                                    memory + ((line as u32) << 2),
                                                    ((headersize as u32) << 2) + j as u32 + 1,
                                                );
                                                line += 1;
                                            }
                                        }
                                        if j < filesize {
                                            self.mem[memory + ((headersize as u32) << 2) + j as u32] = readchar;
                                        }
                                        j += 1;
                                    }
                                }
                                if j < filesize {
                                    self.mem[memory + ((headersize as u32) << 2) + j as u32] = 0;
                                }
                                self.mem[memory + ((headersize as u32) << 2) + filesize as u32 - 1] = 0;
                            } else {
                                // Do a straight read...
                                self.fread(memory, 4, (filesize >> 2) as u32, openfile);
                                self.fread(memory + (filesize as u32 & 0xFFFFFFFC), 1, filesize as u32 & 3, openfile);
                            }

                            self.files.close(openfile);
                            log!("INFO:   Added {} to the datafile", self.mem.str(temp));
                            self.datafile.update_performed = true;
                            self.mem.leave(stack);
                            return true;
                        } else {
                            log!("ERROR:  Not enough memory to add file {}", self.mem.str(temp));
                        }
                    } else {
                        log!("ERROR:  Filesize for {} seems incorrect", self.mem.str(temp));
                    }
                } else {
                    log!("ERROR:  Incorrect sdf_filename or type couldn't be added");
                }
                self.files.close(openfile);
            }
        } else {
            log!("ERROR:  No room left to add file, program must be restarted");
        }
        self.mem.leave(stack);
        false
    }

    /// Makes a file on disk, then tries adding it in...
    pub fn sdf_new_file(&mut self, filename: Ptr) -> bool {
        let openfile = self.fopen(filename, "w");
        if openfile != NULL {
            self.files.write_str(openfile, "New File\n");
            self.files.close(openfile);
            return self.sdf_add_file(filename, NULL);
        }
        false
    }

    /// This function writes the memory copy of datafile.sdf to disk.  Files that have been
    /// marked for deletion in the index are skipped.  The function should return FALSE if
    /// there's a problem writing, or TRUE if it all worked.
    pub fn sdf_save(&mut self, filename: Ptr) -> bool {
        let stack = self.mem.enter();
        let temp = self.mem.alloca(32); // [u8; 32]

        if self.datafile.sdf_is_loaded != 0 && self.datafile.sdf_can_save != 0 {
            // Open the file for writing
            let openfile = self.fopen(filename, "wb");
            if openfile != NULL {
                // Figure out how many files there are to write
                let mut files_to_write: u32 = 0;
                for i in 0..self.datafile.sdf_num_files {
                    let read = self.datafile.sdf_index + ((i as u32) << 4);

                    // Should this file be saved?
                    let flags = self.mem[read + 4];
                    if self.datafile.sdf_should_save[(flags & 15) as usize] != 0 {
                        files_to_write += 1;
                    }
                }

                // Write the header
                self.files.write_str(openfile, "----------------");
                self.files.write_str(openfile, "SOULFU DATA FILE");
                self.mem.set_str(temp, &format!("{} FILES         ", files_to_write));
                for j in 0..16u32 {
                    self.files.put(self.mem[temp + j], openfile);
                }
                self.files.write_str(openfile, "----------------");

                // Write the index
                let mut offset: u32 = 0;
                for i in 0..self.datafile.sdf_num_files {
                    let read = self.datafile.sdf_index + ((i as u32) << 4);

                    // Should this file be saved?
                    let flags = self.mem[read + 4];
                    if self.datafile.sdf_should_save[(flags & 15) as usize] != 0 {
                        // Write the offset
                        self.files.put(((offset >> 24) as u8) + OBFUSCATEA, openfile);
                        self.files.put(((offset >> 16) as u8) + OBFUSCATEA, openfile);
                        self.files.put(((offset >> 8) as u8) + OBFUSCATEA, openfile);
                        self.files.put((offset as u8) + OBFUSCATEA, openfile);

                        // Write the flags
                        self.files.put(flags + OBFUSCATEB, openfile);

                        // Write the size
                        let size = self.sdf_read_unsigned_int(read + 4) & 0x00FFFFFF;
                        self.files.put(((size >> 16) as u8) + OBFUSCATEB, openfile);
                        self.files.put(((size >> 8) as u8) + OBFUSCATEB, openfile);
                        self.files.put((size as u8) + OBFUSCATEB, openfile);
                        offset += size;

                        // Write the filename
                        for j in 0..8u32 {
                            self.files.put(self.mem[read + j + 8] + OBFUSCATEC, openfile);
                        }
                    }
                }
                // End of the index...
                self.files.write_str(openfile, "----------------");

                // Write the filedata
                for i in 0..self.datafile.sdf_num_files {
                    let read = self.datafile.sdf_index + ((i as u32) << 4);

                    // Should this file be saved?
                    let flags = self.mem[read + 4];
                    if self.datafile.sdf_should_save[(flags & 15) as usize] != 0 {
                        // Get the size and memory location
                        {
                            let fdata = self.mem.u32(SDF_FILE_DATA_PTRS + i as u32 * 4);
                            let size = self.sdf_read_unsigned_int(read + 4) & 0x00FFFFFF;

                            for j in 0..size {
                                self.mem[fdata + j] += OBFUSCATED;
                            }

                            // Write the data
                            self.fwrite(fdata, 1, size, openfile);

                            for j in 0..size {
                                self.mem[fdata + j] -= OBFUSCATED;
                            }
                        }
                    }
                }

                // Close the file
                self.files.close(openfile);
                log!("INFO:   DATAFILE.SDF file saved");
                self.mem.leave(stack);
                return true;
            } else {
                log!("ERROR:  DATAFILE.SDF file could not be opened for saving");
            }
        } else {
            log!("ERROR:  DATAFILE.SDF can't save before loading/after decompression");
        }

        self.mem.leave(stack);
        false
    }

    /// This function writes a single file from memory to disk.  The function should return
    /// FALSE if there's a problem writing, or TRUE if it all worked.
    pub fn sdf_export_file(&mut self, filename: Ptr, mut filename_path: Ptr) -> bool {
        if NULL == filename_path {
            filename_path = filename;
        }

        // See if we can find the file
        let mut read = self.sdf_find_index(filename);
        let mut length: i32 = 0;
        if read != NULL {
            if DEVTOOL {
                // Export RDY files as DDD...
                length = self.mem.strlen(filename);
                if length > 4
                    && (self.mem[filename + (length as u32 - 3)] == b'R'
                        || self.mem[filename + (length as u32 - 3)] == b'r')
                    && (self.mem[filename + (length as u32 - 2)] == b'D'
                        || self.mem[filename + (length as u32 - 2)] == b'd')
                    && (self.mem[filename + (length as u32 - 1)] == b'Y'
                        || self.mem[filename + (length as u32 - 1)] == b'y')
                {
                    self.mem[filename + (length as u32 - 3)] = b'D';
                    self.mem[filename + (length as u32 - 2)] = b'D';
                    self.mem[filename + (length as u32 - 1)] = b'D';
                }
            }
            let openfile = self.fopen(filename_path, "wb");
            if openfile != NULL {
                // Get the size and data location
                let file_type = self.mem[read + 4] & 15;
                let mut size = self.sdf_read_unsigned_int(read + 4) & 0x00FFFFFF;
                read = self.sdf_index_get_data(read);

                // Export RDY files as DDD...
                if DEVTOOL && file_type == SDF_FILE_IS_RDY {
                    if DEVTOOL {
                        log!("INFO:   Exporting RDY file ({})", self.mem.str(filename));
                    }
                    // Put the name back to how we found it...
                    let start_data = read;
                    if length > 4 {
                        self.mem[filename + (length as u32 - 3)] = b'R';
                        self.mem[filename + (length as u32 - 2)] = b'D';
                        self.mem[filename + (length as u32 - 1)] = b'Y';
                    }
                    if DEVTOOL {
                        log!("INFO:   Restored filename ({})", self.mem.str(filename));
                    }

                    // Figure out the optimal number to use for scale...
                    let flags = self.mem.u16(read);
                    read += 2;
                    let num_detail_level = self.mem[read];
                    read += 1;
                    let num_base_model = self.mem[read];
                    read += 1;
                    let num_bone_frame = self.mem.u16(read);
                    read += 2;
                    let mut data_index_list = read + 256 + MAX_DDD_SHADOW_TEXTURE;
                    let data_index_list_start = data_index_list;
                    let mut max_distance: f32 = 1.0;
                    if DEVTOOL {
                        log!("INFO:   Starting detail levels");
                    }
                    for _i in 0..num_detail_level as u16 {
                        for _j in 0..num_base_model as u16 {
                            let mut data_temp = self.mem.u32(data_index_list);
                            data_index_list += 20;
                            let num_vertex = self.mem.u16(data_temp);
                            data_temp += 8;
                            if DEVTOOL {
                                log!("INFO:   Num vertex = {}", num_vertex);
                            }
                            for k in 0..num_vertex {
                                let mut x = self.mem.f32(data_temp);
                                data_temp += 4;
                                let mut y = self.mem.f32(data_temp);
                                data_temp += 4;
                                let mut z = self.mem.f32(data_temp);
                                data_temp += 4;
                                if DEVTOOL {
                                    log!("INFO:     Vertex {} at ({:.6}, {:.6}, {:.6})", k, x, y, z);
                                }
                                data_temp += 52;
                                x = x.abs();
                                y = y.abs();
                                z = z.abs();
                                if x > max_distance {
                                    max_distance = x;
                                }
                                if y > max_distance {
                                    max_distance = y;
                                }
                                if z > max_distance {
                                    max_distance = z;
                                }
                            }
                        }
                    }
                    if DEVTOOL {
                        log!("INFO:   Got vertex scale...  {:.6}", max_distance);
                    }
                    for _i in 0..num_bone_frame {
                        // Find out how many joints in the base model for this frame...
                        let mut data_temp = self.mem.u32(data_index_list);
                        let base_model = self.mem[data_temp + 2] as u16;
                        data_temp = self.mem.u32(data_index_list_start + base_model as u32 * 20);
                        data_temp += 4;
                        let num_joint = self.mem.u16(data_temp);
                        data_temp += 2;
                        let num_bone = self.mem.u16(data_temp);
                        data_temp = self.mem.u32(data_index_list);
                        data_index_list += 4;
                        data_temp += num_bone as u32 * 24 + 11;
                        for j in 0..num_joint {
                            let mut x = self.mem.f32(data_temp);
                            data_temp += 4;
                            let mut y = self.mem.f32(data_temp);
                            data_temp += 4;
                            let mut z = self.mem.f32(data_temp);
                            data_temp += 4;
                            if DEVTOOL {
                                log!("INFO:     Joint {} at ({:.6}, {:.6}, {:.6})", j, x, y, z);
                            }
                            x = x.abs();
                            y = y.abs();
                            z = z.abs();
                            if x > max_distance {
                                max_distance = x;
                            }
                            if y > max_distance {
                                max_distance = y;
                            }
                            if z > max_distance {
                                max_distance = z;
                            }
                        }
                        for j in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
                            let k = self.mem[data_temp] as u16;
                            data_temp += 1;
                            if DEVTOOL {
                                log!("INFO:     Shadow {} alpha = {}", j, k);
                            }
                            if k != 0 {
                                for k in 0..4u16 {
                                    let mut x = self.mem.f32(data_temp);
                                    data_temp += 4;
                                    let mut y = self.mem.f32(data_temp);
                                    data_temp += 4;
                                    if DEVTOOL {
                                        log!("INFO:     Shadow vertex {} at ({:.6}, {:.6})", k, x, y);
                                    }
                                    x = x.abs();
                                    y = y.abs();
                                    if x > max_distance {
                                        max_distance = x;
                                    }
                                    if y > max_distance {
                                        max_distance = y;
                                    }
                                }
                            }
                        }
                    }
                    if DEVTOOL {
                        log!("INFO:   Got joint/shadow scale...  {:.6}", max_distance);
                    }

                    // Now write the data...
                    let mut i = max_distance as i32 as u16;
                    i += 1;
                    if DEVTOOL {
                        log!("INFO:   Starting to spit DDD file...");
                    }
                    {
                        self.files.put((i >> 8) as u8, openfile);
                        self.files.put(i as u8, openfile);
                    }
                    max_distance = i as f32;
                    if DEVTOOL {
                        log!("INFO:     Final max distance = {:.6}", max_distance);
                    }
                    {
                        self.files.put((flags >> 8) as u8, openfile);
                        self.files.put(flags as u8, openfile);
                    }
                    if DEVTOOL {
                        log!("INFO:     Flags = {}", flags);
                    }
                    {
                        self.files.put(0, openfile);
                    }
                    if DEVTOOL {
                        log!("INFO:     Padding = {}", 0);
                    }
                    {
                        self.files.put(num_base_model, openfile);
                    }
                    if DEVTOOL {
                        log!("INFO:     Num_base_model = {}", num_base_model);
                    }
                    {
                        self.files.put((num_bone_frame >> 8) as u8, openfile);
                        self.files.put(num_bone_frame as u8, openfile);
                    }
                    if DEVTOOL {
                        log!("INFO:     Num_bone_frame = {}", num_bone_frame);
                    }
                    // Skip action list...
                    read += 256;
                    for i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
                        let j = self.mem[read] as u16;
                        read += 1;
                        {
                            self.files.put(j as u8, openfile);
                        }
                        if DEVTOOL {
                            log!("INFO:     Shadow texture {} = {}", i, j);
                        }
                    }
                    // Spit out the external linkage, if it's valid...
                    if flags & DDD_EXTERNAL_BONE_FRAMES != 0 {
                        if DEVTOOL {
                            log!("INFO:     External linkage is valid, so spitting filename...");
                        }
                        let link_file_name = self.render_get_set_external_linkage(start_data, NULL);
                        let mut j: u16 = 0;
                        for i in 0..8u16 {
                            if j == 0 {
                                {
                                    self.files.put(self.mem[link_file_name + i as u32], openfile);
                                }
                                if DEVTOOL {
                                    if self.mem[link_file_name + i as u32] != 0 {
                                        log!("INFO:       {}", self.mem[link_file_name + i as u32] as char);
                                    } else {
                                        log!("INFO:       0");
                                    }
                                }
                                if self.mem[link_file_name + i as u32] == 0 {
                                    j += 1;
                                }
                            } else {
                                {
                                    self.files.put(0, openfile);
                                }
                                if DEVTOOL {
                                    log!("INFO:       0");
                                }
                            }
                        }
                    }
                    if DEVTOOL {
                        log!("INFO:     Done with Action Export...");
                    }

                    // Jump to first base model of last detail level...
                    read += (DETAIL_LEVEL_MAX - 1) * num_base_model as u32 * 20;
                    data_index_list = read;
                    for _i in 0..num_base_model as u16 {
                        let mut data_temp = self.mem.u32(read);
                        read += 20;
                        let num_vertex = self.mem.u16(data_temp);
                        data_temp += 2;
                        let num_tex_vertex = self.mem.u16(data_temp);
                        data_temp += 2;
                        let num_joint = self.mem.u16(data_temp);
                        data_temp += 2;
                        let num_bone = self.mem.u16(data_temp);
                        data_temp += 2;
                        {
                            self.files.put((num_vertex >> 8) as u8, openfile);
                            self.files.put(num_vertex as u8, openfile);
                        }
                        {
                            self.files.put((num_tex_vertex >> 8) as u8, openfile);
                            self.files.put(num_tex_vertex as u8, openfile);
                        }
                        {
                            self.files.put((num_joint >> 8) as u8, openfile);
                            self.files.put(num_joint as u8, openfile);
                        }
                        {
                            self.files.put((num_bone >> 8) as u8, openfile);
                            self.files.put(num_bone as u8, openfile);
                        }
                        for _j in 0..num_vertex {
                            // Vertex coordinates
                            let x = self.mem.f32(data_temp) * DDD_SCALE_WEIGHT / max_distance;
                            data_temp += 4;
                            let y = self.mem.f32(data_temp) * DDD_SCALE_WEIGHT / max_distance;
                            data_temp += 4;
                            let z = self.mem.f32(data_temp) * DDD_SCALE_WEIGHT / max_distance;
                            data_temp += 4;
                            let mut k = x as i32 as i16 as u16;
                            {
                                self.files.put((k >> 8) as u8, openfile);
                                self.files.put(k as u8, openfile);
                            }
                            k = y as i32 as i16 as u16;
                            {
                                self.files.put((k >> 8) as u8, openfile);
                                self.files.put(k as u8, openfile);
                            }
                            k = z as i32 as i16 as u16;
                            {
                                self.files.put((k >> 8) as u8, openfile);
                                self.files.put(k as u8, openfile);
                            }
                            // Bone bindings and weighting
                            {
                                self.files.put(self.mem[data_temp], openfile);
                            }
                            data_temp += 1;
                            {
                                self.files.put(self.mem[data_temp], openfile);
                            }
                            data_temp += 1;
                            {
                                self.files.put(self.mem[data_temp], openfile);
                            }
                            data_temp += 1;
                            data_temp += 36; // Skip normal and scalar coordinates
                            data_temp += 13; // Skip padding
                        }
                        for _j in 0..num_tex_vertex {
                            let x = self.mem.f32(data_temp) * 256.0;
                            data_temp += 4;
                            let y = self.mem.f32(data_temp) * 256.0;
                            data_temp += 4;
                            let mut k = x as i32 as i16 as u16;
                            {
                                self.files.put((k >> 8) as u8, openfile);
                                self.files.put(k as u8, openfile);
                            }
                            k = y as i32 as i16 as u16;
                            {
                                self.files.put((k >> 8) as u8, openfile);
                                self.files.put(k as u8, openfile);
                            }
                        }
                        for _j in 0..MAX_DDD_TEXTURE {
                            if self.mem[data_temp] != 0 {
                                {
                                    self.files.put(self.mem[data_temp], openfile);
                                }
                                data_temp += 1;
                                {
                                    self.files.put(self.mem[data_temp], openfile);
                                }
                                data_temp += 1;
                                {
                                    self.files.put(self.mem[data_temp], openfile);
                                }
                                data_temp += 1;
                                let num_strips = self.mem.u16(data_temp);
                                data_temp += 2;
                                {
                                    self.files.put((num_strips >> 8) as u8, openfile);
                                    self.files.put(num_strips as u8, openfile);
                                }
                                for _k in 0..num_strips {
                                    data_temp += 2; // Skip number of points, assume 3...
                                    for _b in 0..3u16 {
                                        let vertex = self.mem.u16(data_temp);
                                        data_temp += 2;
                                        let tex_vertex = self.mem.u16(data_temp);
                                        data_temp += 2;
                                        {
                                            self.files.put((vertex >> 8) as u8, openfile);
                                            self.files.put(vertex as u8, openfile);
                                        }
                                        {
                                            self.files.put((tex_vertex >> 8) as u8, openfile);
                                            self.files.put(tex_vertex as u8, openfile);
                                        }
                                    }
                                }
                                // No fans in Devtool...
                                data_temp += 2;
                            } else {
                                {
                                    self.files.put(0, openfile);
                                }
                                data_temp += 1;
                            }
                        }
                        for _j in 0..num_joint {
                            let k = (self.mem.f32(data_temp) / JOINT_COLLISION_SCALE) as i32 as u16;
                            {
                                self.files.put(k as u8, openfile);
                            }
                            data_temp += 4;
                        }
                        for _j in 0..num_bone {
                            {
                                self.files.put(self.mem[data_temp], openfile);
                            }
                            data_temp += 1;
                            let k = self.mem.u16(data_temp);
                            data_temp += 2;
                            let b = self.mem.u16(data_temp);
                            data_temp += 2;
                            {
                                self.files.put((k >> 8) as u8, openfile);
                                self.files.put(k as u8, openfile);
                            }
                            {
                                self.files.put((b >> 8) as u8, openfile);
                                self.files.put(b as u8, openfile);
                            }
                            data_temp += 4; // Skip bone length
                        }
                    }

                    // Jump to first frame of animation
                    if flags & DDD_EXTERNAL_BONE_FRAMES == 0 {
                        let mut data_temp = self.mem.u32(read);
                        for _i in 0..num_bone_frame {
                            {
                                self.files.put(self.mem[data_temp], openfile);
                            }
                            data_temp += 1;
                            {
                                self.files.put(self.mem[data_temp], openfile);
                            }
                            data_temp += 1;
                            let base_model = self.mem[data_temp] as u16;
                            data_temp += 1;
                            {
                                self.files.put(base_model as u8, openfile);
                            }
                            let mut k = (self.mem.f32(data_temp) * 256.0) as i32 as i16 as u16;
                            data_temp += 4;
                            {
                                self.files.put((k >> 8) as u8, openfile);
                                self.files.put(k as u8, openfile);
                            }
                            k = (self.mem.f32(data_temp) * 256.0) as i32 as i16 as u16;
                            data_temp += 4;
                            {
                                self.files.put((k >> 8) as u8, openfile);
                                self.files.put(k as u8, openfile);
                            }

                            let mut data_other = data_index_list + base_model as u32 * 20;
                            data_other = self.mem.u32(data_other);
                            data_other += 4;
                            let num_joint = self.mem.u16(data_other);
                            data_other += 2;
                            let num_bone = self.mem.u16(data_other);
                            for _j in 0..num_bone {
                                // Write forward normal
                                let mut x = self.mem.f32(data_temp);
                                data_temp += 4;
                                let mut y = self.mem.f32(data_temp);
                                data_temp += 4;
                                let mut z = self.mem.f32(data_temp);
                                data_temp += 4;
                                x *= 32767.0;
                                y *= 32767.0;
                                z *= 32767.0;
                                {
                                    self.files.put((x as i32 as i16 as i32 >> 8) as u8, openfile);
                                    self.files.put(x as i32 as i16 as u8, openfile);
                                }
                                {
                                    self.files.put((y as i32 as i16 as i32 >> 8) as u8, openfile);
                                    self.files.put(y as i32 as i16 as u8, openfile);
                                }
                                {
                                    self.files.put((z as i32 as i16 as i32 >> 8) as u8, openfile);
                                    self.files.put(z as i32 as i16 as u8, openfile);
                                }
                                // Skip side normal
                                data_temp += 12;
                            }
                            for _j in 0..num_joint {
                                let x = self.mem.f32(data_temp) * DDD_SCALE_WEIGHT / max_distance;
                                data_temp += 4;
                                let y = self.mem.f32(data_temp) * DDD_SCALE_WEIGHT / max_distance;
                                data_temp += 4;
                                let z = self.mem.f32(data_temp) * DDD_SCALE_WEIGHT / max_distance;
                                data_temp += 4;
                                k = x as i32 as i16 as u16;
                                {
                                    self.files.put((k >> 8) as u8, openfile);
                                    self.files.put(k as u8, openfile);
                                }
                                k = y as i32 as i16 as u16;
                                {
                                    self.files.put((k >> 8) as u8, openfile);
                                    self.files.put(k as u8, openfile);
                                }
                                k = z as i32 as i16 as u16;
                                {
                                    self.files.put((k >> 8) as u8, openfile);
                                    self.files.put(k as u8, openfile);
                                }
                            }
                            for _k in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
                                let c = self.mem[data_temp];
                                data_temp += 1; // Alpha
                                {
                                    self.files.put(c, openfile);
                                }
                                if c != 0 {
                                    for _c in 0..4u8 {
                                        let x = self.mem.f32(data_temp) * DDD_SCALE_WEIGHT / max_distance;
                                        data_temp += 4;
                                        let y = self.mem.f32(data_temp) * DDD_SCALE_WEIGHT / max_distance;
                                        data_temp += 4;
                                        let mut b = x as i32 as i16 as u16;
                                        {
                                            self.files.put((b >> 8) as u8, openfile);
                                            self.files.put(b as u8, openfile);
                                        }
                                        b = y as i32 as i16 as u16;
                                        {
                                            self.files.put((b >> 8) as u8, openfile);
                                            self.files.put(b as u8, openfile);
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    if file_type == SDF_FILE_IS_TXT || file_type == SDF_FILE_IS_SRC || file_type == SDF_FILE_IS_LAN {
                        // Chop out language file header...
                        if file_type == SDF_FILE_IS_LAN {
                            let lan_lines = self.sdf_read_unsigned_int(read);
                            read = read + 4 + (lan_lines << 2);
                            size -= 4 + (lan_lines << 2);
                        }

                        // Write data in original format...  0D 0A style returns instead of null term...
                        while size > 0 {
                            if self.mem[read] == 0 {
                                self.files.write_str(openfile, "\r\n");
                            } else {
                                self.files.put(self.mem[read], openfile);
                            }
                            size -= 1;
                            read += 1;
                        }
                    } else {
                        if DEVTOOL && file_type == SDF_FILE_IS_SRF {
                            self.room_srf_build_waypoint_table(read);
                        }

                        // Write the raw data
                        self.fwrite(read, 1, size, openfile);
                    }
                }

                // Close the file
                self.files.close(openfile);
                log!("INFO:   Exported file {} from datafile...", self.mem.str(filename));
                return true;
            } else {
                log!("ERROR:  {} could not be opened for writing", self.mem.str(filename));
            }
        } else {
            log!("ERROR:  {} could not be found in datafile", self.mem.str(filename));
        }

        false
    }

    /// This function chews on the raw data for every compressed file until it becomes
    /// something useful (ie. convert JPG->RGB).  Depending on the compile time options,
    /// the function may try to recycle space by deleting the compressed data, or it may
    /// not.  Mask lets me pick SDF_ALL or SDF_FLAG_WAS_UPDATED...  Draw_loadin tells us
    /// whether or not we should draw the start up loading screen...
    pub fn sdf_decode(&mut self, mask: u8, draw_loadin: bool) {
        let stack = self.mem.enter();
        let filename = self.mem.alloca(9); // [u8; 9]
        let delete_name = self.mem.alloca(13); // [u8; 13]

        // Go through each file in the index
        log!("INFO:   Decompressing SDF subfiles ({} of 'em)...", self.datafile.sdf_num_files);
        let mut filetype: u8 = 0;
        let mut i: i32 = 0;
        while i < self.datafile.sdf_num_files {
            let index = self.datafile.sdf_index + ((i as u32) << 4);

            // Draw the loading screen...
            if draw_loadin && i & 63 == 63 {
                self.display_loadin(0.50 * i as f32 / self.datafile.sdf_num_files as f32);
            }

            // Check the type of file to decompress, then hand off to a subroutine...
            let mut lastoneworked = true;
            if self.mem[index + 4] & mask != 0 {
                filetype = self.sdf_get_filename(i, filename);
                match filetype {
                    SDF_FILE_IS_JPG => {
                        if mask != SDF_ALL {
                            self.mem.set_str(delete_name, &format!("{}.RGB", self.mem.str(filename)));
                            self.sdf_delete_file(delete_name);
                        }
                        lastoneworked = self.decode_jpg(index, filename);
                    }

                    SDF_FILE_IS_OGG => {
                        if mask != SDF_ALL {
                            self.mem.set_str(delete_name, &format!("{}.RAW", self.mem.str(filename)));
                            self.sdf_delete_file(delete_name);
                        }
                        lastoneworked = self.decode_ogg(index, filename);
                    }

                    SDF_FILE_IS_PCX => {
                        if mask != SDF_ALL {
                            self.mem.set_str(delete_name, &format!("{}.RGB", self.mem.str(filename)));
                            self.sdf_delete_file(delete_name);
                        }
                        lastoneworked = self.decode_pcx(index, filename);
                    }

                    SDF_FILE_IS_DDD => {
                        if mask != SDF_ALL {
                            self.mem.set_str(delete_name, &format!("{}.RDY", self.mem.str(filename)));
                            self.sdf_delete_file(delete_name);
                        }
                        lastoneworked = self.decode_ddd(index, filename);
                    }

                    _ => {}
                }
            }
            if !lastoneworked {
                log!(
                    "ERROR:  Problem decoding {}.{}",
                    self.mem.str(filename),
                    self.mem.str(SDF_EXTENSION + filetype as u32 * 4)
                );
            }
            i += 1;
        }

        // Finish up
        log!("INFO:   SDF Decompression finished");
        self.mem.leave(stack);
    }

    /// This function places sdf_read_file at the start of the next good line in a file
    /// opened by sdf_open().  If something goes wrong, it returns FALSE.  If something
    /// goes right, it returns TRUE.
    /// Make sure we have an open file
    pub fn sdf_read_line(&mut self) -> bool {
        // Make sure we have an open file
        if self.datafile.sdf_read_file != NULL {
            // Don't advance the read head on the first call...
            if self.datafile.sdf_read_first_line == 0 {
                self.datafile.sdf_read_first_line = 1;
            } else {
                // Skip over the line until we hit a 0
                while self.mem[self.datafile.sdf_read_file] != 0 && self.datafile.sdf_read_remaining > 0 {
                    self.datafile.sdf_read_remaining -= 1;
                    self.datafile.sdf_read_file += 1;
                }
            }

            // Skip any 0's, so sdf_read_file starts on some good characters...
            while self.mem[self.datafile.sdf_read_file] == 0 && self.datafile.sdf_read_remaining > 0 {
                self.datafile.sdf_read_remaining -= 1;
                self.datafile.sdf_read_file += 1;
                self.datafile.sdf_read_line_number += 1;
            }

            // Make sure we didn't run out of data...
            if self.datafile.sdf_read_remaining != 0 {
                return true;
            }
        }
        false
    }

    /// This function adds some bytes to a file, at any location within the file.
    pub fn sdf_insert_data(&mut self, file_pos: Ptr, data_to_add: Ptr, bytes_to_add: i32) -> bool {
        // First find the index information for the file, by checking every entry we've got...
        let mut index = self.datafile.sdf_index;
        for i in 0..self.datafile.sdf_num_files {
            let file_start = self.mem.u32(SDF_FILE_DATA_PTRS + i as u32 * 4);
            let mut file_size = self.sdf_read_unsigned_int(index + 4) as i32 & 0x00FFFFFF;
            let file_type = self.mem[index + 4];
            if file_type & 15 == SDF_FILE_IS_SRC || file_type & 15 == SDF_FILE_IS_TXT {
                // Don't allow last 0 to be removed...
                file_size -= 1;
            }

            if file_start != NULL
                && file_pos >= file_start
                && file_pos <= file_start + file_size as u32
                && file_type & 15 != SDF_FILE_IS_UNUSED
            {
                // We found a match...  Make sure we have enough memory reserved to perform the operation...
                if bytes_to_add < 0 {
                    // Removing data...  Figure out how many bytes we're really getting rid of...
                    let bytes_to_subtract: i32 = -bytes_to_add;
                    if file_start + file_size as u32 > file_pos + bytes_to_subtract as u32 {
                        // Trying to remove interior bytes...  Need to shuffle data...
                        self.mem.copy(
                            file_pos,
                            file_pos + bytes_to_subtract as u32,
                            file_size as u32 - (file_pos - file_start),
                        );
                    }
                    file_size -= bytes_to_subtract;

                    // Adjust header offsets...
                    let file_offset = file_pos - file_start;
                    if file_type & 15 == SDF_FILE_IS_SRF {
                        for j in 0..14i32 {
                            let mut offset = self.sdf_read_unsigned_int(file_start + 40 + ((j as u32) << 2));
                            if offset >= file_offset && offset > bytes_to_subtract as u32 {
                                offset -= bytes_to_subtract as u32;
                                self.sdf_write_unsigned_int(file_start + 40 + ((j as u32) << 2), offset);
                            }
                        }
                    }

                    // Pad end of file with 0's
                    self.mem.fill(file_start + file_size as u32, 0, bytes_to_subtract as u32);
                    if file_type & 15 == SDF_FILE_IS_SRC || file_type & 15 == SDF_FILE_IS_TXT {
                        // Don't allow last 0 to be removed...
                        file_size += 1;
                    }

                    // Then write down how big the file is, so we don't forget...
                    if file_size < 0 {
                        file_size = 0;
                    }
                    self.sdf_write_unsigned_int(index + 4, file_size as u32);
                    self.mem[index + 4] = file_type | SDF_FLAG_WAS_UPDATED;
                    return true;
                } else {
                    // Adding data...
                    if (file_size + bytes_to_add) < self.datafile.sdf_dev_size[(file_type & 15) as usize] {
                        if file_type & 15 == SDF_FILE_IS_SRC || file_type & 15 == SDF_FILE_IS_TXT {
                            // Don't allow last 0 to be removed...
                            file_size += 1;
                        }

                        // We have enough room to add the data...  Start by shuffling the old data so we
                        // don't overwrite anything...
                        self.mem.copy(
                            file_pos + bytes_to_add as u32,
                            file_pos,
                            file_size as u32 - (file_pos - file_start),
                        );

                        // Then copy in the new data
                        if data_to_add != NULL {
                            // Copy from the specified location
                            self.mem.copy(file_pos, data_to_add, bytes_to_add as u32);
                        } else {
                            // Zero out the new data
                            self.mem.fill(file_pos, 0, bytes_to_add as u32);
                        }

                        // Adjust header offsets...
                        let file_offset = file_pos - file_start;
                        if file_type & 15 == SDF_FILE_IS_SRF {
                            for j in 0..14i32 {
                                let mut offset = self.sdf_read_unsigned_int(file_start + 40 + ((j as u32) << 2));
                                if offset >= file_offset {
                                    offset += bytes_to_add as u32;
                                    self.sdf_write_unsigned_int(file_start + 40 + ((j as u32) << 2), offset);
                                }
                            }
                        }

                        // Then write down how big the file is, so we don't forget...
                        file_size += bytes_to_add;
                        self.sdf_write_unsigned_int(index + 4, file_size as u32);
                        self.mem[index + 4] = file_type | SDF_FLAG_WAS_UPDATED;
                        return true;
                    }
                    return false;
                }
            } else {
                // Keep looking...
                index += 16;
            }
        }
        false
    }

    /// This function gets rid of all the deleted file entries in the index.  Simple cleanup
    /// routine...
    /// <BB> Modified to use a lot less copying
    pub fn sdf_reorganize_index(&mut self) {
        let stack = self.mem.enter();
        let filename = self.mem.alloca(9); // [u8; 9]

        // Go through each file in the index
        log!("INFO:   Reorganizing index...");

        let mut i: i32 = 0;
        let mut j = self.datafile.sdf_num_files - 1;
        let mut filetype: u8;
        while i < j {
            // find first non-empty value, starting at the top of the stack
            while j >= i {
                filetype = self.sdf_get_filename(j, filename);
                if SDF_FILE_IS_UNUSED != filetype & 15 {
                    break;
                }

                // a file at the top of the stack is "free", so adjust the stack counters
                self.datafile.sdf_num_files -= 1;
                self.datafile.sdf_extra_files += 1;
                j -= 1;
            }

            // if the index stack is now packed, we are done
            if j == i {
                self.mem.leave(stack);
                return;
            }

            let index_bot = self.datafile.sdf_index + ((i as u32) << 4);
            let index_top = self.datafile.sdf_index + ((j as u32) << 4);

            filetype = self.sdf_get_filename(i, filename);
            if filetype & 15 == SDF_FILE_IS_UNUSED {
                // copy the non-trivial
                self.mem.copy(index_bot, index_top, 16);
                self.mem.set_u32(SDF_FILE_DATA_PTRS + i as u32 * 4, self.mem.u32(SDF_FILE_DATA_PTRS + j as u32 * 4));
                self.mem.set_u32(SDF_FILE_DATA_PTRS + j as u32 * 4, NULL);

                self.datafile.sdf_num_files -= 1;
                self.datafile.sdf_extra_files += 1;
            }
            i += 1;
        }
        self.mem.leave(stack);
    }

    /// This function returns the index number of a file, given a pointer to the file's starting
    /// data...  Returns 65535 if no match found...
    pub fn sdf_find_index_by_data(&self, file_start: Ptr) -> i32 {
        for i in 0..self.datafile.sdf_num_files {
            let index = self.datafile.sdf_index + ((i as u32) << 4);

            if SDF_FILE_IS_UNUSED != self.mem[index + 4] & 15
                && self.mem.u32(SDF_FILE_DATA_PTRS + i as u32 * 4) == file_start
            {
                return i;
            }
        }
        65535
    }
}

// ---- loading and looking up files

impl Game {
    /// This function looks in the sdf_index for a file based on the given filename.  If it
    /// finds a matching entry, it returns a pointer to the start of that entry's 16 byte
    /// block (4 byte location, 1 byte flag, 3 byte size, 8 byte name).  If not, it returns
    /// NULL.  Note that the extension to the filename must be one of the valid types...
    pub fn sdf_find_index(&self, filename: impl Text) -> Ptr {
        match self.sdf_split_filename(filename) {
            Some((name, filetype)) => self.sdf_find_entry(&name, filetype),
            None => NULL,
        }
    }

    /// This function looks in the sdf_index for a file based on the given filename, without
    /// an extension.  The extension is given using the filetype.  If it finds a matching
    /// entry, it returns a pointer to the start of that entry's 16 byte block.  If not, it
    /// returns NULL.
    pub fn sdf_find_filetype(&self, filename: impl Text, filetype: u8) -> Ptr {
        self.sdf_find_entry(filename.bytes(&self.mem), filetype)
    }

    fn sdf_find_entry(&self, name: &[u8], filetype: u8) -> Ptr {
        if self.datafile.sdf_index == NULL {
            log!("ERROR:     Tried to find a file in an invalid archive");
            return NULL;
        }
        if name.len() > 8 {
            return NULL;
        }
        let mut padded = [0; 8];
        padded[..name.len()].copy_from_slice(name);
        (0..self.datafile.sdf_num_files as u32)
            .map(|i| self.datafile.sdf_index + (i << 4))
            .find(|index| self.mem[index + 4] & 15 == filetype && self.mem.slice(index + 8, 8) == padded)
            .unwrap_or(NULL)
    }

    /// This function takes a standard 8.3 filename (ie. "TROLL.JPG") and splits it into an 8
    /// character name ("TROLL") and a filetype (SDF_FILE_IS_JPG).  Names longer than 8.3 are
    /// sliced down.  Returns None for unknown extensions...
    fn sdf_split_filename(&self, filename: impl Text) -> Option<(Vec<u8>, u8)> {
        let text = filename.bytes(&self.mem).to_ascii_uppercase();
        if text.len() <= 4 {
            return None;
        }
        let dot = text.iter().position(|c| *c == b'.')?;
        let extension = &text[dot + 1..text.len().min(dot + 4)];
        let filetype =
            (1..SDF_FILETYPE_COUNT as u32).rev().find(|i| self.mem.cstr(SDF_EXTENSION + i * 4) == extension)?;
        Some((text[..dot.min(8)].to_vec(), filetype as u8))
    }

    /// Splits a filename like [`Game::sdf_find_index`] does, writing the 9 byte name and the
    /// 1 byte type to memory.  Returns FALSE if the extension isn't known...
    pub fn sdf_fix_filename(&mut self, filename: impl Text, newfilename: Ptr, newfiletype: Ptr) -> bool {
        let Some((name, filetype)) = self.sdf_split_filename(filename) else { return false };
        self.mem.fill(newfilename, 0, 9);
        self.mem.slice_mut(newfilename, name.len() as u32).copy_from_slice(&name);
        self.mem[newfiletype] = filetype;
        true
    }

    /// This function attempts to get rid of a file from the memory copy of datafile.sdf, by
    /// marking the file as having been deleted and by freeing its memory.  Note that the
    /// extension to the filename must be one of the valid types...
    pub fn sdf_delete_file(&mut self, filename: impl Text) {
        let index = self.sdf_find_index(&filename);
        if index != NULL {
            let memory = self.sdf_index_get_data(index);
            self.sdf_index_set_data(index, NULL);
            self.mem.free(memory);

            // Now mark the file as being unused so it doesn't sdf_save() with the other files
            self.mem[index + 4] = SDF_FILE_IS_UNUSED;
            log!("INFO:   Deleted {} from the datafile", String::from_utf8_lossy(filename.bytes(&self.mem)));
        }
    }

    /// This function sets a flag for a single file.  Flags may be or'd...
    pub fn sdf_flag_set(&mut self, filename: impl Text, flag: u8) {
        let index = self.sdf_find_index(filename);
        if index != NULL {
            self.mem[index + 4] |= flag;
        }
    }

    /// This function opens a file in the database for reading line by line like a text
    /// document.  It returns TRUE if the file was found, or FALSE if not.
    pub fn sdf_open(&mut self, filename: impl Text) -> bool {
        self.datafile.sdf_read_line_number = 0;
        self.datafile.sdf_read_remaining = 0;
        self.datafile.sdf_read_first_line = 0;
        let index = self.sdf_find_index(filename);
        if index == NULL {
            self.datafile.sdf_read_file = NULL;
            return false;
        }
        self.datafile.sdf_read_remaining = (self.sdf_read_unsigned_int(index + 4) & 0x00FFFFFF) as i32;
        self.datafile.sdf_read_file = self.sdf_index_get_data(index);
        true
    }

    /// This function loads the datafile, by checking the header, allocating memory, and
    /// reading all of the data.  It returns FALSE on an error, TRUE if everything loaded okay.
    pub fn sdf_load(&mut self, path: &str) -> bool {
        log!("INFO:   Trying to open {path}");
        let archive = match std::fs::read(path) {
            Ok(archive) => archive,
            Err(e) => {
                log!("ERROR:  DATAFILE.SDF not open...  {e}");
                return false;
            }
        };
        log!("INFO:   File is {} bytes", archive.len());
        let header = SDF_HEADER_SIZE as usize;
        if !archive.starts_with(b"----------------SOULFU DATA FIL") || archive.len() <= header + 16 {
            log!("ERROR:  Header incorrect");
            return false;
        }

        // Get the number of files from the third line
        let digits: String = archive[32..48].iter().map(|c| *c as char).take_while(|c| c.is_ascii_digit()).collect();
        let num_files: usize = digits.parse().unwrap_or(0);
        log!("INFO:   {num_files} files in datafile");
        let data_start = header + (num_files << 4) + 16;
        if num_files == 0 || num_files > SDF_MAX_FILES as usize || archive.len() < data_start {
            log!("ERROR:  No files in DATAFILE.SDF");
            return false;
        }
        self.sdf_create(num_files as u32);
        if !self.sdf_allocate() {
            log!("ERROR:  Out of memory when loading file index");
            return false;
        }
        self.datafile.sdf_is_loaded = 1;
        for i in 0..num_files {
            // Unobfuscate the index...
            let mut entry: [u8; 16] = archive[header + (i << 4)..][..16].try_into().unwrap();
            for (j, byte) in entry.iter_mut().enumerate() {
                *byte -= match j {
                    0..=3 => OBFUSCATEA,
                    4..=7 => OBFUSCATEB,
                    _ => OBFUSCATEC,
                };
            }
            let index = self.datafile.sdf_index + ((i as u32) << 4);
            self.mem.slice_mut(index, 16).copy_from_slice(&entry);
            let offset = self.sdf_read_unsigned_int(index) as usize;
            let size = (self.sdf_read_unsigned_int(index + 4) & 0x00FFFFFF) as usize;

            // Allocate extra memory for certain file types, so we can edit 'em...
            let mut allocated = size as i32;
            if DEVTOOL {
                allocated = allocated.max(self.datafile.sdf_dev_size[(entry[4] & 15) as usize]);
            }
            let data = self.mem.malloc(allocated as u32);
            let from = (data_start + offset).min(archive.len());
            let bytes = &archive[from..(from + size).min(archive.len())];
            for (to, byte) in self.mem.slice_mut(data, bytes.len() as u32).iter_mut().zip(bytes) {
                *to = byte - OBFUSCATED;
            }
            self.sdf_set_file_data(i as i32, data);
        }

        // Figure out how many more files we can add
        self.datafile.sdf_extra_files = SDF_EXTRA_INDEX >> 4;
        self.datafile.sdf_can_save = 1;

        // Just in case flags are messed up...
        self.sdf_flag_clear(SDF_FLAG_WAS_UPDATED);
        true
    }

    /// Adds a decompressed version of a file to the archive.
    pub fn sdf_add_decoded(&mut self, filename: Ptr, filetype: u8, contents: &[u8]) -> bool {
        // Make sure we have room in the index for a new file
        if self.datafile.sdf_extra_files <= 0 {
            log!("ERROR:  No room left to add file, program must be restarted");
            return false;
        }
        let data = self.mem.malloc(contents.len() as u32);
        if data == NULL {
            log!("ERROR:  Not enough memory to decompress");
            return false;
        }
        self.mem.slice_mut(data, contents.len() as u32).copy_from_slice(contents);
        let index = self.sdf_get_new_index();
        self.sdf_index_set_data(index, data);
        self.sdf_write_unsigned_int(index + 4, contents.len() as u32);
        self.mem[index + 4] = filetype;
        self.mem.fill(index + 8, 0, 8);
        let length = self.mem.strlen(filename).min(8) as u32;
        self.mem.copy(index + 8, filename, length);
        true
    }
}

impl Game {
    /// Finds the path of one of the player's own files, like saved games.  They're kept in the
    /// .soulfu folder in the home folder...
    pub fn get_path_from_home(&mut self, filename: Ptr) -> Ptr {
        let Some(path) = crate::home_path(&self.mem.str(filename)) else { return NULL };
        let path = path.to_string_lossy();
        if path.len() >= 1024 {
            log!("ERROR:  Path too long for {}", self.mem.str(filename));
            return NULL;
        }
        self.mem.fill(HOME_PATH, 0, 1024);
        self.mem.slice_mut(HOME_PATH, path.len() as u32).copy_from_slice(path.as_bytes());
        HOME_PATH
    }
}
