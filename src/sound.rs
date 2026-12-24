// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;
use std::sync::{Arc, Mutex};

pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;
pub const INFI_LOOP_FADE: u8 = 3; // How fast insect buzzing can go away (to make it not choppy)
pub const BUFFER_SIZE: u16 = 2048;
pub const SOUND_BUFFER_SIZE: i32 = 65536; // Must be 65536, for unsigned short wrap around...
pub const MAX_CHANNEL: u8 = 64; // Maximum number of simultaneous sounds
pub const MUSIC_STOP: u8 = 0;
pub const MUSIC_ONCE: u8 = 1;
pub const MAX_PITCH: u8 = 32;
pub const MAX_INSTRUMENT: i32 = 256;

pub struct SoundState {
    /// What the audio thread plays
    pub mixer: Arc<Mutex<Mixer>>,
    /// Flip left & right speakers...
    pub sound_flip_pan: u8,
    /// For fades...
    pub main_volume: u8,
    /// User option
    pub master_sfx_volume: u8,
    /// User option
    pub master_music_volume: u8,
    pub channel_active: [bool; 64],
    pub channel_data: [Ptr; 64],
    pub channel_start_delay: [i32; 64],
    pub channel_position: [u32; 64],
    pub channel_position_add: [u16; 64],
    pub channel_position_end: [u32; 64],
    pub channel_total_position: [u32; 64],
    pub channel_total_position_end: [u32; 64],
    pub channel_volume: [[u8; 2]; 64],
    pub channel_new_volume: [[u8; 2]; 64],
    pub channel_loop_start: [u32; 64],
    /// Time after which it starts fading out
    pub channel_fade_start: [u32; 64],
    /// Fade by 1 every so many samples
    pub channel_fade_step: [[u32; 2]; 64],
    /// For counting our steps
    pub channel_fade_count: [[u32; 2]; 64],
    pub channel_infinite_loop: [bool; 64],
    pub unused_channel: [u8; 64],
    pub unused_channel_count: u8,
    pub music_file_instrument: Ptr,
    pub music_file_note: Ptr,
    pub music_num_instrument: i32,
    pub music_num_note: i32,
    pub music_first_note: i32,
    pub music_next_note: i32,
    pub music_intro_time: i32,
    pub music_tempo: i32,
    pub music_time: i32,
    pub music_mode: u8,
    pub pitch_table: [u16; 32],
    pub music_instrument_table: [Ptr; 256],
}

impl Default for SoundState {
    fn default() -> Self {
        Self {
            mixer: Default::default(),
            sound_flip_pan: 0,
            main_volume: 0,
            master_sfx_volume: 0,
            master_music_volume: 0,
            channel_active: [false; 64],
            channel_data: [NULL; 64],
            channel_start_delay: [0; 64],
            channel_position: [0; 64],
            channel_position_add: [0; 64],
            channel_position_end: [0; 64],
            channel_total_position: [0; 64],
            channel_total_position_end: [0; 64],
            channel_volume: [[0; 2]; 64],
            channel_new_volume: [[0; 2]; 64],
            channel_loop_start: [0; 64],
            channel_fade_start: [0; 64],
            channel_fade_step: [[0; 2]; 64],
            channel_fade_count: [[0; 2]; 64],
            channel_infinite_loop: [false; 64],
            unused_channel: [0; 64],
            unused_channel_count: 0,
            music_file_instrument: NULL,
            music_file_note: NULL,
            music_num_instrument: 0,
            music_num_note: 0,
            music_first_note: 0,
            music_next_note: 0,
            music_intro_time: 0,
            music_tempo: 0,
            music_time: 0,
            music_mode: MUSIC_STOP,
            pitch_table: [
                512, 484, 455, 430, 405, 383, 362, 341, 322, 304, 287, 271, 256, 242, 228, 215, 203, 192, 181, 171,
                161, 152, 144, 135, 128, 0, 0, 0, 0, 0, 0, 0,
            ],
            music_instrument_table: [NULL; 256],
        }
    }
}

