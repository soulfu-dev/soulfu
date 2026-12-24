// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const CHARACTER: u8 = 0; // Object types...
pub const PARTICLE: u8 = 1;
pub const WINDOW: u8 = 2;
pub const CHARACTER_SIZE: i32 = 616; // The number of bytes for a character's data
pub const PARTICLE_SIZE: i32 = 88; // The number of bytes for a particle's data
pub const MAX_WINDOW: u32 = 16; // The maximum number of windows a machine can have open
pub const WINDOW_SIZE: i32 = 616; // The number of bytes for a window's data
pub const MAX_PROPERTY: i32 = 256; // Must be 256...  Or else script props need to have 2 byte extensions...

pub struct ObjectState {
    pub global_spawn_owner: u16,
    pub global_spawn_target: u16,
    pub global_spawn_team: u8,
    pub global_spawn_subtype: u8,
    pub global_spawn_class: u8,
    pub main_character_script_start: [Ptr; 128],
    pub main_particle_script_start: [Ptr; 4096],
    pub main_window_script_start: [Ptr; 16],
    /// F or I or others...
    pub property_type: [u8; 256],
    /// Offset of data for this property
    pub property_offset: [u16; 256],
    /// The number of registered properties
    pub obj_num_property: i32,
    pub main_character_on: [u8; 128],
    pub main_character_reserve_on: [u8; 128],
    pub main_particle_on: [u8; 4096],
    pub main_unused_window: [u16; 16],
    pub main_window_order: [u16; 16],
    pub main_unused_character_count: u16,
    pub main_unused_particle_count: u16,
    pub main_unused_window_count: u16,
    pub main_used_window_count: u16,
    pub main_window_poof_count: u16,
    pub promotion_buffer: [u16; 16],
    pub promotion_count: u16,
}

impl Default for ObjectState {
    fn default() -> Self {
        Self {
            global_spawn_owner: MAX_CHARACTER,
            global_spawn_target: MAX_CHARACTER,
            global_spawn_team: 0,
            global_spawn_subtype: 0,
            global_spawn_class: 255,
            main_character_script_start: [NULL; 128],
            main_particle_script_start: [NULL; 4096],
            main_window_script_start: [NULL; 16],
            property_type: [0; 256],
            property_offset: [0; 256],
            obj_num_property: 0,
            main_character_on: [0; 128],
            main_character_reserve_on: [0; 128],
            main_particle_on: [0; 4096],
            main_unused_window: [0; 16],
            main_window_order: [0; 16],
            main_unused_character_count: 0,
            main_unused_particle_count: 0,
            main_unused_window_count: 0,
            main_used_window_count: 0,
            main_window_poof_count: 0,
            promotion_buffer: [0; 16],
            promotion_count: 0,
        }
    }
}

impl Game {
    /// This function resets all of the lists for spawning objects
    pub fn obj_setup(&mut self) {
        // Character list...
        for i in 0..MAX_CHARACTER {
            self.object.main_character_on[i as usize] = 0;
            self.object.main_character_reserve_on[i as usize] = 0;
        }
        self.object.main_unused_character_count = MAX_CHARACTER;

        // Particle list...
        for i in 0..MAX_PARTICLE {
            self.object.main_particle_on[i as usize] = 0;
        }
        self.object.main_unused_particle_count = MAX_PARTICLE;

        // Window list...
        for i in 0..MAX_WINDOW as u16 {
            self.object.main_unused_window[i as usize] = i;
        }
        self.object.main_unused_window_count = MAX_WINDOW as u16;
        self.object.main_used_window_count = 0;
    }

    /// This function searches the index for a RUN file that starts at file_start, and fills
    /// in the file_name if it finds one.  Fills in 0 if not.
    pub fn obj_get_script_name(&mut self, file_start: Ptr, file_name: Ptr) {
        for i in 0..self.datafile.sdf_num_files {
            let index = self.datafile.sdf_index + ((i as u32) << 4);

            let file_type = self.mem[index + 4] & 15;
            if file_type == SDF_FILE_IS_RUN {
                let data = self.sdf_index_get_data(index);
                if data == file_start {
                    if self.mem.strcmp(index + 8, "GENERIC") == 0 {
                        return;
                    }
                    self.mem.copy(file_name, index + 8, 8);
                    return;
                }
            }
        }
        self.mem[file_name] = 0;
    }

