// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const MAX_ITEM_TYPE: i32 = 256;

pub struct ItemState {
    pub item_type_script: [Ptr; 256],
    pub item_type_icon: [Ptr; 256],
    pub item_type_overlay: [Ptr; 256],
    pub item_type_price: [i16; 256],
    pub item_type_flags: [u16; 256],
    pub item_type_str: [u8; 256],
    pub item_type_dex: [u8; 256],
    pub item_type_int: [u8; 256],
    pub item_type_mana: [u8; 256],
    pub item_type_ammo: [u8; 256],
    /// For scripted ModelAssign() call to weapons...
    pub weapon_setup_grip: u16,
    pub global_item_index: u16,
    pub global_item_bone_name: u8,
    pub weapon_refresh_xyz: [f32; 3],
}

impl Default for ItemState {
    fn default() -> Self {
        Self {
            item_type_script: [NULL; 256],
            item_type_icon: [NULL; 256],
            item_type_overlay: [NULL; 256],
            item_type_price: [0; 256],
            item_type_flags: [0; 256],
            item_type_str: [0; 256],
            item_type_dex: [0; 256],
            item_type_int: [0; 256],
            item_type_mana: [0; 256],
            item_type_ammo: [0; 256],
            weapon_setup_grip: 0,
            global_item_index: 0,
            global_item_bone_name: 0,
            weapon_refresh_xyz: [0.0; 3],
        }
    }
}

impl Game {
    /// This function clears out all of the item data...
    pub fn item_type_setup(&mut self) {
        for i in 0..MAX_ITEM_TYPE as u16 {
            self.item.item_type_script[i as usize] = NULL;
            self.item.item_type_icon[i as usize] = NULL;
            self.item.item_type_overlay[i as usize] = NULL;
            self.item.item_type_price[i as usize] = 0;
            self.item.item_type_flags[i as usize] = 0;
            self.item.item_type_str[i as usize] = 0;
            self.item.item_type_dex[i as usize] = 0;
            self.item.item_type_int[i as usize] = 0;
            self.item.item_type_mana[i as usize] = 0;
            self.item.item_type_ammo[i as usize] = 0;
        }
    }

    /// This function calls the GetName() script for a given item type...
    /// Should fill in NAME_STRING for later use...  Returns TRUE if it worked...
    pub fn item_get_type_name(&mut self, mut item_type: u16) -> bool {
        self.mem[NAME_STRING] = 0;
        item_type %= MAX_ITEM_TYPE as u16;
        if self.item.item_type_script[item_type as usize] != NULL {
            let backup_address = self.script.current_object_data;
            let backup_item = self.script.current_object_item;
            self.fast_run_script(
                self.item.item_type_script[item_type as usize],
                FAST_FUNCTION_GETNAME,
                self.script.current_object_data,
            );
            self.script.current_object_data = backup_address;
            self.script.current_object_item = backup_item;
            if self.mem[NAME_STRING] != 0 {
                return true;
            }
        }
        false
    }

    /// This function finds a random xyz position along one of the bones of a character's weapon.
    /// Fills in global weapon_refresh_xyz for return value.  Used to find where a weapon's
    /// refresh (enchantment) particles should be spawn'd...  Returns TRUE if it work'd...
    pub fn item_find_random_xyz(&mut self, mut character_index: u16, mut character_bone_name: u8) -> bool {
        // Find the RDY files for the character and the item...
        if character_bone_name != LEFT_BONE && character_bone_name != RIGHT_BONE {
            // Only work for left and right weapons...
            return false;
        }
        character_index &= MAX_CHARACTER - 1;
        let mut character_rdy_file = self.model_slot_get_ptr(character_ptr(character_index as u32) + 256);
        let mut item_rdy_file: Ptr;
        if character_bone_name == LEFT_BONE {
            item_rdy_file = self.model_slot_get_ptr(character_ptr(character_index as u32) + 520);
        } else {
            item_rdy_file = self.model_slot_get_ptr(character_ptr(character_index as u32) + 544);
        }
        if item_rdy_file == NULL || character_rdy_file == NULL {
            return false;
        }
        let character_rdy_start = character_rdy_file;
        let item_rdy_start = item_rdy_file;

        // Read the character's RDY file, find data positions for base model 0...
        character_rdy_file += 6;
        character_rdy_file += 256;
        character_rdy_file += MAX_DDD_SHADOW_TEXTURE;
        let mut base_model_data = self.rdy_read_ptr(character_rdy_file, character_rdy_start);
        let mut bone_data = self.rdy_read_ptr(character_rdy_file + 16, character_rdy_start);
        let mut num_bone = self.mem.u16(base_model_data + 6);

        // Find the bone numbers for the character's named bones...  Left, Right, Left2, Right2...
        character_bone_name &= 7;
        self.character.temp_character_bone_number[character_bone_name as usize] = 255;
        for i in 0..num_bone {
            self.character.temp_character_bone_number[(self.mem[bone_data + i as u32 * 9] & 7) as usize] = i as u8;
        }
        let mut joint: [u16; 2] = [0; 2];
        let mut joint_xyz: [Ptr; 2] = [NULL; 2];

        // Did we find a bone number?
        if self.character.temp_character_bone_number[character_bone_name as usize] != 255 {
            // Yes, we did, so character seems to have this bone alright...
            // Generate the matrix for the weapon bone...
            self.script_matrix_good_bone(
                self.character.temp_character_bone_number[character_bone_name as usize],
                self.character.temp_character_bone_frame[character_index as usize],
                character_ptr(character_index as u32),
            );

            // Generate joint positions for the item...  Assume frame 1...
            self.render_generate_model_world_data(item_rdy_file, 1, SCRIPT_MATRIX, self.common.fourthbuffer); // Generate new bone frame in fourthbuffer

            // Read the item's RDY file, find number of bones & joints for base model 0...
            // !!!BAD!!!
            // !!!BAD!!! Assume that # of bones and joints will be same for all base models of weapon...
            // !!!BAD!!!
            item_rdy_file += 6;
            item_rdy_file += 256;
            item_rdy_file += MAX_DDD_SHADOW_TEXTURE;
            base_model_data = self.rdy_read_ptr(item_rdy_file, item_rdy_start);
            bone_data = self.rdy_read_ptr(item_rdy_file + 16, item_rdy_start);
            num_bone = self.mem.u16(base_model_data + 6);
            if num_bone > 0 {
                let joint_data = self.common.fourthbuffer + 24 * num_bone as u32;
                let mut i = self.random_number() as u16;
                i %= num_bone;
                bone_data = bone_data + i as u32 * 9 + 1;
                joint[0] = self.mem.u16(bone_data);
                joint[1] = self.mem.u16(bone_data + 2);
                joint_xyz[0] = joint_data + joint[0] as u32 * 12;
                joint_xyz[1] = joint_data + joint[1] as u32 * 12;

                i = self.random_number() as u16;
                let percent = i as f32 * ONE_OVER_256;
                let inverse = 1.0 - percent;
                self.item.weapon_refresh_xyz[X] =
                    self.mem.f32(joint_xyz[0]) * percent + self.mem.f32(joint_xyz[1]) * inverse;
                self.item.weapon_refresh_xyz[Y] =
                    self.mem.f32(joint_xyz[0] + 4) * percent + self.mem.f32(joint_xyz[1] + 4) * inverse;
                self.item.weapon_refresh_xyz[Z] =
                    self.mem.f32(joint_xyz[0] + 8) * percent + self.mem.f32(joint_xyz[1] + 8) * inverse;
                return true;
            }
        }
        false
    }
}