impl Game {
    /// This function plays a sound.  If start_delay is 0, the sound is played as soon as
    /// possible, otherwise the sound is offset to the correct location in the sound_buffer
    /// (mostly for playing music...).  Volume 255 is max.  Pan 128 is middle.  Pitch_skip
    /// 256 is natural frequency.  Loop_data should be NULL, unless the sound
    /// is a musical instrument with loop information.  Note that this function doesn't
    /// actually *play* the sound, it merely assigns a channel and sets up all of the
    /// necessary data.
    pub fn play_sound(
        &mut self,
        start_delay: u32,
        sound_file_start: Ptr,
        volume: u8,
        mut pan: u8,
        pitch_skip: u16,
        mut loop_data: Ptr,
    ) {
        // Make sure we have a free channel to play the sound on...
        if self.sound.unused_channel_count > 0 && sound_file_start != NULL && volume > 2 {
            // Get the channel...
            self.sound.unused_channel_count -= 1;
            let channel = self.sound.unused_channel[self.sound.unused_channel_count as usize];

            // Flip left & right speakers...
            pan = if self.sound.sound_flip_pan as i32 == 1 { !pan } else { pan };

            // New stuff...
            let samples = self.mem.u32(sound_file_start); // 4 byte header for RAW...
            self.sound.channel_total_position[channel as usize] = 0;
            self.sound.channel_total_position_end[channel as usize] = 0;
            if pitch_skip > 0 {
                self.sound.channel_total_position_end[channel as usize] = (samples << 8) / pitch_skip as u32;
            }
            self.sound.channel_fade_start[channel as usize] = self.sound.channel_total_position_end[channel as usize];

            // Fill in the channel information
            self.sound.channel_active[channel as usize] = true;
            self.sound.channel_data[channel as usize] = sound_file_start + 4;
            self.sound.channel_start_delay[channel as usize] = (start_delay as i32) << 1;
            self.sound.channel_position[channel as usize] = 0;
            self.sound.channel_position_add[channel as usize] = pitch_skip;
            self.sound.channel_position_end[channel as usize] = samples << 10; // 10 for subsampling...
            self.sound.channel_volume[channel as usize][LEFT] =
                if pan <= 128 { volume } else { (((255 - pan as i32) * volume as i32) >> 7) as u8 };
            self.sound.channel_volume[channel as usize][RIGHT] =
                if pan >= 128 { volume } else { ((pan as i32 * volume as i32) >> 7) as u8 };
            self.sound.channel_infinite_loop[channel as usize] = false;

            if loop_data != NULL {
                // Read from the extended loop_data...
                let mut duration = self.mem[loop_data] as u16;
                loop_data += 1;
                duration <<= 8;
                duration += self.mem[loop_data] as u16;
                loop_data += 1;
                let fade_percent = self.mem[loop_data];
                loop_data += 1;

                // Is looping/fading enabled???
                if fade_percent != 0 {
                    // Yup, so make sure we have room to loop...
                    self.sound.channel_loop_start[channel as usize] = self.mem[loop_data] as u32;
                    loop_data += 1;
                    self.sound.channel_loop_start[channel as usize] <<= 8;
                    self.sound.channel_loop_start[channel as usize] += self.mem[loop_data] as u32;
                    loop_data += 1;
                    self.sound.channel_loop_start[channel as usize] <<= 8;
                    self.sound.channel_loop_start[channel as usize] += self.mem[loop_data] as u32;
                    self.sound.channel_loop_start[channel as usize] <<= 10; // 10 for subsampling
                    if self.sound.channel_loop_start[channel as usize]
                        > self.sound.channel_position_end[channel as usize] - 65536
                    {
                        self.sound.channel_loop_start[channel as usize] =
                            self.sound.channel_position_end[channel as usize] - 65536;
                        if self.sound.channel_loop_start[channel as usize]
                            >= self.sound.channel_position_end[channel as usize]
                        {
                            // Check for overflow...
                            self.sound.channel_loop_start[channel as usize] = 0;
                        }
                    }

                    // Figure out the actual duration...  Convert from 16th seconds...
                    self.sound.channel_total_position_end[channel as usize] =
                        duration as u32 * self.sound.music_tempo as u32;
                    self.sound.channel_fade_start[channel as usize] =
                        (self.sound.channel_total_position_end[channel as usize] * (255 - fade_percent as u32)) >> 8; // Percentage in 256th notation...

                    // Figure out how we fade the left side...
                    if self.sound.channel_volume[channel as usize][LEFT] > 0 {
                        self.sound.channel_fade_step[channel as usize][LEFT] = (self.sound.channel_total_position_end
                            [channel as usize]
                            - self.sound.channel_fade_start[channel as usize])
                            / self.sound.channel_volume[channel as usize][LEFT] as u32;
                    } else {
                        self.sound.channel_fade_step[channel as usize][LEFT] = 0xFFFFFFFF;
                    }
                    self.sound.channel_fade_count[channel as usize][LEFT] =
                        self.sound.channel_fade_step[channel as usize][LEFT];

                    // Same for the right side...
                    if self.sound.channel_volume[channel as usize][RIGHT] > 0 {
                        self.sound.channel_fade_step[channel as usize][RIGHT] = (self.sound.channel_total_position_end
                            [channel as usize]
                            - self.sound.channel_fade_start[channel as usize])
                            / self.sound.channel_volume[channel as usize][RIGHT] as u32;
                    } else {
                        self.sound.channel_fade_step[channel as usize][RIGHT] = 0xFFFFFFFF;
                    }
                    self.sound.channel_fade_count[channel as usize][RIGHT] =
                        self.sound.channel_fade_step[channel as usize][RIGHT];
                } else {
                    if duration == 65535 {
                        // Infinite loop
                        self.sound.channel_loop_start[channel as usize] = self.mem[loop_data] as u32;
                        loop_data += 1;
                        self.sound.channel_loop_start[channel as usize] <<= 8;
                        self.sound.channel_loop_start[channel as usize] += self.mem[loop_data] as u32;
                        loop_data += 1;
                        self.sound.channel_loop_start[channel as usize] <<= 8;
                        self.sound.channel_loop_start[channel as usize] += self.mem[loop_data] as u32;
                        self.sound.channel_loop_start[channel as usize] <<= 10; // 10 for subsampling
                        if self.sound.channel_loop_start[channel as usize]
                            > self.sound.channel_position_end[channel as usize] - 65536
                        {
                            self.sound.channel_loop_start[channel as usize] =
                                self.sound.channel_position_end[channel as usize] - 65536;
                            if self.sound.channel_loop_start[channel as usize]
                                >= self.sound.channel_position_end[channel as usize]
                            {
                                // Check for overflow...
                                self.sound.channel_loop_start[channel as usize] = 0;
                            }
                        }

                        // Figure out the actual duration...  Convert from 16th seconds...
                        self.sound.channel_total_position_end[channel as usize] =
                            self.sound.channel_position_end[channel as usize] << 2;
                        self.sound.channel_fade_start[channel as usize] =
                            self.sound.channel_total_position_end[channel as usize];
                        self.sound.channel_fade_step[channel as usize][LEFT] = 0xFFFFFFFF;
                        self.sound.channel_fade_count[channel as usize][LEFT] =
                            self.sound.channel_fade_step[channel as usize][LEFT];
                        self.sound.channel_fade_step[channel as usize][RIGHT] = 0xFFFFFFFF;
                        self.sound.channel_fade_count[channel as usize][RIGHT] =
                            self.sound.channel_fade_step[channel as usize][RIGHT];
                        self.sound.channel_infinite_loop[channel as usize] = true;
                        self.sound.channel_volume[channel as usize][LEFT] = 0;
                        self.sound.channel_volume[channel as usize][RIGHT] = 0;
                        self.sound.channel_new_volume[channel as usize][LEFT] = 0;
                        self.sound.channel_new_volume[channel as usize][RIGHT] = 0;
                    }
                }
            }
        }
    }