    /// This function spawns an object (CHARACTER, PARTICLE, or WINDOW) in the current_room.
    /// If we've run out of that type of object, the function returns NULL and doesn't spawn.
    /// Otherwise, it should return a pointer to the object's data (within the main arrays).
    /// If force_index is less than MAX_(whatever), that object number should be used instead
    /// of automagically assigning one...
    pub fn obj_spawn(
        &mut self,
        type_: u8,
        x: f32,
        y: f32,
        mut z: f32,
        script_file_start: Ptr,
        force_index: u16,
    ) -> Ptr {
        // Stuff for setting team & owner & target on spawn...
        let new_team = self.object.global_spawn_team;
        let new_owner = self.object.global_spawn_owner;
        let new_target = self.object.global_spawn_target;
        let new_subtype = self.object.global_spawn_subtype;
        let new_class = self.object.global_spawn_class;
        self.object.global_spawn_owner = MAX_CHARACTER;
        self.object.global_spawn_target = MAX_CHARACTER;
        self.object.global_spawn_team = 0;
        self.object.global_spawn_subtype = 0;
        self.object.global_spawn_class = 255;
        let mut i: u16;

        if script_file_start != NULL {
            match type_ {
                CHARACTER => {
                    if force_index < MAX_CHARACTER {
                        // Use a specific character slot...
                        i = force_index;
                        if self.object.main_character_on[i as usize] == 0 {
                            self.object.main_unused_character_count -= 1;
                        }
                    } else if self.object.main_unused_character_count > 0 {
                        // Search for an empty character slot...
                        i = MAX_CHARACTER - 1;
                        while self.object.main_character_on[i as usize] != 0
                            || self.object.main_character_reserve_on[i as usize] != 0
                        {
                            if i == 0 {
                                // This shouldn't happen...
                                return NULL;
                            }
                            i -= 1;
                        }
                        self.object.main_unused_character_count -= 1;
                    } else {
                        // No character slots left...
                        return NULL;
                    }

                    // At this point, i should be the correct index to use for this object...
                    self.character.temp_character_bone_frame[i as usize] = NULL;
                    let floor_z = self.room_heightmap_height_slow(self.common.roombuffer, x, y);
                    if z < floor_z {
                        z = floor_z;
                    }
                    self.object.main_character_on[i as usize] = 1;
                    self.mem.set_f32(character_ptr(i as u32), x);
                    self.mem.set_f32(character_ptr(i as u32) + 4, y);
                    self.mem.set_f32(character_ptr(i as u32) + 8, z);
                    // Load default data...
                    self.mem.set_f32(character_ptr(i as u32) + 12, x);
                    self.mem.set_f32(character_ptr(i as u32) + 16, y);
                    self.mem.set_f32(character_ptr(i as u32) + 20, z);
                    self.mem.set_f32(character_ptr(i as u32) + 24, 0.0);
                    self.mem.set_f32(character_ptr(i as u32) + 28, 0.0);
                    self.mem.set_f32(character_ptr(i as u32) + 32, 0.0);
                    self.mem.set_u32(character_ptr(i as u32) + 36, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 40, 0);
                    self.mem.set_f32(character_ptr(i as u32) + 44, floor_z);
                    self.mem.set_u32(character_ptr(i as u32) + 48, 0);
                    self.mem[character_ptr(i as u32) + 48] = 255; // Flatness
                    self.mem[character_ptr(i as u32) + 49] = 0; // Drown Timer
                    self.mem[character_ptr(i as u32) + 50] = 255; // Last waypoint
                    self.mem[character_ptr(i as u32) + 51] = 255; // Next waypoint
                    self.mem.set_u32(character_ptr(i as u32) + 52, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 56, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 60, 0);
                    self.mem.set_u16(character_ptr(i as u32) + 62, i); // Target = self...
                    self.mem[character_ptr(i as u32) + 64] = NO_BONE;
                    self.mem[character_ptr(i as u32) + 65] = ACTION_STAND;
                    self.mem[character_ptr(i as u32) + 66] = ACTION_STAND;
                    self.mem[character_ptr(i as u32) + 67] = 0;
                    self.mem.set_u32(character_ptr(i as u32) + 68, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 72, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 76, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 80, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 84, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 88, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 92, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 96, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 100, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 104, 0);

                    self.mem.set_f32(character_ptr(i as u32) + 108, 1.0);
                    self.mem.set_f32(character_ptr(i as u32) + 112, 0.0);
                    self.mem.set_f32(character_ptr(i as u32) + 116, 0.0);
                    self.mem.set_f32(character_ptr(i as u32) + 120, 0.0);
                    self.mem.set_f32(character_ptr(i as u32) + 124, 1.0);
                    self.mem.set_f32(character_ptr(i as u32) + 128, 0.0);
                    self.mem.set_f32(character_ptr(i as u32) + 132, 0.0);
                    self.mem.set_f32(character_ptr(i as u32) + 136, 0.0);
                    self.mem.set_f32(character_ptr(i as u32) + 140, 1.0);

                    self.mem.set_u32(character_ptr(i as u32) + 144, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 148, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 152, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 156, 0);

                    self.mem.set_f32(character_ptr(i as u32) + 160, 1.0);
                    self.mem.set_u32(character_ptr(i as u32) + 164, 0);
                    self.mem.set_f32(character_ptr(i as u32) + 168, 0.0);
                    self.mem.set_u32(character_ptr(i as u32) + 172, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 176, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 180, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 184, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 188, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 192, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 196, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 200, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 204, 0);
                    self.mem.set_u32(character_ptr(i as u32) + 208, 0);
                    self.mem.set_f32(character_ptr(i as u32) + 212, 0.95); // Default flying friction...
                    self.mem[character_ptr(i as u32) + 216] = 0; // Enchant flags...

                    self.mem[character_ptr(i as u32) + 204] = new_class; // Character class
                    self.mem[character_ptr(i as u32) + 206] = 255; // Brightness
                    self.mem[character_ptr(i as u32) + 79] = 255; // Alpha
                    self.mem[character_ptr(i as u32) + 175] = 5; // Height

                    // Fill in owner, target and team...
                    self.mem.set_u16(character_ptr(i as u32) + 76, new_owner);
                    self.mem.set_u16(character_ptr(i as u32) + 62, new_target);
                    self.mem[character_ptr(i as u32) + 78] = new_team;

                    // Clear out inventory & equipment...
                    let mut j: u16 = 224;
                    while j < 252 {
                        self.mem.set_u32(character_ptr(i as u32) + j as u32, 0);
                        j += 4;
                    }

                    // Default to no rider/mount...
                    self.mem.set_u16(character_ptr(i as u32) + 106, 65535); // self.rider
                    self.mem.set_u16(character_ptr(i as u32) + 164, 65535); // self.mount

                    // Fill in subtype (equipment colors 0 & 1...)
                    self.mem[character_ptr(i as u32) + 240] = new_subtype;

                    // Fill in mana cost (so players without mana can buy it with stat points...)
                    self.mem[character_ptr(i as u32) + 217] = 5;

                    // Clear out model assigns (each 24-byte model slot stores file numbers, not pointers)
                    j = 256;
                    while j < 616 {
                        self.mem.fill(character_ptr(i as u32) + j as u32, 0, 24);
                        j += 24;
                    }

                    // Clear the object spawn number...
                    self.mem[character_ptr(i as u32) + 249] = 255;

                    // Clear the remote index & IP Address...
                    self.mem[character_ptr(i as u32) + 250] = 0; // Remote index
                    self.mem[character_ptr(i as u32) + 252] = 0;
                    self.mem[character_ptr(i as u32) + 253] = 0;
                    self.mem[character_ptr(i as u32) + 254] = 0;
                    self.mem[character_ptr(i as u32) + 255] = 0;

                    self.object.main_character_script_start[i as usize] = script_file_start;
                    self.obj_get_script_name(
                        self.object.main_character_script_start[i as usize],
                        MAIN_CHARACTER_SCRIPT_NAME + i as u32 * 8,
                    );
                    self.mem[character_ptr(i as u32) + 251] =
                        self.network_find_script_index(MAIN_CHARACTER_SCRIPT_NAME + i as u32 * 8);
                    self.fast_run_script(script_file_start, FAST_FUNCTION_SPAWN, character_ptr(i as u32));
                    return character_ptr(i as u32);
                }
                PARTICLE => {
                    if force_index < MAX_PARTICLE {
                        // Use a specific particle slot...
                        i = force_index;
                        if self.object.main_particle_on[i as usize] == 0 {
                            self.object.main_unused_particle_count -= 1;
                        }
                    } else if self.object.main_unused_particle_count > 0 {
                        // Search for an empty particle slot...
                        i = MAX_PARTICLE - 1;
                        while self.object.main_particle_on[i as usize] != 0 {
                            if i == 0 {
                                // This shouldn't happen...
                                return NULL;
                            }
                            i -= 1;
                        }
                        self.object.main_unused_particle_count -= 1;
                    } else {
                        // No particle slots left...
                        return NULL;
                    }

                    // At this point, i should be the correct index to use for this object...
                    self.object.main_particle_on[i as usize] = 1;
                    self.mem.set_f32(particle_ptr(i as u32), x);
                    self.mem.set_f32(particle_ptr(i as u32) + 4, y);
                    self.mem.set_f32(particle_ptr(i as u32) + 8, z);
                    // Load default data...
                    self.mem.set_f32(particle_ptr(i as u32) + 12, x);
                    self.mem.set_f32(particle_ptr(i as u32) + 16, y + 0.0001);
                    self.mem.set_f32(particle_ptr(i as u32) + 20, z);
                    self.mem.set_f32(particle_ptr(i as u32) + 24, 0.0);
                    self.mem.set_f32(particle_ptr(i as u32) + 28, 0.0);
                    self.mem.set_f32(particle_ptr(i as u32) + 32, 0.0);
                    self.mem.set_f32(particle_ptr(i as u32) + 36, 1.0);
                    self.mem.set_f32(particle_ptr(i as u32) + 40, 1.0);
                    self.mem.set_u32(particle_ptr(i as u32) + 44, 0);
                    self.mem.set_u32(particle_ptr(i as u32) + 48, 0);
                    self.mem.set_u32(particle_ptr(i as u32) + 52, 0);
                    self.mem.set_u32(particle_ptr(i as u32) + 56, 0);
                    self.mem.set_u32(particle_ptr(i as u32) + 60, 0);
                    self.mem.set_u32(particle_ptr(i as u32) + 64, 0);
                    self.mem.set_u32(particle_ptr(i as u32) + 68, 0);
                    self.mem.set_u32(particle_ptr(i as u32) + 72, 0);
                    self.mem.set_f32(particle_ptr(i as u32) + 80, 0.0);
                    self.mem.set_u32(particle_ptr(i as u32) + 84, 0);
                    self.mem[particle_ptr(i as u32) + 84] = 1; // Just spawn'd...
                    self.mem.set_u16(particle_ptr(i as u32) + 86, MAX_CHARACTER); // Who it's stuck to...

                    // Default tint color to white
                    self.mem[particle_ptr(i as u32) + 48] = 255; // Red
                    self.mem[particle_ptr(i as u32) + 49] = 255; // Green
                    self.mem[particle_ptr(i as u32) + 50] = 255; // Blue
                    self.mem[particle_ptr(i as u32) + 79] = 255; // Alpha

                    // Default damage type...
                    self.mem[particle_ptr(i as u32) + 66] = 15; // No flags, type 15

                    // Fill in owner, target and team...
                    self.mem.set_u16(particle_ptr(i as u32) + 76, new_owner);
                    self.mem.set_u16(particle_ptr(i as u32) + 62, new_target);
                    self.mem[particle_ptr(i as u32) + 78] = new_team;

                    self.object.main_particle_script_start[i as usize] = script_file_start;
                    self.fast_run_script(script_file_start, FAST_FUNCTION_SPAWN, particle_ptr(i as u32));

                    return particle_ptr(i as u32);
                }
                WINDOW if self.object.main_unused_window_count > 0 => {
                    self.object.main_unused_window_count -= 1;
                    i = self.object.main_unused_window[self.object.main_unused_window_count as usize];
                    self.object.main_window_order[self.object.main_used_window_count as usize] = i;
                    self.object.main_used_window_count += 1;
                    self.mem.set_f32(window_ptr(i as u32), x);
                    self.mem.set_f32(window_ptr(i as u32) + 4, y);
                    self.mem.set_f32(window_ptr(i as u32) + 8, z);
                    self.mem.set_u16(window_ptr(i as u32) + 220, MAX_CHARACTER);

                    // Clear out inventory & equipment...
                    let mut j: u16 = 224;
                    while j < 252 {
                        self.mem.set_u32(character_ptr(i as u32) + j as u32, 0);
                        j += 4;
                    }

                    // Clear out model assigns...
                    j = 256;
                    while j < 616 {
                        self.mem.set_u32(character_ptr(i as u32) + j as u32, NULL);
                        j += 24;
                    }

                    self.object.main_window_script_start[i as usize] = script_file_start;
                    j = self.object.main_unused_window_count;
                    self.fast_run_script(script_file_start, FAST_FUNCTION_SPAWN, window_ptr(i as u32));
                    if self.object.main_unused_window_count > j {
                        // Window poofed in its Spawn() script...
                        self.object.main_window_poof_count -= 1;
                    }
                    return window_ptr(i as u32);
                }
                _ => {}
            }
        }
        NULL
    }

