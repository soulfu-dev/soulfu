// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const MAX_DAMAGE_TYPE: i32 = 7;
pub const DAMAGE_ACID: usize = 2;
pub const DAMAGE_WOUND: u8 = 6;

pub struct DamageState {
    pub pnumber_file: Ptr,
    pub global_damage_amount: i16,
    pub damage_color_rgb: [[u8; 3]; 7],
    pub global_attack_spin: u16,
    pub global_attacker: u16,
    pub global_defense_rating: [i8; 7],
}

impl Default for DamageState {
    fn default() -> Self {
        Self {
            pnumber_file: NULL,
            global_damage_amount: 0,
            damage_color_rgb: [
                [200, 0, 0],
                [200, 0, 0],
                [117, 214, 0],
                [255, 128, 0],
                [142, 255, 255],
                [255, 255, 0],
                [200, 0, 0],
            ],
            global_attack_spin: 0,
            global_attacker: MAX_CHARACTER,
            global_defense_rating: [0; 7],
        }
    }
}

impl Game {
    /// Sets up stuff for damaging characters...
    pub fn damage_setup(&mut self) {
        self.damage.pnumber_file = self.sdf_find_filetype("PNUMBER", SDF_FILE_IS_RUN);
        if self.damage.pnumber_file != NULL {
            self.damage.pnumber_file = self.sdf_index_get_data(self.damage.pnumber_file);
        }
    }

    /// This function does damage to a character.
    pub fn damage_character(
        &mut self,
        character: u16,
        damage_type: u8,
        mut damage_amount: u16,
        mut wound_amount: u16,
        attacker_team: u8,
    ) {
        let mut spawn_xyz: [f32; 3] = [0.0; 3];

        // Find the character...
        if character < MAX_CHARACTER
            && damage_type < MAX_DAMAGE_TYPE as u8
            && self.object.main_character_on[character as usize] != 0
        {
            // Make sure script doesn't blow up...
            let backup_data = self.script.current_object_data;
            let backup_item = self.script.current_object_item;
            let character_data = character_ptr(character as u32);
            let friendly_fire =
                attacker_team == self.mem[character_data + 78] || self.mem[character_data + 78] == TEAM_NEUTRAL;
            // Neutral characters are able to damage others because explodie barrels need to
            // deal damage...
            let start_hits = self.mem[character_data + 82];

            // Do the damage...  Reduce amounts by defense...  Tap wounds...
            let mut resistance = self.mem[character_data + (97 + damage_type as u32)] as i8;
            if resistance < 0 {
                // Character is susceptible to damage...  Character takes an extra point
                // for a point, up to the limit marked by the resistance...
                resistance = -resistance;
                damage_amount = if damage_amount as i32 > resistance as i32 {
                    damage_amount + resistance as u16
                } else {
                    damage_amount << 1
                };
            } else {
                // Character resists damage...  Damage amount is reduced by the resistance
                // amount.
                damage_amount =
                    if damage_amount as i32 > resistance as i32 { damage_amount - resistance as u16 } else { 0 };
            }
            resistance = self.mem[character_data + 103] as i8;
            if resistance < 0 {
                // Character is susceptible to wounding...  Character takes an extra point
                // for a point, up to the limit marked by the resistance...
                resistance = -resistance;
                wound_amount = if wound_amount as i32 > resistance as i32 {
                    wound_amount + resistance as u16
                } else {
                    wound_amount << 1
                };
            } else {
                // Character resists wounding...  Wound amount is reduced by the resistance
                // amount.
                wound_amount =
                    if wound_amount as i32 > resistance as i32 { wound_amount - resistance as u16 } else { 0 };
            }

            // Modify damage for petrification...
            if self.mem.u16(character_data + 42) > 0 {
                damage_amount >>= 1;
            }
            // Apply damage...
            if friendly_fire {
                if self.mem[character_data + 78] == TEAM_NEUTRAL
                    && self.mem.u16(character_data + 60) & CHAR_CAN_BE_MOUNTED == 0
                {
                    // Friendly fire against neutral target (that isn't a mount)...  Don't lower hits below half of max...
                    damage_amount += wound_amount; // No wound damage...
                    let mut min_hits = self.mem[character_data + 80] >> 1;
                    if min_hits == 0 {
                        // Should never kill...
                        min_hits += 1;
                    }
                    if self.mem[character_data + 82] < min_hits {
                        // Hmmm...  That's weird...  Let's not do anything...
                    } else {
                        let temp = self.mem[character_data + 82] as i16 - damage_amount as i16;
                        self.mem[character_data + 82] = temp as u8;
                        if temp < min_hits as i16 {
                            self.mem[character_data + 82] = min_hits;
                        }
                    }
                }
            } else {
                // Apply normal damage...
                self.mem[character_data + 82] = if self.mem[character_data + 82] as u16 > damage_amount {
                    self.mem[character_data + 82] - damage_amount as u8
                } else {
                    0
                };
            }

            // Apply wound damage...
            if !friendly_fire {
                self.mem[character_data + 82] = if self.mem[character_data + 82] as u16 > wound_amount {
                    self.mem[character_data + 82] - wound_amount as u8
                } else {
                    0
                };
                if (self.mem[character_data + 81] as i32 + wound_amount as i32) < self.mem[character_data + 80] as i32 {
                    self.mem[character_data + 81] += wound_amount as u8;
                } else {
                    self.mem[character_data + 81] = self.mem[character_data + 80];
                }
            }

            // Spawn the bouncing number particle, but only for things that aren't invincible (255 max hits)
            if self.mem[character_data + 80] < 255 {
                // Okay to spawn it...
                if self.damage.pnumber_file != NULL && damage_type != DAMAGE_WOUND {
                    damage_amount = start_hits as u16 - self.mem[character_data + 82] as u16;
                    self.damage.global_damage_amount = damage_amount as i16;
                    spawn_xyz[X] = self.mem.f32(character_data);
                    spawn_xyz[Y] = self.mem.f32(character_data + 4);
                    spawn_xyz[Z] =
                        self.mem.f32(character_data + 8) + (self.mem[character_data + 175] as i32 - 1) as f32;

                    let child_data = self.obj_spawn(
                        PARTICLE,
                        spawn_xyz[X],
                        spawn_xyz[Y],
                        spawn_xyz[Z],
                        self.damage.pnumber_file,
                        MAX_PARTICLE,
                    );
                    self.script.current_object_item = backup_item;
                    self.script.current_object_data = backup_data;
                    if child_data != NULL {
                        // Tint the number according to the damage type...
                        self.mem[child_data + 48] = self.damage.damage_color_rgb[damage_type as usize][0];
                        self.mem[child_data + 49] = self.damage.damage_color_rgb[damage_type as usize][1];
                        self.mem[child_data + 50] = self.damage.damage_color_rgb[damage_type as usize][2];
                        self.mem[child_data + 51] = damage_amount as u8;
                    }
                }
            }

            // Run the damage event on the target
            self.mem[character_data + 67] = EVENT_DAMAGED;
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
