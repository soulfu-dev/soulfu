// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const MAINBUFFERSIZE: i32 = 32 * MEG; // 16 Meg for temporary buffers, 4 Meg for map, 12 Meg for room...
pub const NUM_SINE_ENTRIES: u32 = 4096;

pub struct CommonState {
    /// A General purpose buffer
    pub mainbuffer: Ptr,
    /// A subset of the mainbuffer
    pub subbuffer: Ptr,
    /// A subset of the mainbuffer
    pub thirdbuffer: Ptr,
    /// A subset of the mainbuffer
    pub fourthbuffer: Ptr,
    /// A subset of the mainbuffer
    pub mapbuffer: Ptr,
    /// A subset of the mainbuffer
    pub roombuffer: Ptr,
    pub sine_table: [f32; 4096],
    pub cosine_table: [f32; 4096],
    pub timer_end_length: u32,
    pub main_timer_length: u32,
    pub main_timer_start_time: u32,
    pub main_timer_end_time: u32,
    pub main_timer_fps: f32,
}

impl Default for CommonState {
    fn default() -> Self {
        Self {
            mainbuffer: NULL,
            subbuffer: NULL,
            thirdbuffer: NULL,
            fourthbuffer: NULL,
            mapbuffer: NULL,
            roombuffer: NULL,
            sine_table: [0.0; 4096],
            cosine_table: [0.0; 4096],
            timer_end_length: 0,
            main_timer_length: 0,
            main_timer_start_time: 0,
            main_timer_end_time: 0,
            main_timer_fps: 0.0,
        }
    }
}

impl Game {
    /// This function sets up the sine and cosine tables...
    pub fn sine_table_setup(&mut self) {
        log!("INFO:   Setting up sine/cosine table...");
        let mut angle: f32 = 0.0;
        let angle_add = 2.0 * PI / NUM_SINE_ENTRIES as f32;
        for i in 0..NUM_SINE_ENTRIES {
            self.common.sine_table[i as usize] = sin(angle);
            self.common.cosine_table[i as usize] = cos(angle);
            angle += angle_add;
        }
    }

    /// This function is for figuring out how many frames to update...
    pub fn main_timer_start(&mut self) {
        self.common.main_timer_start_time = ticks();
    }

    /// This function is for figuring out how slow things are...
    pub fn main_timer_end(&mut self) {
        self.common.main_timer_end_time = ticks();
        self.common.timer_end_length = self.common.main_timer_end_time - self.common.main_timer_start_time;
        self.common.main_timer_length += self.common.timer_end_length;

        // Do FPS calculations
        if self.common.timer_end_length > 0 {
            self.common.main_timer_fps =
                (1000.0 / self.common.timer_end_length as f32 + 0.5) * 0.05 + self.common.main_timer_fps * 0.95;
        }
    }

    /// This function changes all lowercase letters in string to be uppercase.
    pub fn make_uppercase(&mut self, string: Ptr) {
        let mut i: i32 = 0;
        while self.mem[string + i as u32] != 0 {
            if self.mem[string + i as u32] >= b'a' && self.mem[string + i as u32] <= b'z' {
                self.mem[string + i as u32] -= b'a' - b'A';
            }
            i += 1;
        }
    }

    /// This function returns the number of spaces at the start of string
    pub fn count_indentation(&self, string: Ptr) -> i32 {
        let mut count: i32 = 0;
        while self.mem[string + count as u32] == b' ' {
            count += 1;
        }
        count
    }

    /// This function crosses two vectors, A and B, and gives the result in C.  C should be
    /// a different location than either A or B...
    pub fn cross_product(&mut self, a_xyz: Ptr, b_xyz: Ptr, c_xyz: Ptr) {
        self.mem.set_f32(
            c_xyz,
            self.mem.f32(a_xyz + 4) * self.mem.f32(b_xyz + 8) - self.mem.f32(a_xyz + 8) * self.mem.f32(b_xyz + 4),
        );
        self.mem.set_f32(
            c_xyz + 4,
            self.mem.f32(a_xyz + 8) * self.mem.f32(b_xyz) - self.mem.f32(a_xyz) * self.mem.f32(b_xyz + 8),
        );
        self.mem.set_f32(
            c_xyz + 8,
            self.mem.f32(a_xyz) * self.mem.f32(b_xyz + 4) - self.mem.f32(a_xyz + 4) * self.mem.f32(b_xyz),
        );
        // !!!BAD!!!
        // !!!BAD!!!  Should macroize...
        // !!!BAD!!!
    }

    /// This function returns the length of a vector.
    pub fn vector_length(&self, a_xyz: Ptr) -> f32 {
        sqrt(
            self.mem.f32(a_xyz) * self.mem.f32(a_xyz)
                + self.mem.f32(a_xyz + 4) * self.mem.f32(a_xyz + 4)
                + self.mem.f32(a_xyz + 8) * self.mem.f32(a_xyz + 8),
        )
    }
}

impl Game {
    /// This function reserves memory for a general purpose buffer used throughout the program.
    pub fn get_mainbuffer(&mut self) {
        let part = 4 * MEG as u32;
        self.common.mainbuffer = self.mem.malloc(MAINBUFFERSIZE as u32);
        self.common.subbuffer = self.common.mainbuffer + part;
        self.common.thirdbuffer = self.common.subbuffer + part;
        self.common.fourthbuffer = self.common.thirdbuffer + part;
        self.common.mapbuffer = self.common.fourthbuffer + part;
        self.common.roombuffer = self.common.mapbuffer + part;
        log!("INFO:   Allocated {} Meg for the mainbuffer", MAINBUFFERSIZE / MEG);
    }
}