    /// This function destroys an object that had been previously spawned, and shuffles
    /// around the data accordingly...
    pub fn obj_destroy(&mut self, object_data: Ptr) {
        if object_data >= particle_ptr(0) && object_data <= particle_ptr(MAX_PARTICLE as u32 - 1) {
            // It's a particle, so destroy it...
            let mut i = (object_data - particle_ptr(0)) as i32 / PARTICLE_SIZE;
            i &= MAX_PARTICLE as i32 - 1;
            if self.object.main_particle_on[i as usize] != 0 {
                self.object.main_unused_particle_count += 1;
                self.object.main_particle_on[i as usize] = 0;
            }
        } else if object_data >= character_ptr(0) && object_data <= character_ptr(MAX_CHARACTER as u32 - 1) {
            // It's a character, so destroy it...
            let mut i = (object_data - character_ptr(0)) as i32 / CHARACTER_SIZE;
            i &= MAX_CHARACTER as i32 - 1;
            if self.object.main_character_on[i as usize] != 0 {
                self.object.main_character_on[i as usize] = 0;
                if self.object.main_character_reserve_on[i as usize] == 0 {
                    self.object.main_unused_character_count += 1;
                }

                // Destroy all of the particles that are stuck to this character...
                for j in 0..MAX_PARTICLE as i32 {
                    if self.object.main_particle_on[j as usize] != 0
                        && self.mem.u16(particle_ptr(j as u32) + 60) & PART_STUCK_ON != 0
                        && self.mem.u16(particle_ptr(j as u32) + 86) as i32 == i
                    {
                        self.object.main_unused_particle_count += 1;
                        self.object.main_particle_on[j as usize] = 0;
                    }
                }
            }
        } else if object_data >= window_ptr(0) && object_data <= window_ptr(MAX_WINDOW - 1) {
            // It's a window, so destroy it...
            let i = (object_data - window_ptr(0)) as i32 / WINDOW_SIZE;
            self.object.main_unused_window[self.object.main_unused_window_count as usize] = i as u16;
            self.object.main_unused_window_count += 1;
            // Remove the window from the display order
            let mut refresh_script_already_ran = true;
            let mut j: i32 = 0;
            while j < self.object.main_used_window_count as i32 && self.object.main_window_order[j as usize] as i32 != i
            {
                if window_ptr(self.object.main_window_order[j as usize] as u32) == self.script.current_object_data {
                    // The poof'd window comes after the current window...  That means we
                    // didn't run its refresh() script yet, and don't need to count it
                    // as being poof'd...
                    refresh_script_already_ran = false;
                }
                j += 1;
            }
            if refresh_script_already_ran {
                self.object.main_window_poof_count += 1;
            }
            self.object.main_used_window_count -= 1;
            while j < self.object.main_used_window_count as i32 {
                self.object.main_window_order[j as usize] = self.object.main_window_order[j as usize + 1];
                j += 1;
            }
        }
    }