    /// Stops all currently playing sounds
    pub fn sound_reset_channels(&mut self) {
        self.sound.unused_channel_count = 0;
        while self.sound.unused_channel_count < MAX_CHANNEL {
            self.sound.channel_active[self.sound.unused_channel_count as usize] = false;
            self.sound.unused_channel[self.sound.unused_channel_count as usize] = self.sound.unused_channel_count;
            self.sound.unused_channel_count += 1;
        }
    }

    /// This function adds more data to the sound_buffer, and should be called every frame
    /// update...
    pub fn fill_sound_buffer(&mut self) {
        // Clear out the area that just played, so it can be recycled....
        let mixer = self.sound.mixer.clone();
        let mut mixer = mixer.lock().unwrap();
        mixer.volume = self.sound.main_volume;
        let advancement = std::mem::take(&mut mixer.advancement);
        let mut write = mixer.read - advancement;
        let mut value = mixer.read as i32;
        while write as i32 != value {
            mixer.buffer[write as usize] = 0;
            write += 1;
        }

        // Advance sound_buffer_write to be one click ahead of sound_buffer_read
        let sound_buffer_write = mixer.read + BUFFER_SIZE;

        // Go through each channel...
        for channel in 0..MAX_CHANNEL {
            // Looking for active ones...
            let mut left_volume = self.sound.channel_volume[channel as usize][LEFT];
            let mut right_volume = self.sound.channel_volume[channel as usize][RIGHT];
            if self.sound.channel_active[channel as usize] {
                // Pull the delay forward to adjust for the amount of sound we played...
                self.sound.channel_start_delay[channel as usize] -= advancement as i32;
                if self.sound.channel_start_delay[channel as usize] < 0 {
                    self.sound.channel_start_delay[channel as usize] = 0;
                }

                // Write as much of the channel as possible, based on its start_delay
                if self.sound.channel_start_delay[channel as usize] < SOUND_BUFFER_SIZE - BUFFER_SIZE as i32 {
                    // Gradual fade for looped sounds...
                    if self.sound.channel_infinite_loop[channel as usize] {
                        value = self.sound.channel_new_volume[channel as usize][LEFT] as i32 - left_volume as i32;
                        if value > 0 {
                            if value > INFI_LOOP_FADE as i32 {
                                left_volume += INFI_LOOP_FADE;
                            } else {
                                left_volume += value as u8;
                            }
                        } else {
                            if value < -(INFI_LOOP_FADE as i32) {
                                left_volume -= INFI_LOOP_FADE;
                            } else {
                                left_volume += value as u8;
                            }
                        }
                        value = self.sound.channel_new_volume[channel as usize][RIGHT] as i32 - right_volume as i32;
                        if value > 0 {
                            if value > INFI_LOOP_FADE as i32 {
                                right_volume += INFI_LOOP_FADE;
                            } else {
                                right_volume += value as u8;
                            }
                        } else {
                            if value < -(INFI_LOOP_FADE as i32) {
                                right_volume -= INFI_LOOP_FADE;
                            } else {
                                right_volume += value as u8;
                            }
                        }
                        self.sound.channel_volume[channel as usize][LEFT] = left_volume;
                        self.sound.channel_volume[channel as usize][RIGHT] = right_volume;
                        self.sound.channel_new_volume[channel as usize][LEFT] = 0;
                        self.sound.channel_new_volume[channel as usize][RIGHT] = 0;
                    }
                    if left_volume > 0 || right_volume > 0 {
                        // Make stuff easier to type...
                        let read_data = self.sound.channel_data[channel as usize];
                        let mut position = self.sound.channel_position[channel as usize];
                        let position_add = self.sound.channel_position_add[channel as usize];

                        // Figure out the index to write to...
                        write = sound_buffer_write + self.sound.channel_start_delay[channel as usize] as u16;

                        // And the length we need to read...
                        let mut length = (SOUND_BUFFER_SIZE - BUFFER_SIZE as i32) as u16
                            - self.sound.channel_start_delay[channel as usize] as u16;
                        length >>= 1;
                        if (self.sound.channel_total_position_end[channel as usize]
                            - self.sound.channel_total_position[channel as usize])
                            < length as u32
                        {
                            length = self.sound.channel_total_position_end[channel as usize] as u16
                                - self.sound.channel_total_position[channel as usize] as u16;
                        }

                        // Keep writing blocks of sound until we've filled the sound_buffer...
                        let position_end = self.sound.channel_position_end[channel as usize];
                        while length > 0 {
                            // Do we need to do a fade out, or can we write the data the easy way?
                            if self.sound.channel_total_position[channel as usize]
                                > self.sound.channel_fade_start[channel as usize]
                            {
                                // Do a fade out...
                                self.sound.channel_total_position[channel as usize] += length as u32; // Same as incrementing each time...
                                while length > 0 {
                                    // Subsample the RAW data for pitch changes...
                                    value = self.mem.i16(read_data + (position >> 10) * 2) as i32;
                                    position += position_add as u32;
                                    if position >= position_end {
                                        position = self.sound.channel_loop_start[channel as usize];
                                    }
                                    value += self.mem.i16(read_data + (position >> 10) * 2) as i32;
                                    position += position_add as u32;
                                    if position >= position_end {
                                        position = self.sound.channel_loop_start[channel as usize];
                                    }
                                    value += self.mem.i16(read_data + (position >> 10) * 2) as i32;
                                    position += position_add as u32;
                                    if position >= position_end {
                                        position = self.sound.channel_loop_start[channel as usize];
                                    }
                                    value += self.mem.i16(read_data + (position >> 10) * 2) as i32;
                                    value >>= 2;

                                    // Write the left sample...
                                    mixer.buffer[write as usize] += (value * left_volume as i32) >> 8;
                                    write += 1;

                                    // Write the right sample...
                                    mixer.buffer[write as usize] += (value * right_volume as i32) >> 8;
                                    write += 1;

                                    // Fade out the left and right sides, by decrementing the volume...  Do every so often...
                                    self.sound.channel_fade_count[channel as usize][LEFT] -= 1;
                                    if self.sound.channel_fade_count[channel as usize][LEFT] == 0 {
                                        left_volume -= 1;
                                        if left_volume == 255 {
                                            left_volume = 0;
                                        }
                                        self.sound.channel_fade_count[channel as usize][LEFT] =
                                            self.sound.channel_fade_step[channel as usize][LEFT];
                                    }
                                    self.sound.channel_fade_count[channel as usize][RIGHT] -= 1;
                                    if self.sound.channel_fade_count[channel as usize][RIGHT] == 0 {
                                        right_volume -= 1;
                                        if right_volume == 255 {
                                            right_volume = 0;
                                        }
                                        self.sound.channel_fade_count[channel as usize][RIGHT] =
                                            self.sound.channel_fade_step[channel as usize][RIGHT];
                                    }

                                    length -= 1;
                                    position += position_add as u32;
                                    if position >= position_end {
                                        position = self.sound.channel_loop_start[channel as usize];
                                    }
                                }
                                self.sound.channel_total_position[channel as usize] -= length as u32; // Same as incrementing each time...
                                self.sound.channel_volume[channel as usize][LEFT] = left_volume;
                                self.sound.channel_volume[channel as usize][RIGHT] = right_volume;
                            } else {
                                // Write the data...
                                let length_save = length;
                                if length > 64 {
                                    // Need to check every so often for fades...
                                    length = 64;
                                }
                                self.sound.channel_total_position[channel as usize] += length as u32; // Same as incrementing each time...
                                while length > 0 {
                                    // Subsample the RAW data for pitch changes...
                                    value = self.mem.i16(read_data + (position >> 10) * 2) as i32;
                                    position += position_add as u32;
                                    if position >= position_end {
                                        position = self.sound.channel_loop_start[channel as usize];
                                    }
                                    value += self.mem.i16(read_data + (position >> 10) * 2) as i32;
                                    position += position_add as u32;
                                    if position >= position_end {
                                        position = self.sound.channel_loop_start[channel as usize];
                                    }
                                    value += self.mem.i16(read_data + (position >> 10) * 2) as i32;
                                    position += position_add as u32;
                                    if position >= position_end {
                                        position = self.sound.channel_loop_start[channel as usize];
                                    }
                                    value += self.mem.i16(read_data + (position >> 10) * 2) as i32;
                                    value >>= 2;

                                    // Write the left sample...
                                    mixer.buffer[write as usize] += (value * left_volume as i32) >> 8;
                                    write += 1;

                                    // Write the right sample...
                                    mixer.buffer[write as usize] += (value * right_volume as i32) >> 8;
                                    write += 1;

                                    length -= 1;
                                    position += position_add as u32;
                                    if position >= position_end {
                                        position = self.sound.channel_loop_start[channel as usize];
                                    }
                                }
                                self.sound.channel_total_position[channel as usize] -= length as u32; // Same as incrementing each time...
                                if length_save > 64 {
                                    length += length_save - 64;
                                }
                            }
                            if self.sound.channel_total_position[channel as usize]
                                >= self.sound.channel_total_position_end[channel as usize]
                            {
                                if self.sound.channel_infinite_loop[channel as usize] {
                                    // Start the loop over...
                                    self.sound.channel_total_position[channel as usize] = 0;
                                } else {
                                    // Finished playing the sound
                                    self.sound.channel_active[channel as usize] = false;
                                    length = 0;
                                    self.sound.unused_channel[self.sound.unused_channel_count as usize] = channel;
                                    self.sound.unused_channel_count += 1;
                                }
                            }
                        }

                        // Push the delay back, so it plays in correct position next time...
                        self.sound.channel_start_delay[channel as usize] = SOUND_BUFFER_SIZE - BUFFER_SIZE as i32;

                        // Save other information too...
                        self.sound.channel_position[channel as usize] = position;
                    }
                }
            }
        }
    }

