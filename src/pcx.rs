// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

impl Game {
    /// This function decompresses a pcx file that has been stored in memory.  Index is a
    /// pointer to the start of the file's index in sdf_index, and can be gotten from
    /// sdf_find_index.  If the function works okay, it should create a new RGB file in the
    /// index and return TRUE.  It might also delete the original compressed file to save
    /// space, but that's a compile time option.  If it fails it should return FALSE, or
    /// it might decide to crash.
    pub fn decode_pcx(&mut self, mut index: Ptr, filename: Ptr) -> bool {
        // Find the location of the file data, and its size...
        let data = self.sdf_index_get_data(index);
        let size = self.sdf_read_unsigned_int(index + 4) & 0x00FFFFFF;
        let mut newdata: Ptr;
        if self.datafile.sdf_extra_files <= 0 {
            log!("ERROR:  No room left to add file, program must be restarted");
            return false;
        }

        // Read the header info and make sure it's the right type of file...
        if self.mem[data + 1] != 5 || self.mem[data + 3] != 8 || self.mem[data + 65] != 1 {
            log!("ERROR:  PCX file is incorrect version");
            return false;
        }
        if self.mem[data + size - 769] != 12 {
            log!("ERROR:  PCX file has corrupt palette data");
            return false;
        }

        // Read the x and y sizes
        let mut output_width = self.mem[data + 9] as u16;
        output_width <<= 8;
        output_width += self.mem[data + 8] as u16;
        output_width += 1;
        let mut output_height = self.mem[data + 11] as u16;
        output_height <<= 8;
        output_height += self.mem[data + 10] as u16;
        output_height += 1;
        let mut bytes_per_line = self.mem[data + 67] as u16;
        bytes_per_line <<= 8;
        bytes_per_line += self.mem[data + 66] as u16;

        // Read the palette data
        let mut read = data + size - 768;
        let mut write = PCX_PALETTE;
        for _i in 0..256i32 {
            let red = self.mem[read];
            read += 1;
            let green = self.mem[read];
            read += 1;
            let blue = self.mem[read];
            read += 1;

            self.mem[write] = red;
            write += 1;
            self.mem[write] = green;
            write += 1;
            self.mem[write] = blue;
            write += 1;
        }

        // Allocate memory for the new file...  2 byte flags, 4 byte texture, 2 byte x, 2 byte y, x*y*3 bytes for data
        let newsize = 3 * output_width as u32 * output_height as u32 + 10;
        newdata = self.mem.malloc(newsize);
        if newdata != NULL {
            index = self.sdf_get_new_index();

            // Write the index...
            self.sdf_index_set_data(index, newdata);
            self.sdf_write_unsigned_int(index + 4, newsize);
            self.mem[index + 4] = SDF_FILE_IS_RGB;
            for j in 0..8i32 {
                self.mem[index + 8 + j as u32] = 0;
            }
            self.mem.copy(index + 8, filename, self.mem.strlen(filename) as u32);

            // Write the texture info and file dimensions to the first 10 bytes
            self.sdf_write_unsigned_short(newdata, 0);
            newdata += 2;
            self.sdf_write_unsigned_int(newdata, 0);
            newdata += 4;
            self.sdf_write_unsigned_short(newdata, output_width);
            newdata += 2;
            self.sdf_write_unsigned_short(newdata, output_height);
            newdata += 2;
        } else {
            log!("ERROR:  Not enough memory to decompress");
            return false;
        }

        // Decompress the file
        read = data + 128;
        for y in 0..output_height as i32 {
            let mut x: i32 = 0;
            write = newdata + y as u32 * 3 * output_width as u32;
            while x < bytes_per_line as i32 {
                let mut j = self.mem[read] as i32;
                read += 1;
                let mut i: i32 = 1;
                if j & 0xC0 == 0xC0 {
                    i = j & 0x3F;
                    j = self.mem[read] as i32;
                    read += 1;
                }
                while i > 0 {
                    if x < output_width as i32 {
                        self.mem[write] = self.mem[PCX_PALETTE + j as u32 * 3];
                        write += 1;
                        self.mem[write] = self.mem[PCX_PALETTE + (j as u32 * 3 + 1)];
                        write += 1;
                        self.mem[write] = self.mem[PCX_PALETTE + (j as u32 * 3 + 2)];
                        write += 1;
                    }
                    x += 1;
                    i -= 1;
                }
            }
        }
        true
    }
}