    /// This function poofs all of the objects of a given type...
    pub fn obj_poof_all(&mut self, type_: u8) {
        if type_ == CHARACTER {
            for i in 0..MAX_CHARACTER {
                self.object.main_character_on[i as usize] = 0;
                self.object.main_character_reserve_on[i as usize] = 0;
            }
            self.object.main_unused_character_count = MAX_CHARACTER;

            // Turn off all local player controls...
            for i in 0..MAX_LOCAL_PLAYER as u16 {
                self.mem.set_u16(LOCAL_PLAYER_CHARACTER + i as u32 * 2, MAX_CHARACTER);
            }
        }
        if type_ == PARTICLE {
            for i in 0..MAX_PARTICLE {
                self.object.main_particle_on[i as usize] = 0;
            }
            self.object.main_unused_particle_count = MAX_PARTICLE;
        }
        // Don't bother with windows...
    }

    /// This function puts a given window at the very top of the window_order.
    pub fn promote_window(&mut self, window: i32) {
        let mut i: i32 = 0;
        while i < self.object.main_used_window_count as i32
            && self.object.main_window_order[i as usize] as i32 != window
        {
            i += 1;
        }
        if i < self.object.main_used_window_count as i32 {
            // We found the given window in the current list, so remove it by moving everything
            // else back a slot...
            self.object.main_used_window_count -= 1;
            while i < self.object.main_used_window_count as i32 {
                self.object.main_window_order[i as usize] = self.object.main_window_order[i as usize + 1];
                i += 1;
            }
            self.object.main_window_order[self.object.main_used_window_count as usize] = window as u16;
            self.object.main_used_window_count += 1;
        }
    }