    /// This function is called periodically to play new music notes...
    pub fn fill_music(&mut self) {
        let stack = self.mem.enter();
        let loop_data = self.mem.alloca(6); // [u8; 6]

        if self.sound.music_mode != 0 {
            // The music is on, so keep playing notes until we hit the time...
            self.update_music_time();
            let mut time = self.sound.music_time;
            let mut filedata = self.sound.music_file_note;
            filedata += (self.sound.music_next_note as u32) << 3;

            // Get the time for the first note...
            let mut note_time = self.mem[filedata] as i32;
            filedata += 1;
            note_time <<= 8;
            note_time += self.mem[filedata] as i32;
            filedata += 1;
            note_time *= self.sound.music_tempo;
            while note_time < time && self.sound.music_next_note != self.sound.music_num_note {
                // Read data other than time...
                self.mem[loop_data] = self.mem[filedata];
                filedata += 1;
                self.mem[loop_data + 1] = self.mem[filedata];
                filedata += 1;
                let mut instrument = self.mem[filedata] as u16;
                filedata += 1;
                let volume = self.mem[filedata];
                filedata += 1;
                let pitch = self.mem[filedata];
                filedata += 1; // !!!BAD!!! need pitch table...
                let pan = self.mem[filedata];
                filedata += 1;
                instrument <<= 4;
                self.mem[loop_data + 2] = self.mem[self.sound.music_file_instrument + instrument as u32 + 12];
                self.mem[loop_data + 3] = self.mem[self.sound.music_file_instrument + instrument as u32 + 13];
                self.mem[loop_data + 4] = self.mem[self.sound.music_file_instrument + instrument as u32 + 14];
                self.mem[loop_data + 5] = self.mem[self.sound.music_file_instrument + instrument as u32 + 15];
                instrument >>= 4;

                // Play the note...
                self.play_sound(
                    8192 + note_time as u32 - time as u32,
                    self.sound.music_instrument_table[instrument as usize],
                    ((volume as i32 * self.sound.master_music_volume as i32) >> 8) as u8,
                    pan,
                    self.sound.pitch_table[(pitch & (MAX_PITCH - 1)) as usize],
                    loop_data,
                );

                // Read the next note's time...
                self.sound.music_next_note += 1;
                if self.sound.music_next_note != self.sound.music_num_note {
                    note_time = self.mem[filedata] as i32;
                    filedata += 1;
                    note_time <<= 8;
                    note_time += self.mem[filedata] as i32;
                    filedata += 1;
                    note_time *= self.sound.music_tempo;
                }
            }
            if self.sound.music_next_note == self.sound.music_num_note {
                if self.sound.music_mode == MUSIC_ONCE {
                    self.sound.music_mode = MUSIC_STOP;
                } else {
                    self.sound.music_next_note = self.sound.music_first_note;
                    note_time = time - note_time;
                    time = self.mem[loop_data] as i32;
                    time <<= 8;
                    time += self.mem[loop_data + 1] as i32;
                    self.sound.music_time = self.sound.music_intro_time + note_time - time * self.sound.music_tempo;
                }
            }
        }
        self.mem.leave(stack);
    }

