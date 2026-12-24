// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const MAX_NAME_SEGMENT: u16 = 8;

pub struct RandomState {
    pub game_seed: u32,
    /// The next random number to return
    pub next_random: u16,
    /// The number of random numbers in the table
    pub max_random: u16,
    /// For looping random table...
    pub and_random: u16,
    /// The random number table
    pub random_table: Ptr,
}

impl Default for RandomState {
    fn default() -> Self {
        Self { game_seed: 0, next_random: 0, max_random: 0, and_random: 0, random_table: NULL }
    }
}

impl Game {
    /// This function figures out where the random number table is, and picks the first
    /// random number to use.
    pub fn random_setup(&mut self, seed: i32) -> bool {
        self.random.max_random = 0;
        self.random.next_random = 0;
        self.random.random_table = self.sdf_find_index("RANDOM.DAT");
        if self.random.random_table != NULL {
            self.random.max_random = self.sdf_read_unsigned_int(self.random.random_table + 4) as u16;
            self.random.and_random = 0;
            if self.random.max_random > 0 {
                // Table size should be a power of 2...
                self.random.and_random = self.random.max_random - 1;
            }
            self.random.random_table = self.sdf_index_get_data(self.random.random_table);
            self.random.next_random = seed as u16;
            log!("INFO:   Found the random number table");
            return true;
        }
        log!("ERROR:  Could not find the random number table");
        false
    }

    /// This function rolls some dice and returns the result.  random_dice(2, 6) == 2d6...
    pub fn random_dice(&mut self, number: u8, sides: u16) -> u16 {
        let mut value: u16 = 0;
        if sides > 0 {
            for _i in 0..number {
                // Roll one die...
                let mut temp = self.random_number();
                temp = (temp as i32 % sides as i32) as u8;
                temp += 1;

                // And add it to the running total
                value += temp as u16;
            }
        }
        value
    }

    pub fn random_name(&mut self, filedata: Ptr) -> Ptr {
        self.mem[NAME_STRING] = 0;
        let mut name_size: u16 = 0;
        let num = self.sdf_find_index_by_data(filedata) as u16;
        let mut num_choice: [u16; 8] = [0; 8];
        let mut segment_start: [Ptr; 8] = [NULL; 8];
        if num != 65535 {
            let index = self.datafile.sdf_index + ((num as u32) << 4);

            // Found the file in the SDF datafile...
            let filesize = self.sdf_read_unsigned_int(index + 4) as i32 & 0x00FFFFFF;

            // Clear out our totals...
            let mut num_segment: u16 = 0;
            for i in 0..MAX_NAME_SEGMENT as i32 {
                num_choice[i as usize] = 0;
                segment_start[i as usize] = filedata;
            }

            // Read through the text file, looking for commas and null terms...
            let mut read = filedata;
            let mut last_value: u8 = 0;
            let mut i: i32 = 0;
            while i < filesize {
                if self.mem[read] == b',' {
                    // We found a new choice...
                    num_choice[num_segment as usize] += 1;
                } else if self.mem[read] == 0 {
                    // Was the last value a null term too?
                    if last_value == 0 {
                        // Yup, that means we're all done with our preliminary scan...
                        // Two returns in a row should only happen at end of file...
                        i = filesize;
                    } else {
                        // We found a new choice and segment...
                        num_choice[num_segment as usize] += 1;
                        num_segment += 1;
                        if num_segment >= MAX_NAME_SEGMENT {
                            // We can't handle any more segments...  Time to quit...
                            i = filesize;
                        } else {
                            // Remember where the next segment starts...
                            segment_start[num_segment as usize] = read + 1;
                        }
                    }
                }

                last_value = self.mem[read];
                read += 1;
                i += 1;
            }

            // Should now have a rough idea of how many name segments and stuff we're lookin' at...
            // Lets randomly pick some...
            for segment in 0..num_segment {
                // Pick a random choice for each segment...
                if num_choice[segment as usize] > 0 {
                    let mut choice = self.random_number() as u16;
                    choice %= num_choice[segment as usize];
                    // Now search for the selected choice by reading through where commas are...
                    read = segment_start[segment as usize];
                    i = 0;
                    while i < choice as i32 {
                        if self.mem[read] == b',' {
                            i += 1;
                        }
                        read += 1;
                    }

                    // Read should now be at the start of our segment choice...  Copy it into the name string...
                    while self.mem[read] != b',' && self.mem[read] != 0 && name_size < 100 {
                        self.mem[NAME_STRING + name_size as u32] = self.mem[read];
                        if self.mem[NAME_STRING + name_size as u32] == b'-' && name_size > 0 && segment > 0 {
                            self.mem[NAME_STRING + name_size as u32] = self.mem[NAME_STRING + (name_size as u32 - 1)];
                        }
                        read += 1;
                        name_size += 1;
                    }
                    self.mem[NAME_STRING + name_size as u32] = 0;
                }
            }
        }

        self.mem[NAME_STRING + 15] = 0; // Never allow names longer than 15 characters...
        NAME_STRING
    }
}

impl Game {
    /// Returns a random number from 0 to 255, read from the table made by random_setup.
    pub fn random_number(&mut self) -> u8 {
        let number = self.mem[self.random.random_table + (self.random.next_random & self.random.and_random) as u32];
        self.random.next_random += 1;
        number
    }

    /// The C library's generator (0 to 32767), so seeds give the same numbers as always.
    pub fn rand(&mut self) -> i32 {
        self.rand_state = self.rand_state.wrapping_mul(214013).wrapping_add(2531011);
        (self.rand_state >> 16 & 0x7FFF) as i32
    }

    /// This function generates a new game seed...
    pub fn generate_game_seed(&mut self) {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        self.rand_state = now.map_or(1, |t| t.as_secs() as u32);
        if playtest::active() {
            self.rand_state = playtest::seed();
        }
        self.random.game_seed = 0;
        for _ in 0..4 {
            self.random.game_seed = self.random.game_seed << 8 | (self.rand() & 255) as u32;
        }
        log!("INFO:   Set game seed to {}", self.random.game_seed);
    }
}