    /// This function clears out our properties
    pub fn obj_reset_property(&mut self) {
        self.object.obj_num_property = 0;
    }

    /// This function registers a new property index...  The x in window.x for example.
    /// Tag is the name of the property, type is F or I or something, offset is the
    /// location of the data for this property relative to the start of the object's
    /// data (and is stored in ASCII text... "202" not the number 202).
    pub fn obj_add_property(&mut self, tag: Ptr, mut type_: u8, offset: Ptr) {
        if self.object.obj_num_property < MAX_PROPERTY {
            // Copy the name
            let mut i: i32 = 0;
            while i < 8 {
                self.mem[PROPERTY_TOKEN + self.object.obj_num_property as u32 * 8 + i as u32] =
                    self.mem[tag + i as u32];
                i += 1;
            }
            self.mem[PROPERTY_TOKEN + self.object.obj_num_property as u32 * 8 + 7] = 0;

            // Copy the type (auto-promote file pointer properties on 64-bit)
            if type_ == b'I' && (self.mem.strcmp(tag, "IMAGE") == 0 || self.mem.strcmp(tag, "IMAGE2") == 0) {
                type_ = b'P';
            }
            self.object.property_type[self.object.obj_num_property as usize] = type_;

            // Copy the offset
            if let Some(t1) = self.mem.scan_int(offset) {
                i = t1;
            }
            self.object.property_offset[self.object.obj_num_property as usize] = i as u16;
            self.object.obj_num_property += 1;
        }
    }