    /// This function starts a new song playing...
    pub fn play_music(&mut self, mut filedata: Ptr, mut start_time: u16, mode: u8) {
        self.update_music_time();

        self.sound.music_file_instrument = NULL;
        self.sound.music_file_note = NULL;
        self.sound.music_mode = MUSIC_STOP;
        if filedata != NULL && mode != 0 && self.sound.master_music_volume > 2 {
            // Actually gonna try playing something, so figure out how many instruments there are...
            self.sound.music_mode = mode;
            if let Some(t1) = self.mem.scan_int(filedata) {
                self.sound.music_num_instrument = t1;
            }
            filedata += 16;
            self.sound.music_file_instrument = filedata;

            // Read the tempo...
            self.sound.music_tempo = 100;
            if self.sound.music_num_instrument > 0 {
                self.sound.music_tempo = self.mem[filedata + 9] as i32;
            }
            if self.sound.music_tempo > 0 {
                self.sound.music_tempo = 137813 / self.sound.music_tempo;
            } else {
                self.sound.music_tempo = 1378; // 22khz / 16per sec
            }

            // Build the instrument table...
            let mut instrument: i32 = 0;
            while instrument < self.sound.music_num_instrument {
                self.sound.music_instrument_table[instrument as usize] =
                    self.sdf_find_filetype(filedata, SDF_FILE_IS_RAW);
                if self.sound.music_instrument_table[instrument as usize] != NULL {
                    self.sound.music_instrument_table[instrument as usize] =
                        self.sdf_index_get_data(self.sound.music_instrument_table[instrument as usize]);
                } else {
                    log!("ERROR:  Instrument file {}.RAW couldn't be found", self.mem.str(filedata));
                    self.sound.music_instrument_table[instrument as usize] = NULL;
                }
                filedata += 16;
                instrument += 1;
            }
            while instrument < MAX_INSTRUMENT {
                self.sound.music_instrument_table[instrument as usize] = NULL;
                instrument += 1;
            }

            // Finish up...
            if let Some(t2) = self.mem.scan_int(filedata) {
                self.sound.music_num_note = t2;
            }
            filedata += 16;
            self.sound.music_file_note = filedata;
            self.sound.music_time = 0;

            // Assume we'll play the whole song...
            self.sound.music_first_note = 0;
            self.sound.music_next_note = 0;
            start_time <<= 4;
            self.sound.music_intro_time = start_time as i32 * self.sound.music_tempo;

            // But check to make sure...
            if start_time != 0 {
                // Walk through the notes until we find the start and end locations...
                let mut note: i32 = 0;
                let mut time: u16 = 0;
                while note < self.sound.music_num_note && time < start_time {
                    time = self.mem[filedata] as u16;
                    time <<= 8;
                    time += self.mem[filedata + 1] as u16;
                    filedata += 8;
                    note += 1;
                }
                self.sound.music_first_note = note - 1;
                if mode == MUSIC_ONCE {
                    self.sound.music_next_note = self.sound.music_first_note;
                    self.sound.music_time = self.sound.music_intro_time;
                }
            }
        }
    }
}

