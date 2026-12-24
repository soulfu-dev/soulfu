// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const MAX_EXPERIENCE_TYPE: u8 = 8;
pub const EXPERIENCE_GET_NEEDED: u8 = 1;
pub const EXPERIENCE_VIRTUE_COMPASSION: u8 = 2;
pub const MAX_LEVEL: u8 = 10;

pub struct ExperienceState {
    pub level_experience_needed: [u16; 10],
    pub level_badges_needed: [u8; 10],
}

impl Default for ExperienceState {
    fn default() -> Self {
        Self {
            level_experience_needed: [0, 100, 250, 700, 1500, 2500, 4000, 5700, 7700, 10000],
            level_badges_needed: [0, 0, 0, 0, 0, 1, 2, 3, 4, 5],
        }
    }
}

impl Game {
    /// This function gives experience to a character.
    pub fn experience_function_character(
        &mut self,
        mut character: u16,
        mut experience_type: u8,
        mut experience_amount: i16,
        affecting_single_character: bool,
    ) -> u16 {
        // Find the character...
        if character < MAX_CHARACTER
            && experience_type < MAX_EXPERIENCE_TYPE
            && self.object.main_character_on[character as usize] != 0
        {
            // Check some stuff...
            let mut character_data = character_ptr(character as u32);

            // Pass along effect to rider if target character is a mount...
            let rider = self.mem.u16(character_data + 106);
            if rider < MAX_CHARACTER {
                // Don't pass it along if it's a team effect (or rider would be hit twice)
                if self.object.main_character_on[rider as usize] != 0
                    && experience_type != EXPERIENCE_GET_NEEDED
                    && affecting_single_character
                {
                    character = rider;
                    character_data = character_ptr(character as u32);
                }
            }

            // What type?
            if experience_type < EXPERIENCE_VIRTUE_COMPASSION {
                // Really giving experience, not virtue...  Check level...
                // Level 0 characters (monsters) aren't elligible for experience...
                let good_guy = self.mem[character_data + 78] == TEAM_GOOD; // Bad guys don't worry about badges...
                let level = self.mem[character_data + 73];
                if self.mem[character_data + 90] == 255 {
                    // The character has the badge of dilligence...  Let's only give 'em half experience...
                    experience_amount = ((experience_amount as i32 + 1) >> 1) as i16;
                }
                if level > 0 && level < MAX_LEVEL && experience_amount > 0 {
                    // Figure out how much experience is needed for the character's next level...
                    let mut number_of_badges: u8 = 0;
                    for i in 0..5u8 {
                        if self.mem[character_data + (89 + i as u32)] == 255 {
                            number_of_badges += 1;
                        }
                    }
                    let can_level_up =
                        number_of_badges >= self.experience.level_badges_needed[level as usize] || !good_guy;
                    if can_level_up {
                        // Were we really asking for how much we need?
                        if experience_type == EXPERIENCE_GET_NEEDED {
                            return self.experience.level_experience_needed[level as usize];
                        }

                        // Able to gain experience...  So gain it already...
                        // But first modify the amount by our intelligence...
                        let mut intelligence = self.mem[character_data + 88];
                        intelligence = if intelligence > 50 { 50 } else { intelligence };
                        intelligence += 10;
                        experience_amount = (experience_amount as i32 * intelligence as i32 / 25) as i16;
                        if affecting_single_character && experience_amount == 0 {
                            experience_amount += 1;
                        }
                        self.mem
                            .set_u16(character_data + 70, self.mem.u16(character_data + 70) + experience_amount as u16);

                        // Check for level ups...
                        if self.mem.u16(character_data + 70) >= self.experience.level_experience_needed[level as usize]
                        {
                            // Character leveled up...  Reset experience to start of level...
                            self.mem
                                .set_u16(character_data + 70, self.experience.level_experience_needed[level as usize]);
                            self.mem[character_data + 73] = level + 1;
                            if self.engine.paying_customer != 0 {
                                // Paying customers get 5 stat points per level...
                                self.mem[character_data + 74] += 5;
                            } else {
                                // Demo players only get 2 stat points per level...
                                self.mem[character_data + 74] += 2;
                            }
                            if self.mem[character_data + 74] > 100 {
                                self.mem[character_data + 74] = 100;
                            }

                            // Run the level up event...
                            let backup_data = self.script.current_object_data;
                            let backup_item = self.script.current_object_item;
                            self.mem[character_data + 67] = EVENT_LEVEL_UP;
                            self.fast_run_script(
                                self.object.main_character_script_start[character as usize],
                                FAST_FUNCTION_EVENT,
                                character_data,
                            );
                            self.script.current_object_item = backup_item;
                            self.script.current_object_data = backup_data;
                        }
                    }
                }
            } else {
                // Giving virtue to the character...
                // Make sure we don't have a badge already...
                experience_type += 87; // Offset into character data...
                if self.mem[character_data + experience_type as u32] != 255 {
                    // The character doesn't have this badge yet...
                    experience_amount += self.mem[character_data + experience_type as u32] as i16;
                    experience_amount = if experience_amount < 0 { 0 } else { experience_amount };
                    experience_amount = if experience_amount > 100 { 100 } else { experience_amount };
                    self.mem[character_data + experience_type as u32] = experience_amount as u8;
                }
            }
        }
        65535
    }
}