    /// This function returns the index of the first property that matches token.  If there
    /// aren't any matches, it returns -1.
    pub fn obj_get_property(&self, token: Ptr) -> i32 {
        // Check each define...
        for i in 0..self.object.obj_num_property {
            if self.mem.strcmp(token, PROPERTY_TOKEN + i as u32 * 8) == 0 {
                return i;
            }
        }
        -1
    }

    /// This function gets an 8 character filename for each object's script.
    pub fn obj_recompile_start(&mut self) {
        // Do all windows
        for i in 0..self.object.main_used_window_count as i32 {
            let object = self.object.main_window_order[i as usize] as i32;
            self.obj_get_script_name(
                self.object.main_window_script_start[object as usize],
                MAIN_WINDOW_SCRIPT_NAME + object as u32 * 8,
            );
        }

        // Do all particles
        for i in 0..MAX_PARTICLE as i32 {
            if self.object.main_particle_on[i as usize] != 0 {
                self.obj_get_script_name(
                    self.object.main_particle_script_start[i as usize],
                    MAIN_PARTICLE_SCRIPT_NAME + i as u32 * 8,
                );
            }
        }

        // Do all characters
        for i in 0..MAX_CHARACTER as i32 {
            if self.object.main_character_on[i as usize] != 0 || self.object.main_character_reserve_on[i as usize] != 0
            {
                self.obj_get_script_name(
                    self.object.main_character_script_start[i as usize],
                    MAIN_CHARACTER_SCRIPT_NAME + i as u32 * 8,
                );
            }
        }
    }