// ---- output

/// The part of the sound system that is shared with the audio thread: a ring of samples (left
/// and right in turns), which is filled a bit ahead of where it's being played.
pub struct Mixer {
    /// Has SOUND_BUFFER_SIZE samples, so 16 bit positions wrap around by themselves.
    buffer: Vec<i32>,
    read: u16,
    /// Samples played since the last update.
    advancement: u16,
    volume: u8,
    /// Time that passed since the last update, for the music.
    time: i32,
}

impl Default for Mixer {
    fn default() -> Self {
        Mixer { buffer: vec![0; SOUND_BUFFER_SIZE as usize], read: 0, advancement: 0, volume: 255, time: 0 }
    }
}

impl Mixer {
    /// Gives the next samples to the sound card, clipped to 16 bits.
    pub fn read(&mut self, output: &mut [i16]) {
        for out in output.iter_mut() {
            let mut value = self.buffer[self.read as usize].clamp(-32767, 32767);
            if self.volume != 255 {
                value = (value * self.volume as i32) >> 8;
            }
            *out = value as i16;
            self.read += 1;
        }
        self.advancement += output.len() as u16;
        self.time += output.len() as i32 / 2;
    }
}

impl Game {
    /// This function turns on sound, at 22khz, 16bit, stereo.
    pub fn sound_setup(&mut self) {
        log!("INFO:   Trying to turn on audio");
        self.sound_reset_channels();
        self.sound.main_volume = 255;
        self.sound.master_sfx_volume = 255;
        self.sound.master_music_volume = 255;
        match self.platform.open_audio(self.sound.mixer.clone()) {
            Ok(()) => log!("INFO:   Audio initialized"),
            Err(e) => log!("INFO:     Couldn't turn on audio.  {e}"),
        }
    }
}

impl Game {
    /// Moves the music forward by the time that has been played...
    fn update_music_time(&mut self) {
        self.sound.music_time += std::mem::take(&mut self.sound.mixer.lock().unwrap().time);
    }
}