    /// This function fills in the script_start for each object, based on the filename we
    /// found earlier.
    pub fn obj_recompile_end(&mut self) {
        // Do all windows
        let mut i: i32 = 0;
        while i < self.object.main_used_window_count as i32 {
            let object = self.object.main_window_order[i as usize] as i32;
            let mut index = self.sdf_find_filetype(MAIN_WINDOW_SCRIPT_NAME + object as u32 * 8, SDF_FILE_IS_RUN);
            if index != NULL {
                self.object.main_window_script_start[object as usize] = self.sdf_index_get_data(index);
            } else {
                // Try to use a generic script, so we don't have to respawn...
                // Generic is handled in the _start function, so the script doesn't get lost...
                index = self.sdf_find_filetype("GENERIC", SDF_FILE_IS_RUN);
                if index != NULL {
                    self.object.main_window_script_start[object as usize] = self.sdf_index_get_data(index);
                } else {
                    self.obj_destroy(window_ptr(object as u32));
                    i -= 1;
                }
            }
            i += 1;
        }

        // Do all particles
        i = 0;
        while i < MAX_PARTICLE as i32 {
            if self.object.main_particle_on[i as usize] != 0 {
                let mut index = self.sdf_find_filetype(MAIN_PARTICLE_SCRIPT_NAME + i as u32 * 8, SDF_FILE_IS_RUN);
                if index != NULL {
                    self.object.main_particle_script_start[i as usize] = self.sdf_index_get_data(index);
                } else {
                    // Try to use a generic script, so we don't have to respawn...
                    // Generic is handled in the _start function, so the script doesn't get lost...
                    index = self.sdf_find_filetype("GENERIC", SDF_FILE_IS_RUN);
                    if index != NULL {
                        self.object.main_particle_script_start[i as usize] = self.sdf_index_get_data(index);
                    } else {
                        self.obj_destroy(particle_ptr(i as u32));
                        i -= 1;
                    }
                }
            }
            i += 1;
        }

        // Do all characters
        i = 0;
        while i < MAX_CHARACTER as i32 {
            if self.object.main_character_on[i as usize] != 0 {
                let mut index = self.sdf_find_filetype(MAIN_CHARACTER_SCRIPT_NAME + i as u32 * 8, SDF_FILE_IS_RUN);
                if index != NULL {
                    self.object.main_character_script_start[i as usize] = self.sdf_index_get_data(index);
                } else {
                    // Try to use a generic script, so we don't have to respawn...
                    // Generic is handled in the _start function, so the script doesn't get lost...
                    index = self.sdf_find_filetype("GENERIC", SDF_FILE_IS_RUN);
                    if index != NULL {
                        self.object.main_character_script_start[i as usize] = self.sdf_index_get_data(index);
                    } else {
                        self.obj_destroy(character_ptr(i as u32));
                        i -= 1;
                    }
                }
            }
            i += 1;
        }
    }
}
