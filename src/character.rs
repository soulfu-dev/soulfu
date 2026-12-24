// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const CLIMB_HEIGHT: f32 = 1.75;
pub const WALL_COLLISION_DELAY: u8 = 20;
pub const BOUNCE_SCALE: f32 = -0.35;
pub const MAX_SHADOW_DISTANCE: f32 = 20.0;
pub const NUMBER_OF_COLLISION_ITERATIONS: u16 = 8;
pub const BUTTON_PRESS: u8 = 0;
pub const BUTTON_UNPRESS: u8 = 1;
pub const BUTTON_PRESS_AND_HOLD: u8 = 2;
pub const BUTTON_HANDLED: u8 = 3;

pub struct CharacterState {
    pub num_onscreen_joint: u16,
    pub onscreen_joint_character: u16,
    pub onscreen_joint_character_data: Ptr,
    pub temp_character_bone_frame: [Ptr; 128],
    pub temp_character_bone_number: [u8; 8],
    pub temp_character_frame_event: u8,
    pub character_collision_list: [u16; 128],
    pub character_door_collision_list: [u16; 128],
    pub action_can_turn: [bool; 128],
    pub character_draw_on_pass: [u8; 128],
    pub global_collision_vx: f32,
    pub global_collision_vy: f32,
    pub global_collision_z: f32,
    pub global_collision_fail_count: u8,
    pub global_collision_hit_wall: bool,
    /// = FALSE;
    pub onscreen_joint_active: bool,
    /// = 0;
    pub num_character_collision_list: u16,
    /// = 0;
    pub num_character_door_collision_list: u16,
}

impl Default for CharacterState {
    fn default() -> Self {
        Self {
            num_onscreen_joint: 0,
            onscreen_joint_character: 0,
            onscreen_joint_character_data: NULL,
            temp_character_bone_frame: [NULL; 128],
            temp_character_bone_number: [0; 8],
            temp_character_frame_event: 0,
            character_collision_list: [0; 128],
            character_door_collision_list: [0; 128],
            action_can_turn: [false; 128],
            character_draw_on_pass: [0; 128],
            global_collision_vx: 0.0,
            global_collision_vy: 0.0,
            global_collision_z: 0.0,
            global_collision_fail_count: 0,
            global_collision_hit_wall: false,
            onscreen_joint_active: false,
            num_character_collision_list: 0,
            num_character_door_collision_list: 0,
        }
    }
}

impl Game {
    /// Sets up an array...
    pub fn character_action_setup(&mut self) {
        for i in 0..ACTION_MAX as u16 {
            self.character.action_can_turn[i as usize] = true;
        }
        self.character.action_can_turn[ACTION_STUN_BEGIN] = false;
        self.character.action_can_turn[ACTION_STUN] = false;
        self.character.action_can_turn[ACTION_STUN_END] = false;
        self.character.action_can_turn[ACTION_KNOCK_OUT_BEGIN as usize] = false;
        self.character.action_can_turn[ACTION_KNOCK_OUT as usize] = false;
        self.character.action_can_turn[ACTION_KNOCK_OUT_STUN] = false;
        self.character.action_can_turn[ACTION_KNOCK_OUT_END as usize] = false;
        self.character.action_can_turn[ACTION_BLOCK_BEGIN] = false;
        self.character.action_can_turn[ACTION_BLOCK] = false;
        self.character.action_can_turn[ACTION_BLOCK_END] = false;
        self.character.action_can_turn[ACTION_SPECIAL_4] = false;

        self.character.action_can_turn[ACTION_SPECIAL_10] = false;
        self.character.action_can_turn[ACTION_SPECIAL_11] = false;
        self.character.action_can_turn[ACTION_SPECIAL_12] = false;
    }

    /// Makes a list of all the characters that need to be checked for collisions...
    /// Also does character-character collisions...
    pub fn character_collide_all(&mut self) {
        // Start by building our collision lists...
        self.character.num_character_collision_list = 0;
        self.character.num_character_door_collision_list = 0;
        for i in 0..MAX_CHARACTER {
            if self.object.main_character_on[i as usize] != 0 {
                // Check no collision flag...
                if self.mem.u16(character_ptr(i as u32) + 60) & CHAR_NO_COLLISION == 0 {
                    // Check mounted character...
                    if self.mem.u16(character_ptr(i as u32) + 164) >= MAX_CHARACTER {
                        // Character should collide with doors...
                        self.character.character_door_collision_list
                            [self.character.num_character_door_collision_list as usize] = i;
                        self.character.num_character_door_collision_list += 1;

                        // Check no collision timer...
                        if self.mem.u16(character_ptr(i as u32) + 166) == 0 {
                            self.character.character_collision_list
                                [self.character.num_character_collision_list as usize] = i;
                            self.character.num_character_collision_list += 1;
                        }
                    }
                }
            }
        }

        // Check each door against each normal character...  (Doors shouldn't be in collision list...  Should be flag'd as CHAR_NO_COLLISION)
        self.room.global_room_changed = false;
        let mut check: u16 = 0;
        while check < MAX_CHARACTER {
            let check_data = character_ptr(check as u32);
            if self.object.main_character_on[check as usize] != 0 && self.mem[check_data + 104] & MORE_FLAG_DOOR != 0 {
                // The check character is an open/closed door, and we need to make sure no character passes it...
                // Open doors stop characters from going through 'em if the character is too high up (like a
                // dragon flying through the wall above the door)...
                let check_xyz = check_data;
                let mut j: u16 = 0;
                while j < self.character.num_character_door_collision_list {
                    let character = self.character.character_door_collision_list[j as usize];
                    let character_data = character_ptr(character as u32);
                    let character_xyz = character_data;
                    let mut collide_distance = self.mem.f32(character_data + 160) + self.mem.f32(check_data + 160);
                    let character_vel_xyz = character_data + 24;

                    // Do a circular collision check...
                    let disx = self.mem.f32(character_xyz) - self.mem.f32(check_xyz);
                    let disy = self.mem.f32(character_xyz + 4) - self.mem.f32(check_xyz + 4);
                    let mut distance = disx * disx + disy * disy;
                    collide_distance *= collide_distance;
                    if distance < collide_distance {
                        // Then check the dot to divide the door in two (front and back)...
                        let check_front_xyz = check_data + 120;
                        distance = disx * self.mem.f32(check_front_xyz) + disy * self.mem.f32(check_front_xyz + 4);
                        distance = self.mem.f32(character_data + 160) + 0.5 - distance;
                        if distance > 0.0 {
                            // Character is on the other side of the door...  Might be okay if the
                            // door is open (Knock Out)...  But character can bump an open door if
                            // far to the back (leaving room) or if too high up...
                            let clearance = self.mem.f32(check_xyz + 8) + self.mem[check_data + 175] as f32
                                - (self.mem.f32(character_xyz + 8) + self.mem[character_data + 175] as f32); // Distance between head and top of door passage (in feet)
                            if self.mem[check_data + 66] != ACTION_KNOCK_OUT || clearance < 0.0 || distance > 6.0 {
                                // We have a collision...
                                // Run the bump event for the door...
                                self.render.global_bump_char = character;
                                self.mem[check_data + 67] = EVENT_HIT_CHARACTER;
                                self.fast_run_script(
                                    self.object.main_character_script_start[check as usize],
                                    FAST_FUNCTION_EVENT,
                                    check_data,
                                );
                                if self.room.global_room_changed {
                                    // We changed rooms...  Skip collisions for right now...
                                    j = MAX_CHARACTER;
                                    check = MAX_CHARACTER;
                                }

                                // Run the bump event for the character...  Pretend the door is a wall...
                                if self.mem[check_data + 66] != ACTION_KNOCK_OUT {
                                    // Character only gets bump wall event if door is closed...
                                    self.render.global_bump_char = check;
                                    self.mem[character_data + 67] = EVENT_HIT_WALL;
                                    self.fast_run_script(
                                        self.object.main_character_script_start[character as usize],
                                        FAST_FUNCTION_EVENT,
                                        character_data,
                                    );
                                }

                                if self.mem[check_data + 66] != ACTION_KNOCK_OUT || clearance < 0.0 {
                                    // Bump head if well behind the door...
                                    if distance > 1.0 && clearance < 0.0 {
                                        self.mem
                                            .set_f32(character_xyz + 8, self.mem.f32(character_xyz + 8) + clearance);
                                        // But don't push 'em through floor...
                                        if self.mem.f32(character_xyz + 8) < self.mem.f32(character_data + 44) {
                                            self.mem.set_f32(character_xyz + 8, self.mem.f32(character_data + 44));
                                        }
                                    }

                                    // Stop character from moving towards door...  Don't restrict motion away from door...
                                    let disz = 0.000001
                                        - (self.mem.f32(character_vel_xyz) * self.mem.f32(check_front_xyz)
                                            + self.mem.f32(character_vel_xyz + 4) * self.mem.f32(check_front_xyz + 4));
                                    if disz > 0.0 {
                                        self.mem.set_f32(
                                            character_vel_xyz,
                                            self.mem.f32(character_vel_xyz) + (self.mem.f32(check_front_xyz) * disz),
                                        );
                                        self.mem.set_f32(
                                            character_vel_xyz + 4,
                                            self.mem.f32(character_vel_xyz + 4)
                                                + (self.mem.f32(check_front_xyz + 4) * disz),
                                        );
                                    }

                                    // Pushable characters are thrown back super hard so they don't get pushed through door...
                                    if self.mem[character_data + 104] & MORE_FLAG_PUSHABLE != 0 {
                                        self.mem.set_f32(
                                            character_xyz,
                                            self.mem.f32(character_xyz) + self.mem.f32(check_front_xyz) * distance,
                                        );
                                        self.mem.set_f32(
                                            character_xyz + 4,
                                            self.mem.f32(character_xyz + 4)
                                                + self.mem.f32(check_front_xyz + 4) * distance,
                                        );
                                    } else {
                                        distance = if self.mem.u16(character_data + 60) & CHAR_HOVER_ON != 0 {
                                            distance * 0.002
                                        } else {
                                            distance * 0.20
                                        };
                                        self.mem.set_f32(
                                            character_vel_xyz,
                                            self.mem.f32(character_vel_xyz)
                                                + (self.mem.f32(check_front_xyz) * distance),
                                        );
                                        self.mem.set_f32(
                                            character_vel_xyz + 4,
                                            self.mem.f32(character_vel_xyz + 4)
                                                + (self.mem.f32(check_front_xyz + 4) * distance),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    j += 1;
                }
            }
            check += 1;
        }

        // Now check each character in the list against every other one...
        if !self.room.global_room_changed {
            for i in 0..self.character.num_character_collision_list {
                check = self.character.character_collision_list[i as usize];
                let check_data = character_ptr(check as u32);
                let check_xyz = check_data;
                let mut j = i + 1;

                // Normal collision checks...
                while j < self.character.num_character_collision_list {
                    let character = self.character.character_collision_list[j as usize];
                    let character_data = character_ptr(character as u32);
                    let character_xyz = character_data;
                    let mut collide_distance = self.mem.f32(character_data + 160) + self.mem.f32(check_data + 160);
                    let check_vel_xyz = check_data + 24;
                    let character_vel_xyz = character_data + 24;

                    // Do a circular collision check...
                    let mut disx = self.mem.f32(character_xyz) - self.mem.f32(check_xyz);
                    let mut disy = self.mem.f32(character_xyz + 4) - self.mem.f32(check_xyz + 4);
                    let mut distance = disx * disx + disy * disy;
                    collide_distance *= collide_distance;
                    if distance < collide_distance {
                        collide_distance = if self.mem.f32(character_xyz + 8) < self.mem.f32(check_xyz + 8) {
                            self.mem[character_data + 175] as f32 - self.mem.f32(check_vel_xyz + 8)
                        } else {
                            self.mem[check_data + 175] as f32 - self.mem.f32(character_vel_xyz + 8)
                        };
                        let mut disz = self.mem.f32(character_xyz + 8) - self.mem.f32(check_xyz + 8);
                        disz = disz.abs();
                        if disz < collide_distance {
                            // We have a collision...
                            // Run the bump event...
                            self.render.global_bump_abort = false;
                            self.render.global_bump_char = check;
                            self.mem[character_data + 67] = EVENT_HIT_CHARACTER;
                            self.fast_run_script(
                                self.object.main_character_script_start[character as usize],
                                FAST_FUNCTION_EVENT,
                                character_data,
                            );

                            // Run the bump event for the other character...
                            self.render.global_bump_char = character;
                            self.mem[check_data + 67] = EVENT_HIT_CHARACTER;
                            self.fast_run_script(
                                self.object.main_character_script_start[check as usize],
                                FAST_FUNCTION_EVENT,
                                check_data,
                            );

                            // Does the script say to keep goin'?
                            if !self.render.global_bump_abort {
                                // Disallow XY movement if overlapping, but not if one char is standin' on another...
                                collide_distance = if collide_distance > 6.0 {
                                    collide_distance - 3.0
                                } else {
                                    collide_distance * 0.5
                                };
                                if disz < collide_distance {
                                    // One character is well below the other...  Do bump collisions...
                                    disz = disx;
                                    disx = disy;
                                    disy = -disz;
                                    distance = sqrt(distance);
                                    distance += 0.01;
                                    disx /= distance;
                                    disy /= distance;
                                    distance =
                                        -disy * self.mem.f32(check_vel_xyz) + disx * self.mem.f32(check_vel_xyz + 4);
                                    if distance > 0.0 {
                                        distance =
                                            disx * self.mem.f32(check_vel_xyz) + disy * self.mem.f32(check_vel_xyz + 4);
                                        self.mem.set_f32(check_vel_xyz, distance * disx);
                                        self.mem.set_f32(check_vel_xyz + 4, distance * disy);
                                    }

                                    distance = -disy * self.mem.f32(character_vel_xyz)
                                        + disx * self.mem.f32(character_vel_xyz + 4);
                                    if distance < 0.0 {
                                        distance = disx * self.mem.f32(character_vel_xyz)
                                            + disy * self.mem.f32(character_vel_xyz + 4);
                                        self.mem.set_f32(character_vel_xyz, distance * disx);
                                        self.mem.set_f32(character_vel_xyz + 4, distance * disy);
                                    }
                                } else {
                                    // One char is standing on the other...  Check for platforms and mounting...
                                    if self.mem.f32(check_xyz + 8) < self.mem.f32(character_xyz + 8) {
                                        // Check for mounting...
                                        if self.mem.f32(character_vel_xyz + 8) < 0.0
                                            && self.mem.u16(check_data + 60) & CHAR_CAN_BE_MOUNTED != 0
                                            && self.mem.u16(check_data + 106) >= MAX_CHARACTER
                                            && self.mem.u16(character_data + 60) & CHAR_CAN_RIDE_MOUNT != 0
                                            && self.mem.u16(character_data + 60) & CHAR_HOVER_ON == 0
                                            && self.mem.u16(character_data + 164) >= MAX_CHARACTER
                                        {
                                            // Looks like character is trying to mount check...
                                            if (self.mem[check_data + 78] == self.mem[character_data + 78]
                                                || self.mem[check_data + 78] == TEAM_NEUTRAL)
                                                && self.mem.u16(check_data + 42) == 0
                                                && self.mem[character_data + 82] > 0
                                                && self.mem[check_data + 82] > 0
                                            {
                                                // Teams match...  Attach 'em and run their callbacks...
                                                let mount_rdy_file = self.model_slot_get_ptr(check_data + 256);
                                                if mount_rdy_file != NULL
                                                    && (self.mem[check_data + 65] < ACTION_KNOCK_OUT_BEGIN
                                                        || self.mem[check_data + 65] > ACTION_KNOCK_OUT_END)
                                                {
                                                    self.render_fill_temp_character_bone_number(mount_rdy_file);
                                                    if self.character.temp_character_bone_number[SADDLE_BONE] < 255 {
                                                        // Saddle bone is valid...
                                                        self.mem.set_u16(check_data + 106, character);
                                                        self.mem.set_u16(character_data + 164, check);
                                                        self.mem[character_data + 64] =
                                                            self.character.temp_character_bone_number[SADDLE_BONE];
                                                        self.mem[character_data + 65] = ACTION_RIDE;
                                                        self.mem[character_data + 66] = ACTION_RIDE;

                                                        // Give each character a script event...
                                                        self.mem[character_data + 67] = EVENT_MOUNTED;
                                                        self.fast_run_script(
                                                            self.object.main_character_script_start[character as usize],
                                                            FAST_FUNCTION_EVENT,
                                                            character_data,
                                                        );
                                                        self.mem[check_data + 67] = EVENT_MOUNTED;
                                                        self.fast_run_script(
                                                            self.object.main_character_script_start[check as usize],
                                                            FAST_FUNCTION_EVENT,
                                                            check_data,
                                                        );

                                                        // Unpress buttons...
                                                        self.mem[character_data + 198] = 0;
                                                        self.mem[check_data + 198] = 0;
                                                    }
                                                }
                                            }
                                        }
                                        if self.mem.u16(check_data + 60) & CHAR_PLATFORM_ON != 0
                                            && self.mem[character_data + 104] & MORE_FLAG_PLATFALL == 0
                                        {
                                            // Mount takes precedence over platform...
                                            if self.mem.u16(check_data + 60) & CHAR_CAN_BE_MOUNTED == 0
                                                || self.mem.u16(check_data + 106) < MAX_CHARACTER
                                            {
                                                // Smaller collision test for platforms stacked on platforms...
                                                collide_distance = self.mem.f32(character_data + 160)
                                                    + self.mem.f32(check_data + 160)
                                                    - 0.5;
                                                collide_distance *= collide_distance;
                                                if distance < collide_distance
                                                    || self.mem.u16(character_data + 60) & CHAR_PLATFORM_ON == 0
                                                {
                                                    // Make the character stand on the platform
                                                    self.mem.set_f32(
                                                        character_xyz + 8,
                                                        self.mem.f32(check_xyz + 8) + self.mem[check_data + 175] as f32
                                                            - 0.1,
                                                    );
                                                    if self.mem.f32(character_vel_xyz + 8) < 0.01 {
                                                        self.mem.set_u16(
                                                            character_data + 60,
                                                            self.mem.u16(character_data + 60) | CHAR_ON_PLATFORM,
                                                        );
                                                        self.mem.set_f32(character_vel_xyz + 8, -GRAVITY);
                                                        self.mem.set_f32(
                                                            character_vel_xyz,
                                                            self.mem.f32(character_vel_xyz)
                                                                + self.mem.f32(check_vel_xyz),
                                                        );
                                                        self.mem.set_f32(
                                                            character_vel_xyz + 4,
                                                            self.mem.f32(character_vel_xyz + 4)
                                                                + self.mem.f32(check_vel_xyz + 4),
                                                        );

                                                        // Press event...
                                                        self.render.global_bump_char = character;
                                                        self.mem[check_data + 67] = EVENT_JUMPED_ON;
                                                        self.fast_run_script(
                                                            self.object.main_character_script_start[check as usize],
                                                            FAST_FUNCTION_EVENT,
                                                            check_data,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        // Check for mounting...
                                        if self.mem.f32(check_vel_xyz + 8) < 0.0
                                            && self.mem.u16(character_data + 60) & CHAR_CAN_BE_MOUNTED != 0
                                            && self.mem.u16(character_data + 106) >= MAX_CHARACTER
                                            && self.mem.u16(check_data + 60) & CHAR_CAN_RIDE_MOUNT != 0
                                            && self.mem.u16(check_data + 60) & CHAR_HOVER_ON == 0
                                            && self.mem.u16(check_data + 164) >= MAX_CHARACTER
                                        {
                                            // Looks like check is trying to mount character...
                                            if (self.mem[check_data + 78] == self.mem[character_data + 78]
                                                || self.mem[character_data + 78] == TEAM_NEUTRAL)
                                                && self.mem.u16(character_data + 42) == 0
                                                && self.mem[character_data + 82] > 0
                                                && self.mem[check_data + 82] > 0
                                            {
                                                // Teams match...  Attach 'em and run their callbacks...
                                                let mount_rdy_file = self.model_slot_get_ptr(character_data + 256);
                                                if mount_rdy_file != NULL
                                                    && (self.mem[character_data + 65] < ACTION_KNOCK_OUT_BEGIN
                                                        || self.mem[character_data + 65] > ACTION_KNOCK_OUT_END)
                                                {
                                                    self.render_fill_temp_character_bone_number(mount_rdy_file);
                                                    if self.character.temp_character_bone_number[SADDLE_BONE] < 255 {
                                                        // Saddle bone is valid...
                                                        self.mem.set_u16(character_data + 106, check);
                                                        self.mem.set_u16(check_data + 164, character);
                                                        self.mem[check_data + 64] =
                                                            self.character.temp_character_bone_number[SADDLE_BONE];
                                                        self.mem[check_data + 65] = ACTION_RIDE;
                                                        self.mem[check_data + 66] = ACTION_RIDE;

                                                        // Give each character a script event...
                                                        self.mem[character_data + 67] = EVENT_MOUNTED;
                                                        self.fast_run_script(
                                                            self.object.main_character_script_start[character as usize],
                                                            FAST_FUNCTION_EVENT,
                                                            character_data,
                                                        );
                                                        self.mem[check_data + 67] = EVENT_MOUNTED;
                                                        self.fast_run_script(
                                                            self.object.main_character_script_start[check as usize],
                                                            FAST_FUNCTION_EVENT,
                                                            check_data,
                                                        );

                                                        // Unpress buttons...
                                                        self.mem[character_data + 198] = 0;
                                                        self.mem[check_data + 198] = 0;
                                                    }
                                                }
                                            }
                                        }
                                        if self.mem.u16(character_data + 60) & CHAR_PLATFORM_ON != 0
                                            && self.mem[check_data + 104] & MORE_FLAG_PLATFALL == 0
                                        {
                                            // Mount takes precedence over platform...
                                            if self.mem.u16(character_data + 60) & CHAR_CAN_BE_MOUNTED == 0
                                                || self.mem.u16(character_data + 106) < MAX_CHARACTER
                                            {
                                                // Smaller collision test for platforms stacked on platforms...
                                                collide_distance = (self.mem.f32(character_data + 160)
                                                    + self.mem.f32(check_data + 160))
                                                    * 0.5;
                                                collide_distance *= collide_distance;
                                                if distance < collide_distance
                                                    || self.mem.u16(check_data + 60) & CHAR_PLATFORM_ON == 0
                                                {
                                                    // Make the character stand on the platform
                                                    self.mem.set_f32(
                                                        check_xyz + 8,
                                                        self.mem.f32(character_xyz + 8)
                                                            + self.mem[character_data + 175] as f32
                                                            - 0.1,
                                                    );
                                                    if self.mem.f32(check_vel_xyz + 8) < 0.01 {
                                                        self.mem.set_u16(
                                                            check_data + 60,
                                                            self.mem.u16(check_data + 60) | CHAR_ON_PLATFORM,
                                                        );
                                                        self.mem.set_f32(check_vel_xyz + 8, -GRAVITY);
                                                        self.mem.set_f32(
                                                            check_vel_xyz,
                                                            self.mem.f32(check_vel_xyz)
                                                                + self.mem.f32(character_vel_xyz),
                                                        );
                                                        self.mem.set_f32(
                                                            check_vel_xyz + 4,
                                                            self.mem.f32(check_vel_xyz + 4)
                                                                + self.mem.f32(character_vel_xyz + 4),
                                                        );

                                                        // Press event...
                                                        self.render.global_bump_char = check;
                                                        self.mem[character_data + 67] = EVENT_JUMPED_ON;
                                                        self.fast_run_script(
                                                            self.object.main_character_script_start[character as usize],
                                                            FAST_FUNCTION_EVENT,
                                                            character_data,
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    j += 1;
                }
            }
        }
    }

    /// This function draws all of the character's shadows
    pub fn character_shadow_draw_all(&mut self) {
        if self.display.fast_and_ugly_active != 0 {
            // No shadows in fast and ugly mode...
            return;
        }

        // !!!BAD!!!
        // !!!BAD!!!  Only do what needs to be done...
        // !!!BAD!!!
        self.display_color(WHITE);
        display_shade_off();
        display_texture_on();
        display_blend_trans();
        display_zbuffer_on();
        display_zbuffer_write_off();
        display_cull_off();
        let mut scale: f32;
        let mut distance: f32;
        let mut alpha: u8;
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // Render shadows...
        for i in 0..MAX_CHARACTER {
            if self.object.main_character_on[i as usize] != 0 {
                let character_data = character_ptr(i as u32);
                let model_data = character_data + 256;
                let mut z = self.mem.f32(character_data + 44);
                if z < self.room.room_water_level {
                    // Character is over/under water...  Shadow should be on surface
                    z = self.room.room_water_level;
                    distance = self.mem.f32(character_data + 8) - z;
                    distance = if distance < 0.0 { distance * -5.0 } else { distance };
                } else {
                    // Normal shadow...
                    distance = self.mem.f32(character_data + 8) - z;
                }
                if distance < MAX_SHADOW_DISTANCE {
                    if distance < 0.0 {
                        alpha = 255;
                        scale = 1.0;
                    } else {
                        scale = (MAX_SHADOW_DISTANCE - distance) / MAX_SHADOW_DISTANCE;
                        alpha = (scale * 255.0) as i32 as u8;
                    }
                    self.render_rdy_character_shadow(
                        self.model_slot_get_ptr(model_data),
                        character_data,
                        alpha,
                        scale,
                        z,
                    );
                }
            }
        }

        display_zbuffer_write_on();
        display_cull_on();
    }

    /// This function sets up the array that tells us the order in which to draw our characters...
    pub fn character_draw_all_prime(&mut self) {
        for i in 0..MAX_CHARACTER {
            self.character.character_draw_on_pass[i as usize] = 255;
            if self.object.main_character_on[i as usize] != 0 {
                // Draw solid chars on first pass and fuzzy characters on second and transparent characters on third...
                // Water comes next...
                // Then draw chars that are flagged as "after water", then fuzzy chars that are flagged as "after water", then transparent characters flagged as "after water"...
                let character_data = character_ptr(i as u32);
                self.character.character_draw_on_pass[i as usize] =
                    if self.mem.u16(character_data + 60) & CHAR_FUZZY_ON != 0 { 1 } else { 0 };
                self.character.character_draw_on_pass[i as usize] = if self.mem[character_data + 79] < 255 {
                    2
                } else {
                    self.character.character_draw_on_pass[i as usize]
                };
                self.character.character_draw_on_pass[i as usize] =
                    if self.mem[character_data + 105] & VIRTUE_FLAG_AFTER_WATER != 0 {
                        self.character.character_draw_on_pass[i as usize] + 3
                    } else {
                        self.character.character_draw_on_pass[i as usize]
                    };
                self.character.character_draw_on_pass[i as usize] =
                    if self.mem[character_data + 104] & MORE_FLAG_DOOR != 0 {
                        7
                    } else {
                        self.character.character_draw_on_pass[i as usize]
                    };
            }
        }
    }

    /// This function draws all of the characters...  After_water should be TRUE if the
    /// function is called after drawing water (called twice now)...
    pub fn character_draw_all(&mut self, after_water: bool, draw_only_doors: bool) {
        let stack = self.mem.enter();
        let tex_block = self.mem.alloca(20); // [Ptr; 5]
        if DEVTOOL && self.engine.debug_active != 0 && after_water {
            self.display_color(RED);
            display_texture_off();
            display_blend_off();
            for i in 0..MAX_CHARACTER {
                if self.object.main_character_on[i as usize] != 0 {
                    let character_data = character_ptr(i as u32);
                    display_start_line();
                    display_vertex_xyz(self.mem.f32(character_data + 12), self.mem.f32(character_data + 16), 0.0);
                    display_vertex_xyz(self.mem.f32(character_data + 12), self.mem.f32(character_data + 16), 1000.0);
                    display_end();
                }
            }
            display_texture_on();
        }
        let mut num_door_list: u16 = 0;
        let mut door_list: [u16; 128] = [0; 128];
        let mut door_list_order: [u16; 128] = [0; 128];
        let mut door_list_final: [u16; 128] = [0; 128];
        let mut door_list_distance: [f32; 128] = [0.0; 128];

        if draw_only_doors {
            num_door_list = 0;
            for i in 0..MAX_CHARACTER {
                if self.character.character_draw_on_pass[i as usize] == 7 {
                    // It's a door...
                    let character_data = character_ptr(i as u32);
                    let x = self.mem.f32(CAMERA_XYZ) - self.mem.f32(character_data);
                    let y = self.mem.f32(CAMERA_XYZ + 4) - self.mem.f32(character_data + 4);
                    let z = self.mem.f32(CAMERA_XYZ + 8) - self.mem.f32(character_data + 8);
                    door_list_distance[num_door_list as usize] = self.mem.f32(CAMERA_FORE_XYZ) * x
                        + self.mem.f32(CAMERA_FORE_XYZ + 4) * y
                        + self.mem.f32(CAMERA_FORE_XYZ + 8) * z;
                    door_list[num_door_list as usize] = i;
                    door_list_order[num_door_list as usize] = 0;
                    for j in 0..num_door_list {
                        if door_list_distance[j as usize] < door_list_distance[num_door_list as usize] {
                            // Current door character should be drawn after the one we're checking...
                            door_list_order[num_door_list as usize] += 1;
                        } else {
                            // Other way around...
                            door_list_order[j as usize] += 1;
                        }
                    }
                    num_door_list += 1;
                }
            }

            // Now figger the final door list...
            for i in 0..num_door_list {
                for j in 0..num_door_list {
                    if door_list_order[j as usize] == i {
                        door_list_final[i as usize] = door_list[j as usize];
                    }
                }
            }
        }
        let mut top_left_xyz: [f32; 3] = [0.0; 3];
        let mut bottom_right_xyz: [f32; 3] = [0.0; 3];

        if !(DEVTOOL && self.input.key_down[SCANCODE_F12]) {
            // Solid, Fuzzy, Transparent
            let mut num_character = MAX_CHARACTER;
            let mut pass: u8 = 0;
            let mut pass_end: u8 = 3;
            if after_water {
                // Solid after water, Fuzzy after water, Transparent after water
                pass = 3;
                pass_end = 6;
            }
            if draw_only_doors {
                num_character = num_door_list;
                pass = 7;
                pass_end = 8;
            }
            while pass < pass_end {
                for k in 0..num_character {
                    let mut i = k;
                    if draw_only_doors {
                        i = door_list_final[k as usize];
                    }
                    if self.character.character_draw_on_pass[i as usize] == pass {
                        let character_data = character_ptr(i as u32);
                        let alpha = self.mem[character_data + 79];
                        let mut model_data = character_data + 256;
                        let eye_frame = self.mem.u16(character_data + 182) as u8;
                        let mut frame = self.mem.u16(character_data + 178);

                        // Draw the base model...  (May just be bones)
                        if self.model_slot_get_ptr(model_data) != NULL {
                            self.character.onscreen_joint_active = true; // Figure out if all joints are onscreen before drawing...
                            self.character.onscreen_joint_character = i;
                            self.character.onscreen_joint_character_data = character_data;

                            // Setup the lighting information...
                            self.render.global_render_light_color_rgb[0] = 255;
                            self.render.global_render_light_color_rgb[1] = 255;
                            self.render.global_render_light_color_rgb[2] = 255;
                            self.render.global_render_light_offset_xy[X] = 0.75; // 0.25
                            self.render.global_render_light_offset_xy[Y] = 0.60; // 0.38

                            // Modify lighting for poison...
                            let mut timer = self.mem.u16(character_data + 40);
                            if timer > 0 {
                                if timer > 63 {
                                    self.render.global_render_light_color_rgb[0] = 0;
                                    self.render.global_render_light_color_rgb[2] = 0;
                                } else {
                                    timer = 255 - (timer << 2);
                                    self.render.global_render_light_color_rgb[0] = timer as u8;
                                    self.render.global_render_light_color_rgb[2] = timer as u8;
                                }
                            }

                            // Modify lighting for damage...
                            timer = self.mem.u16(character_data + 168);
                            if timer > 0 {
                                self.render.global_render_light_color_rgb[0] = 255;
                                if timer > 15 {
                                    self.render.global_render_light_color_rgb[1] = 0;
                                    self.render.global_render_light_color_rgb[2] = 0;
                                } else {
                                    timer = 255 - (timer << 4);
                                    self.render.global_render_light_color_rgb[1] =
                                        ((self.render.global_render_light_color_rgb[1] as i32 * timer as u8 as i32)
                                            >> 8) as u8;
                                    self.render.global_render_light_color_rgb[2] =
                                        ((self.render.global_render_light_color_rgb[2] as i32 * timer as u8 as i32)
                                            >> 8) as u8;
                                }
                            }

                            // Modify lighting for character brightness (script value and falling in pits)...
                            let mut brightness = self.mem[character_data + 206];
                            if self.mem.f32(character_data + 8) < ROOM_PIT_HIGH_LEVEL {
                                if self.mem.f32(character_data + 8) < ROOM_PIT_LOW_LEVEL {
                                    brightness = 0;
                                } else {
                                    brightness -= (0.0625
                                        * (ROOM_PIT_HIGH_LEVEL - self.mem.f32(character_data + 8))
                                        * brightness as f32) as i32
                                        as u8;
                                }
                            }
                            self.render.global_render_light_color_rgb[0] =
                                ((self.render.global_render_light_color_rgb[0] as i32 * brightness as i32) >> 8) as u8;
                            self.render.global_render_light_color_rgb[1] =
                                ((self.render.global_render_light_color_rgb[1] as i32 * brightness as i32) >> 8) as u8;
                            self.render.global_render_light_color_rgb[2] =
                                ((self.render.global_render_light_color_rgb[2] as i32 * brightness as i32) >> 8) as u8;

                            // Petrify stuff...
                            let petrify = self.mem.u16(character_data + 42) > 0;

                            {
                                self.model_slot_resolve_textures(model_data, tex_block);
                                self.render_rdy(
                                    self.model_slot_get_ptr(model_data),
                                    frame,
                                    WIN_3D_MODEL,
                                    tex_block,
                                    alpha,
                                    self.character.temp_character_bone_frame[i as usize],
                                    petrify,
                                    eye_frame,
                                );
                            }
                            if self.character.onscreen_joint_active {
                                // Character base model (bones) was onscreen...  Go ahead and actually draw the
                                // character's parts now...
                                self.character.onscreen_joint_active = false;

                                // Draw all of the non-animated overlapped parts...  Arms, Head, etc...
                                model_data += 24;
                                frame = 0;
                                for _j in 0..7u16 {
                                    if self.model_slot_get_ptr(model_data) != NULL {
                                        self.model_slot_resolve_textures(model_data, tex_block);
                                        self.render_rdy(
                                            self.model_slot_get_ptr(model_data),
                                            frame,
                                            WIN_3D_MODEL,
                                            tex_block,
                                            alpha,
                                            self.character.temp_character_bone_frame[i as usize],
                                            petrify,
                                            eye_frame,
                                        );
                                    }
                                    model_data += 24;
                                }

                                // Draw the animated mouth...
                                frame = self.mem.u16(character_data + 184);
                                model_data += 24;
                                if self.model_slot_get_ptr(model_data) != NULL {
                                    self.model_slot_resolve_textures(model_data, tex_block);
                                    self.render_rdy(
                                        self.model_slot_get_ptr(model_data),
                                        frame,
                                        WIN_3D_MODEL,
                                        tex_block,
                                        alpha,
                                        self.character.temp_character_bone_frame[i as usize],
                                        petrify,
                                        eye_frame,
                                    );
                                }
                                model_data -= 24;

                                // Draw the animated eyes...
                                frame = self.mem.u16(character_data + 182);
                                if self.model_slot_get_ptr(model_data) != NULL {
                                    self.model_slot_resolve_textures(model_data, tex_block);
                                    self.render_rdy(
                                        self.model_slot_get_ptr(model_data),
                                        frame,
                                        WIN_3D_MODEL,
                                        tex_block,
                                        alpha,
                                        self.character.temp_character_bone_frame[i as usize],
                                        petrify,
                                        eye_frame,
                                    );
                                }
                                model_data += 48;

                                // Draw the left and right and left2 and right2 weapons...  Only drawn if setup in character's model
                                // data, and if character's model has the required bone...
                                model_data += 24;
                                for j in 0..4u16 {
                                    if self.model_slot_get_ptr(model_data) != NULL
                                        && self.character.temp_character_bone_number[j as usize + 1] < 255
                                    {
                                        // Hand held weapons have 3 frames...  (should be 3 independent base models...)
                                        //    Frame 0 is when holstered.
                                        //    Frame 1 is when taken out (reversal for shields) or attacking (swipe for weapons)
                                        //    Frame 2 is when attacking (swipe thing) (shields don't need this...)
                                        if self.mem.u16(character_data + 42) > 0 {
                                            // Petrified characters don't have swipe thing...  But do have weapon on back thing...
                                            self.character.temp_character_frame_event &= 128;
                                        }
                                        match j & 1 {
                                            0 => {
                                                frame = if self.character.temp_character_frame_event & FRAME_EVENT_LEFT
                                                    != 0
                                                {
                                                    2
                                                } else {
                                                    (self.character.temp_character_frame_event >> 7) as u16
                                                };
                                            }
                                            1 => {
                                                frame = if self.character.temp_character_frame_event & FRAME_EVENT_RIGHT
                                                    != 0
                                                {
                                                    2
                                                } else {
                                                    (self.character.temp_character_frame_event >> 7) as u16
                                                };
                                            }
                                            _ => {}
                                        }

                                        self.script_matrix_good_bone(
                                            self.character.temp_character_bone_number[j as usize + 1],
                                            self.character.temp_character_bone_frame[i as usize],
                                            character_data,
                                        );
                                        self.render_generate_model_world_data(
                                            self.model_slot_get_ptr(model_data),
                                            frame,
                                            SCRIPT_MATRIX,
                                            self.common.fourthbuffer,
                                        ); // Generate new bone frame in fourthbuffer
                                        {
                                            self.model_slot_resolve_textures(model_data, tex_block);
                                            self.render_rdy(
                                                self.model_slot_get_ptr(model_data),
                                                frame,
                                                WIN_3D_MODEL,
                                                tex_block,
                                                alpha,
                                                self.common.fourthbuffer,
                                                petrify,
                                                0,
                                            );
                                        }
                                    }
                                    model_data += 24;
                                }

                                // Reset line color (may've changed if highlighted...)
                                self.mem[LINE_COLOR] = 0;
                                self.mem[LINE_COLOR + 1] = 0;
                                self.mem[LINE_COLOR + 2] = 0;
                            }
                        }
                    }
                }
                pass += 1;
            }
            self.character.onscreen_joint_active = false;
        } else {
            if after_water {
                for i in 0..MAX_CHARACTER {
                    if self.object.main_character_on[i as usize] != 0 {
                        let character_data = character_ptr(i as u32);
                        if self.mem.u16(character_data + 60) & CHAR_NO_COLLISION == 0 {
                            top_left_xyz[X] = self.mem.f32(character_data);
                            top_left_xyz[Y] = self.mem.f32(character_data + 4);
                            top_left_xyz[Z] = self.mem.f32(character_data + 8);
                            bottom_right_xyz[X] = self.mem.f32(character_data);
                            bottom_right_xyz[Y] = self.mem.f32(character_data + 4);
                            bottom_right_xyz[Z] = self.mem.f32(character_data + 8);
                            let boxsize = self.mem.f32(character_data + 160);
                            let height = self.mem[character_data + 175];
                            top_left_xyz[X] -= boxsize;
                            top_left_xyz[Y] -= boxsize;
                            top_left_xyz[Z] += height as f32;
                            bottom_right_xyz[X] += boxsize;
                            bottom_right_xyz[Y] += boxsize;
                            self.render_solid_box(
                                RED,
                                top_left_xyz[X],
                                top_left_xyz[Y],
                                top_left_xyz[Z],
                                bottom_right_xyz[X],
                                bottom_right_xyz[Y],
                                bottom_right_xyz[Z],
                            );
                        }
                    }
                }
            }
        }

        // Reset the depth buffer stuff (funky thing for making layer'd textures not blip...)
        display_depth_scene();
        self.mem.leave(stack);
    }

    pub fn char_collision_point(&mut self, position_xyz: Ptr, velocity_xyz: Ptr, x_offset: f32, y_offset: f32) {
        let x = self.mem.f32(position_xyz) + x_offset + self.mem.f32(velocity_xyz);
        let y = self.mem.f32(position_xyz + 4) + y_offset + self.mem.f32(velocity_xyz + 4);
        let z = self.room_heightmap_height(self.common.roombuffer, x, y);
        if z > self.character.global_collision_z {
            // Remember our highest floor level...
            self.character.global_collision_z = z;
        }
        if self.mem.f32(position_xyz + 8) < z - CLIMB_HEIGHT {
            // We hit a wall...
            self.character.global_collision_fail_count += 1;
            self.character.global_collision_hit_wall = true;
            self.character.global_collision_vx -= x_offset;
            self.character.global_collision_vy -= y_offset;
        }
    }

    pub fn char_floor_point(&mut self, position_xyz: Ptr) {
        let x = self.mem.f32(position_xyz);
        let y = self.mem.f32(position_xyz + 4);
        let z = self.room_heightmap_height(self.common.roombuffer, x, y);
        if z > self.character.global_collision_z {
            // Remember our highest floor level...
            self.character.global_collision_z = z;
        }
    }

    /// This function moves the characters around and stuff.
    pub fn character_update_all(&mut self) {
        let mut sine: f32;
        let mut cosine: f32;
        let mut x: f32;
        let mut y: f32;
        let mut data: Ptr = NULL;
        let mut next_frame_data: Ptr;
        let mut num_base_model: u16 = 0;
        let mut num_bone_frame: u16 = 0;
        let mut action: u8 = 0;
        let mut next_action: u8 = 0;
        let mut action_first_frame: Ptr = NULL;

        // Update all of the characters...
        for i in 0..MAX_CHARACTER {
            if self.object.main_character_on[i as usize] != 0 {
                // Make it more readable...
                let character_data = character_ptr(i as u32);
                let velocity_xyz = character_data + 24;
                let position_xyz = character_data;
                let height = self.mem[character_data + 175] as f32;
                let mut dexterity = self.mem[character_data + 87];
                if self.mem[character_data + 216] & ENCHANT_FLAG_HASTE != 0 {
                    // Character is hasten'd...  Counts as +25 dexterity...
                    dexterity += 25;
                }

                // Model eye frame stuff...
                if self.mem[character_data + 186] != 0 {
                    // Do we have a valid eye model?  Do simple eye quad style animation (standard type)
                    // if the eye model only has 1 frame, or if there isn't a model...
                    let frame = self.mem.u16(character_data + 182);
                    data = self.model_slot_get_ptr(character_data + 448);
                    let mut eye_model_valid = false;
                    if data != NULL {
                        // Have an eye model...  Start reading the header...
                        data += 3;
                        num_base_model = self.mem[data] as u16;
                        data += 1;
                        num_bone_frame = self.mem.u16(data);
                        data += 2;
                        if num_bone_frame > 1 {
                            // We have enough frames to do model style animation...
                            eye_model_valid = true;
                        }
                    }
                    if eye_model_valid {
                        // Continue reading the eye model header...
                        action_first_frame = data;
                        data += 256;
                        data += MAX_DDD_SHADOW_TEXTURE;
                        data += num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
                        if (frame as i32) < num_bone_frame as i32 - 1 {
                            next_frame_data = self.mem.u32(data + (frame as u32 + 1) * BONE_FRAME_ENTRY_SIZE);
                            data = self.mem.u32(data + frame as u32 * BONE_FRAME_ENTRY_SIZE);
                            action = self.mem[data];
                            next_action = self.mem[next_frame_data];
                            // Eye action animation
                            if action != self.mem[character_data + 186] {
                                // Start a new action...
                                self.mem.set_u16(
                                    character_data + 182,
                                    self.mem.u16(action_first_frame + self.mem[character_data + 186] as u32 * 2),
                                );
                                if self.mem.u16(character_data + 182) == 65535 {
                                    // Default to boning action if action not found...
                                    self.mem[character_data + 186] = 0;
                                    self.mem.set_u16(character_data + 182, self.mem.u16(action_first_frame));
                                }
                            } else {
                                // Increment the frame...
                                self.mem.set_u16(character_data + 182, self.mem.u16(character_data + 182) + 1);
                                if next_action != action {
                                    // Return to the default action...
                                    self.mem[character_data + 186] = 0;
                                    self.mem.set_u16(character_data + 182, self.mem.u16(action_first_frame));
                                }
                            }
                        } else {
                            // Return to the default action...
                            self.mem[character_data + 186] = 0;
                            self.mem.set_u16(character_data + 182, self.mem.u16(action_first_frame));
                        }
                    } else {
                        // No eye model, or not enough frames to be valid...
                        // Do special cased frame increment...  32 frames...
                        // Model probably has an eye texture that has a magic little flag on it
                        // to change tex vertex positions based on eye frame...
                        if self.mem[character_data + 65] < ACTION_KNOCK_OUT_BEGIN
                            || self.mem[character_data + 65] > ACTION_KNOCK_OUT_STUN as u8
                        {
                            // Character is awake...
                            if frame < 31 {
                                // Blinking...
                                self.mem.set_u16(character_data + 182, self.mem.u16(character_data + 182) + 1);
                            } else {
                                // Return to the default action...
                                self.mem[character_data + 186] = 0;
                                self.mem.set_u16(character_data + 182, 0);
                            }
                        } else {
                            // Character is knock'd out...  Close eyes...
                            self.mem.set_u16(character_data + 182, 7);
                        }
                    }
                }

                // Model mouth frame stuff...
                if self.mem[character_data + 187] != 0 {
                    let frame = self.mem.u16(character_data + 184);
                    data = self.model_slot_get_ptr(character_data + 472);
                    if data != NULL {
                        data += 3;
                        num_base_model = self.mem[data] as u16;
                        data += 1;
                        num_bone_frame = self.mem.u16(data);
                        data += 2;
                        action_first_frame = data;
                        data += 256;
                        data += MAX_DDD_SHADOW_TEXTURE;
                        data += num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
                        if (frame as i32) < num_bone_frame as i32 - 1 {
                            next_frame_data = self.mem.u32(data + (frame as u32 + 1) * BONE_FRAME_ENTRY_SIZE);
                            data = self.mem.u32(data + frame as u32 * BONE_FRAME_ENTRY_SIZE);
                            action = self.mem[data];
                            next_action = self.mem[next_frame_data];
                            // Mouth action animation
                            if action != self.mem[character_data + 187] {
                                // Start a new action...
                                self.mem.set_u16(
                                    character_data + 184,
                                    self.mem.u16(action_first_frame + self.mem[character_data + 187] as u32 * 2),
                                );
                                if self.mem.u16(character_data + 184) == 65535 {
                                    // Default to boning action if action not found...
                                    self.mem[character_data + 187] = 0;
                                    self.mem.set_u16(character_data + 184, self.mem.u16(action_first_frame));
                                }
                            } else {
                                // Increment the frame...
                                self.mem.set_u16(character_data + 184, self.mem.u16(character_data + 184) + 1);
                                if next_action != action {
                                    // Return to the default action...
                                    self.mem[character_data + 187] = 0;
                                    self.mem.set_u16(character_data + 184, self.mem.u16(action_first_frame));
                                }
                            }
                        } else {
                            // Return to the default action...
                            self.mem[character_data + 187] = 0;
                            self.mem.set_u16(character_data + 184, self.mem.u16(action_first_frame));
                        }
                    }
                }

                // Model frame stuff...
                let mut frame_event_flags: u8 = 0;
                let mut skip: u8 = 1;
                if self.mem[character_data + 65] != ACTION_BONING && self.mem.u16(character_data + 42) == 0 {
                    // Character is unpetrified and doing a normal action...
                    if dexterity > 19 {
                        // Characters with high dexterity skip frames in animation to make it appear faster...
                        if dexterity > 39 {
                            if dexterity > 60 {
                                // 2.0x normal rate...
                                skip += 1;
                            } else {
                                // 1.5x normal rate...
                                skip += self.engine.main_game_frame as u8 & 1;
                            }
                        } else {
                            // 1.25x normal rate...
                            skip += (self.engine.main_game_frame & 3 == 3) as u8;
                        }
                    }
                }
                while skip > 0 {
                    let frame = self.mem.u16(character_data + 178);
                    data = self.model_slot_get_ptr(character_data + 256) + 3;
                    num_base_model = self.mem[data] as u16;
                    data += 1;
                    num_bone_frame = self.mem.u16(data);
                    data += 2;
                    action_first_frame = data;
                    data += 256;
                    data += MAX_DDD_SHADOW_TEXTURE;
                    data += num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
                    if (frame as i32) < num_bone_frame as i32 - 1 {
                        next_frame_data = self.mem.u32(data + (frame as u32 + 1) * BONE_FRAME_ENTRY_SIZE);
                        data = self.mem.u32(data + frame as u32 * BONE_FRAME_ENTRY_SIZE);
                    } else {
                        next_frame_data = self.mem.u32(data);
                        if frame < num_bone_frame {
                            data = self.mem.u32(data + frame as u32 * BONE_FRAME_ENTRY_SIZE);
                        } else {
                            data = next_frame_data;
                        }
                    }
                    action = self.mem[data];
                    next_action = self.mem[next_frame_data];

                    // Get the frame events flag...
                    frame_event_flags |= self.mem[data + 1];

                    skip -= 1;
                    if skip > 0 && (frame as i32) < num_bone_frame as i32 - 1 && next_action == action {
                        self.mem.set_u16(character_data + 178, self.mem.u16(character_data + 178) + 1);
                    }
                }
                if self.mem.u16(character_data + 42) > 0 {
                    // Petrified characters don't get frame events...
                    frame_event_flags = 0;
                }

                // Make sure self.rider is either valid or MAX_CHARACTER...
                let mut rider = self.mem.u16(character_data + 106);
                if rider < MAX_CHARACTER
                    && (self.object.main_character_on[rider as usize] as i32 == 0
                        || self.mem.u16(character_ptr(rider as u32) + 164) != i)
                {
                    // Character we think is our rider doesn't recognize us as its mount...  Or rider has been poof'd...
                    self.mem.set_u16(character_data + 106, MAX_CHARACTER);
                    self.mem[character_data + 67] = EVENT_DISMOUNTED;
                    self.fast_run_script(
                        self.object.main_character_script_start[i as usize],
                        FAST_FUNCTION_EVENT,
                        character_data,
                    );
                }

                // Check if the character is mounted...
                let mut mount_data: Ptr = NULL;
                let mount = self.mem.u16(character_data + 164);
                if mount < MAX_CHARACTER {
                    if self.object.main_character_on[mount as usize] != 0 {
                        mount_data = character_ptr(mount as u32);
                        if self.mem.u16(mount_data + 60) & CHAR_CAN_BE_MOUNTED == 0 || self.mem.u16(mount_data + 42) > 0
                        {
                            // Uh oh...  Invalid mount (or mount is petrified)...  Knock 'em off...
                            self.mem.set_u16(character_data + 164, 65535);
                            self.mem[character_data + 65] = ACTION_STAND;
                            self.mem[character_data + 66] = ACTION_STAND;
                            mount_data = NULL;

                            // Give the rider a dismount event...
                            self.mem[character_data + 67] = EVENT_DISMOUNTED;
                            self.fast_run_script(
                                self.object.main_character_script_start[i as usize],
                                FAST_FUNCTION_EVENT,
                                character_data,
                            );
                        }
                    } else {
                        // Invalid mount...  Mount poof'd or somethin'...
                        self.mem.set_u16(character_data + 164, 65535);
                        self.mem[character_data + 65] = ACTION_STAND;
                        self.mem[character_data + 66] = ACTION_STAND;

                        // Give the rider a dismount event...
                        self.mem[character_data + 67] = EVENT_DISMOUNTED;
                        self.fast_run_script(
                            self.object.main_character_script_start[i as usize],
                            FAST_FUNCTION_EVENT,
                            character_data,
                        );
                    }
                }

                // Only do motion updates on characters who're not mounted...
                if mount_data != NULL {
                    // Copy the character's controls over to its mount...
                    if mount != self.mem.u16(LOCAL_PLAYER_CHARACTER)
                        && mount != self.mem.u16(LOCAL_PLAYER_CHARACTER + 2)
                        && mount != self.mem.u16(LOCAL_PLAYER_CHARACTER + 4)
                        && mount != self.mem.u16(LOCAL_PLAYER_CHARACTER + 6)
                    {
                        // But only if the mount is not a player...
                        if self.mem.u16(character_data + 42) == 0 {
                            // Non-petrified characters only...
                            self.mem[mount_data + 36] = if self.mem[character_data + 36] > self.mem[mount_data + 36] {
                                self.mem[character_data + 36]
                            } else {
                                self.mem[mount_data + 36]
                            };
                            self.mem[character_data + 36] = 0;
                            self.mem[mount_data + 37] = if self.mem[character_data + 37] > self.mem[mount_data + 37] {
                                self.mem[character_data + 37]
                            } else {
                                self.mem[mount_data + 37]
                            };
                            self.mem[character_data + 37] = 0;
                            self.mem[mount_data + 38] = if self.mem[character_data + 38] > self.mem[mount_data + 38] {
                                self.mem[character_data + 38]
                            } else {
                                self.mem[mount_data + 38]
                            };
                            self.mem[character_data + 38] = 0;
                            self.mem[mount_data + 39] = if self.mem[character_data + 39] > self.mem[mount_data + 39] {
                                self.mem[character_data + 39]
                            } else {
                                self.mem[mount_data + 39]
                            };
                            self.mem[character_data + 39] = 0;
                            self.mem[mount_data + 198] |= self.mem[character_data + 198];
                            self.mem[character_data + 198] = 0;
                            self.mem[mount_data + 199] = self.mem[character_data + 199];
                            self.mem[character_data + 199] = 0;

                            // Goto xy also...
                            self.mem.set_f32(
                                mount_data + 12,
                                (self.mem.f32(character_data + 12) - self.mem.f32(character_data)
                                    + self.mem.f32(mount_data)
                                    + self.mem.f32(mount_data + 12))
                                    * 0.5,
                            );
                            self.mem.set_f32(
                                mount_data + 16,
                                (self.mem.f32(character_data + 16) - self.mem.f32(character_data + 4)
                                    + self.mem.f32(mount_data + 4)
                                    + self.mem.f32(mount_data + 16))
                                    * 0.5,
                            );
                        } else {
                            // Petrified characters don't make very good drivers...
                            self.mem[character_data + 36] = 0;
                            self.mem[character_data + 37] = 0;
                            self.mem[character_data + 38] = 0;
                            self.mem[character_data + 39] = 0;
                            self.mem[character_data + 198] = 0;
                            self.mem[character_data + 199] = 0;
                            self.mem[mount_data + 36] = self.mem[character_data + 36];
                            self.mem[mount_data + 37] = self.mem[character_data + 37];
                            self.mem[mount_data + 38] = self.mem[character_data + 38];
                            self.mem[mount_data + 39] = self.mem[character_data + 39];
                            self.mem[mount_data + 198] = self.mem[character_data + 198];
                            self.mem[mount_data + 199] = self.mem[character_data + 199];
                            self.mem.set_f32(mount_data + 12, self.mem.f32(mount_data));
                            self.mem.set_f32(mount_data + 16, self.mem.f32(mount_data + 4));
                        }
                    }

                    // Drown timer for rider...
                    if ((self.mem.f32(position_xyz + 8) + height) < self.room.room_water_level
                        && self.room.room_water_type != WATER_TYPE_LAVA)
                        || (self.mem.f32(position_xyz + 8) < self.room.room_water_level
                            && self.room.room_water_type == WATER_TYPE_LAVA
                            && self.mem.i8(character_data + 100) < 4)
                    {
                        // DefFire of 4 prevents lava damage...
                        if self.mem[character_data + 82] > 0
                            && self.mem[character_data + 80] < 255
                            && (self.mem[character_data + 105] & VIRTUE_FLAG_NO_DROWN == 0
                                || self.room.room_water_type == WATER_TYPE_LAVA)
                        {
                            self.mem[character_data + 49] += 1;
                            if self.mem[character_data + 49]
                                >= self.water.drown_delay[self.mem[character_data + 100] as usize]
                            {
                                // Amount of time before damage based on DefFire for lava...
                                // Uh, oh...  We flipped the drown timer...  That means we gotta do some damage...
                                // Decrement Hits...  Increment Taps...
                                if self.mem[character_data + 82] > 0 {
                                    self.mem[character_data + 82] -= 1;
                                    self.mem[character_data + 81] += 1;
                                }

                                // Spawn a damage particle...
                                if self.room.room_water_type != WATER_TYPE_SAND {
                                    let child_data = self.obj_spawn(
                                        PARTICLE,
                                        self.mem.f32(position_xyz),
                                        self.mem.f32(position_xyz + 4),
                                        self.mem.f32(position_xyz + 8)
                                            + (self.mem[character_data + 175] as i32 - 1) as f32,
                                        self.damage.pnumber_file,
                                        MAX_PARTICLE,
                                    );
                                    if child_data != NULL {
                                        // Tint the number...
                                        if self.room.room_water_type == WATER_TYPE_WATER {
                                            self.mem[child_data + 48] = 255;
                                            self.mem[child_data + 49] = 255;
                                            self.mem[child_data + 50] = 255;
                                        } else {
                                            self.mem[child_data + 48] = 255;
                                            self.mem[child_data + 49] = 50;
                                            self.mem[child_data + 50] = 0;
                                            self.mem.set_u16(
                                                character_data + 168,
                                                self.mem[character_data + 49] as u16 + 15,
                                            );
                                        }
                                        self.mem[child_data + 51] = 1;
                                    }
                                }

                                // Reset drown timer...
                                self.mem[character_data + 49] = 0;

                                // Call the event function if the drowning killed the character...
                                if self.mem[character_data + 82] == 0 {
                                    self.mem[character_data + 67] = EVENT_DAMAGED;
                                    self.damage.global_attacker = i;
                                    self.damage.global_attack_spin = self.mem.u16(character_data + 56) + 32768;
                                    self.fast_run_script(
                                        self.object.main_character_script_start[i as usize],
                                        FAST_FUNCTION_EVENT,
                                        character_data,
                                    );
                                } else {
                                    // Otherwise call the drown event, so we know to spawn some bubbles...
                                    self.mem[character_data + 67] = EVENT_DROWN;
                                    self.fast_run_script(
                                        self.object.main_character_script_start[i as usize],
                                        FAST_FUNCTION_EVENT,
                                        character_data,
                                    );
                                }
                            }
                        }
                    } else {
                        // Reset drown timer...
                        self.mem[character_data + 49] = 0;
                    }

                    // Save our floor height for later...
                    self.character.global_collision_z = -9999.0;
                    self.char_floor_point(position_xyz);
                    self.mem.set_f32(character_data + 44, self.character.global_collision_z);
                } else {
                    // Do the button press/unpress/timers script calls...  Only if not petrified...
                    if self.mem.u16(character_data + 42) == 0 {
                        for j in 0..4u16 {
                            // Button hold timer...  Unpress'd when it hits 0...
                            if self.mem[character_data + (36 + j as u32)] > 0 {
                                self.mem[character_data + (36 + j as u32)] -= 1;
                                if self.mem[character_data + (36 + j as u32)] == 0 {
                                    self.mem[character_data + 198] |= (16 << j) as u8;
                                }
                            }

                            // Button press scripts...
                            self.engine.global_button_handled = false;
                            if self.mem[character_data + 198] as i32 & 1 << j != 0 {
                                self.mem[character_data + 67] = j as u8;
                                self.fast_run_script(
                                    self.object.main_character_script_start[i as usize],
                                    FAST_FUNCTION_BUTTONEVENT,
                                    character_data,
                                );
                                if self.engine.global_button_handled {
                                    self.mem[character_data + 198] &= 255 - (1 << j) as u8;
                                }
                            }

                            // Button release scripts...
                            self.engine.global_button_handled = false;
                            if self.mem[character_data + 198] as i32 & 16 << j != 0 {
                                // Turn off any presses to same button......
                                self.mem[character_data + 198] &= 255 - (1 << j) as u8;

                                self.mem[character_data + 67] = j as u8 | 8;
                                self.fast_run_script(
                                    self.object.main_character_script_start[i as usize],
                                    FAST_FUNCTION_BUTTONEVENT,
                                    character_data,
                                );
                                if self.engine.global_button_handled {
                                    self.mem[character_data + 198] &= 255 - (16 << j) as u8;
                                }
                            }
                        }
                    }

                    // Rotate to face the desired x, y coordinates
                    let mut turning = false;
                    if self.character.action_can_turn[(self.mem[character_data + 65] & (ACTION_MAX as u8 - 1)) as usize]
                        && self.mem.u16(character_data + 42) == 0
                    {
                        // Character is able to turn...
                        x = self.mem.f32(character_data + 12);
                        y = self.mem.f32(character_data + 16);
                        x -= self.mem.f32(position_xyz);
                        y -= self.mem.f32(position_xyz + 4);
                        if x * x + y * y > 1.00 {
                            // Gotoxy is at least a little bit away from our character...  Start doin' a
                            // walk action, if we're standing still...
                            if self.mem[character_data + 65] == ACTION_STAND {
                                if self.mem.u16(character_data + 60) & CHAR_FINISH_ACTION == 0 {
                                    // Some characters wait until current action is done before switchin'...
                                    self.mem[character_data + 65] = ACTION_WALK;
                                }
                                self.mem[character_data + 66] = ACTION_WALK;
                            }
                            if self.mem[character_data + 65] == ACTION_SWIM {
                                self.mem[character_data + 65] = ACTION_SWIM_FORWARD;
                                self.mem[character_data + 66] = ACTION_SWIM;
                            }

                            // Gradually spin around to face the desired direction
                            // !!!BAD!!!
                            // !!!BAD!!!  Get rid of atan()...  Maybe do every 16 frames or so (save desired facing in character data)...  Maybe some lookup thing...
                            // !!!BAD!!!
                            let desired_facing = (atan2(y, x) * (65535.0 / (2.0 * PI))) as i32 as i16 as u16;
                            let current_facing = self.mem.u16(character_data + 56);
                            let spin_rate = self.mem.u16(character_data + 58);
                            let spin_difference = desired_facing as i16 - current_facing as i16;
                            if spin_difference > 0 {
                                if (spin_difference as i32) < spin_rate as i32 {
                                    self.mem.set_u16(character_data + 56, desired_facing);
                                } else {
                                    self.mem
                                        .set_u16(character_data + 56, self.mem.u16(character_data + 56) + spin_rate);
                                    turning = true;
                                }
                            } else {
                                if -(spin_difference as i32) < spin_rate as i32 {
                                    self.mem.set_u16(character_data + 56, desired_facing);
                                } else {
                                    self.mem
                                        .set_u16(character_data + 56, self.mem.u16(character_data + 56) - spin_rate);
                                    turning = true;
                                }
                            }
                        } else {
                            // Very close to goto point...  Should stop...
                            if self.mem[character_data + 65] == ACTION_WALK {
                                if self.mem.u16(character_data + 60) & CHAR_FINISH_ACTION == 0 {
                                    // Some characters wait until current action is done before switchin'...
                                    self.mem[character_data + 65] = ACTION_STAND;
                                }
                                self.mem[character_data + 66] = ACTION_STAND;

                                // Give us a hit waypoint event for the script to chew on...
                                rider = self.mem.u16(character_data + 106);
                                if rider >= MAX_CHARACTER {
                                    // Normal character...
                                    self.mem[character_data + 67] = EVENT_HIT_WAYPOINT;
                                    self.fast_run_script(
                                        self.object.main_character_script_start[i as usize],
                                        FAST_FUNCTION_EVENT,
                                        character_data,
                                    );
                                } else {
                                    // A mount has reached its waypoint...  Give its rider the hit waypoint event...
                                    if self.object.main_character_on[rider as usize] != 0 {
                                        self.mem[character_ptr(rider as u32) + 67] = EVENT_HIT_WAYPOINT;
                                        self.fast_run_script(
                                            self.object.main_character_script_start[rider as usize],
                                            FAST_FUNCTION_EVENT,
                                            character_ptr(rider as u32),
                                        );
                                    } else {
                                        // Rider seems to be invalid...
                                        self.mem.set_u16(character_data + 106, MAX_CHARACTER);
                                        self.mem[character_data + 67] = EVENT_HIT_WAYPOINT;
                                        self.fast_run_script(
                                            self.object.main_character_script_start[i as usize],
                                            FAST_FUNCTION_EVENT,
                                            character_data,
                                        );
                                    }
                                }
                            }
                        }
                    }

                    // Update motion...  Gravity...
                    if self.mem.u16(character_data + 60) & CHAR_GRAVITY_ON != 0 {
                        self.mem.set_f32(velocity_xyz + 8, self.mem.f32(velocity_xyz + 8) + GRAVITY);
                    }

                    // Get the size of the bounding box...
                    let mut boxsize = self.mem.f32(character_data + 160);
                    if self.mem.u16(character_data + 60) & CHAR_LITTLE_BOX != 0 {
                        boxsize = 1.0;
                    }

                    // Setup stuff...
                    let mut on_ground = ((self.mem.u16(character_data + 60) & CHAR_ON_PLATFORM) >> 8) as u8; // Usually FALSE, unless we stood on a platform last collision update...
                    self.mem.set_u16(character_data + 60, self.mem.u16(character_data + 60) & !CHAR_ON_PLATFORM);

                    // Do the character-terrain collisions...
                    self.character.global_collision_hit_wall = false;
                    if self.mem[character_data + 96] & OTHER_FLAG_NO_WALL_COLLIDE != 0 {
                        // Oops...  Looks like we can pass through terrain...  Never mind...
                        self.character.global_collision_z = -999.0;
                    } else {
                        // Check the heightmap a bunch of times (several samples in concentric circles)...
                        let mut j: u16 = 0;
                        while j < NUMBER_OF_COLLISION_ITERATIONS {
                            self.character.global_collision_vx = 0.0;
                            self.character.global_collision_vy = 0.0;
                            self.character.global_collision_z = -9999.0;
                            self.character.global_collision_fail_count = 0;

                            let mut k: u16 = 0;
                            while k < NUM_SINE_ENTRIES as u16 {
                                sine = self.common.sine_table[k as usize] * boxsize;
                                cosine = self.common.cosine_table[k as usize] * boxsize;
                                self.char_collision_point(position_xyz, velocity_xyz, sine, cosine);
                                k += 256;
                            }

                            // Did we hit a wall?
                            if self.character.global_collision_fail_count != 0 {
                                // Yup we did...  Now we'll have to modify our velocity and do the
                                // checks again until it works...
                                x = self.mem.f32(velocity_xyz) * self.mem.f32(velocity_xyz)
                                    + self.mem.f32(velocity_xyz + 4) * self.mem.f32(velocity_xyz + 4);
                                y = self.character.global_collision_vx * self.character.global_collision_vx
                                    + self.character.global_collision_vy * self.character.global_collision_vy;
                                // Scale the velocity correction amount (global_collision_v's) to match
                                // the old in magnitude (but not direction)...
                                x = sqrt(x / y);
                                self.character.global_collision_vx *= x;
                                self.character.global_collision_vy *= x;
                                // Then do a weighted average of 'em for our new velocity...
                                self.mem.set_f32(
                                    velocity_xyz,
                                    self.mem.f32(velocity_xyz) * 0.80 + self.character.global_collision_vx * 0.40,
                                );
                                self.mem.set_f32(
                                    velocity_xyz + 4,
                                    self.mem.f32(velocity_xyz + 4) * 0.80 + self.character.global_collision_vy * 0.40,
                                );
                            } else {
                                // Nope, we're okay to move this character...  Stop iterating through
                                // these collision checks...
                                j = NUMBER_OF_COLLISION_ITERATIONS;
                            }
                            j += 1;
                        }
                        if self.character.global_collision_fail_count != 0 {
                            // Even our last check failed...  Looks like we'll just have to stop movement...
                            self.mem.set_f32(velocity_xyz, 0.0);
                            self.mem.set_f32(velocity_xyz + 4, 0.0);
                            self.character.global_collision_z = self.mem.f32(character_data + 44);
                            // Use floor height from last position...
                        }
                        // Save our floor height for later...
                        self.char_floor_point(position_xyz);
                    }
                    self.mem.set_f32(character_data + 44, self.character.global_collision_z);

                    // Actually move the character...  At this point our velocity has been approved...  Wherever we end up should be safe for our character to fit in (not bumping any walls)...  At least that's how it's supposed to work...
                    self.mem.set_f32(position_xyz, self.mem.f32(position_xyz) + self.mem.f32(velocity_xyz));
                    self.mem.set_f32(position_xyz + 4, self.mem.f32(position_xyz + 4) + self.mem.f32(velocity_xyz + 4));
                    self.mem.set_f32(position_xyz + 8, self.mem.f32(position_xyz + 8) + self.mem.f32(velocity_xyz + 8));

                    // Stop character from passing through ceiling...
                    self.mem.set_f32(
                        position_xyz + 8,
                        if self.mem.f32(position_xyz + 8) > ROOM_CEILING_BUMP_Z {
                            ROOM_CEILING_BUMP_Z
                        } else {
                            self.mem.f32(position_xyz + 8)
                        },
                    );

                    // Now check to see if the character hit the floor below 'em...
                    if self.mem.f32(position_xyz + 8)
                        < self.character.global_collision_z - self.mem.f32(velocity_xyz + 8) + 0.25
                        && self.mem.f32(velocity_xyz + 8) < 0.0
                    {
                        // Character is below the ground and sinking...  Raise 'em up...
                        self.mem.set_f32(
                            position_xyz + 8,
                            if self.mem.f32(position_xyz + 8) - self.mem.f32(velocity_xyz + 8) + 0.25
                                > self.character.global_collision_z
                            {
                                self.character.global_collision_z
                            } else {
                                self.mem.f32(position_xyz + 8) - self.mem.f32(velocity_xyz + 8) + 0.25
                            },
                        );
                        on_ground = 1;
                    }

                    // Now check if the character is hovering...
                    if self.mem.u16(character_data + 60) & CHAR_HOVER_ON != 0 {
                        y = if self.room.room_water_level > self.character.global_collision_z {
                            self.room.room_water_level
                        } else {
                            self.character.global_collision_z
                        };
                        y += 1.0;
                        self.mem.set_f32(
                            character_data + 20,
                            if self.mem.f32(character_data + 20) < y {
                                self.mem.f32(character_data + 20) * 0.80 + y * 0.20
                            } else {
                                self.mem.f32(character_data + 20)
                            },
                        );

                        y = if self.mem.u16(character_data + 42) == 0 {
                            0.5 * self.common.sine_table
                                [(((self.engine.main_game_frame + ((i as u32) << 3)) & 63) as usize) << 6]
                        } else {
                            0.0
                        }; // Waver amount, or 0.0 if petrified...
                        y += self.mem.f32(character_data + 20); // plus hoverz...
                        self.mem.set_f32(
                            velocity_xyz + 8,
                            (y - self.mem.f32(position_xyz + 8)) * 0.01 + self.mem.f32(velocity_xyz + 8) * 0.90,
                        );
                        self.mem.set_f32(
                            velocity_xyz + 8,
                            if on_ground != 0 && self.mem.f32(velocity_xyz + 8) < 0.0 {
                                0.0
                            } else {
                                self.mem.f32(velocity_xyz + 8)
                            },
                        ); // Don't allow movement below ground...
                        on_ground = 0;
                    }

                    // Give the character a hit wall event...
                    if self.character.global_collision_hit_wall {
                        // Check the wall collision delay timer (only give an event if this is 0, to prevent getting lots of events)
                        if self.mem[character_data + 191] == 0 {
                            self.mem[character_data + 191] = WALL_COLLISION_DELAY;
                            self.mem[character_data + 67] = EVENT_HIT_WALL;
                            self.fast_run_script(
                                self.object.main_character_script_start[i as usize],
                                FAST_FUNCTION_EVENT,
                                character_data,
                            );
                        }
                    }

                    // Do water checks...
                    let in_water = self.mem.f32(position_xyz + 8) < self.room.room_water_level;
                    if in_water {
                        // Character is in water/lava/sand area...
                        if self.mem.u16(character_data + 60) & CHAR_IN_WATER == 0 {
                            self.mem.set_u16(character_data + 60, self.mem.u16(character_data + 60) | CHAR_IN_WATER);

                            // Call the water event for making splashes...
                            self.mem[character_data + 67] = EVENT_HIT_WATER;
                            self.fast_run_script(
                                self.object.main_character_script_start[i as usize],
                                FAST_FUNCTION_EVENT,
                                character_data,
                            );
                            if self.room.room_water_type == WATER_TYPE_LAVA && self.mem.i8(character_data + 100) < 4 {
                                self.mem.set_u16(
                                    character_data + 168,
                                    self.water.drown_delay[self.mem[character_data + 100] as usize] as u16 + 15,
                                );
                            }
                        }

                        // Drown timer...
                        if ((self.mem.f32(position_xyz + 8) + height - 1.0) < self.room.room_water_level
                            && self.room.room_water_type != WATER_TYPE_LAVA)
                            || (self.mem.f32(position_xyz + 8) < self.room.room_water_level
                                && self.room.room_water_type == WATER_TYPE_LAVA
                                && self.mem.i8(character_data + 100) < 4)
                        {
                            // DefFire of 4 prevents lava damage...
                            if self.mem[character_data + 82] > 0
                                && self.mem[character_data + 80] < 255
                                && (self.mem[character_data + 105] & VIRTUE_FLAG_NO_DROWN == 0
                                    || self.room.room_water_type == WATER_TYPE_LAVA)
                            {
                                self.mem[character_data + 49] += 1;
                                if self.mem[character_data + 49]
                                    >= self.water.drown_delay[self.mem[character_data + 100] as usize]
                                {
                                    // Amount of time before damage based on DefFire for lava...
                                    // Uh, oh...  We flipped the drown timer...  That means we gotta do some damage...
                                    // Decrement Hits...  Increment Taps...
                                    if self.mem[character_data + 82] > 0 {
                                        self.mem[character_data + 82] -= 1;
                                        self.mem[character_data + 81] += 1;
                                    }

                                    // Spawn a damage particle...
                                    if self.room.room_water_type != WATER_TYPE_SAND {
                                        let child_data = self.obj_spawn(
                                            PARTICLE,
                                            self.mem.f32(position_xyz),
                                            self.mem.f32(position_xyz + 4),
                                            self.mem.f32(position_xyz + 8)
                                                + (self.mem[character_data + 175] as i32 - 1) as f32,
                                            self.damage.pnumber_file,
                                            MAX_PARTICLE,
                                        );
                                        if child_data != NULL {
                                            // Tint the number...
                                            if self.room.room_water_type == WATER_TYPE_WATER {
                                                self.mem[child_data + 48] = 255;
                                                self.mem[child_data + 49] = 255;
                                                self.mem[child_data + 50] = 255;
                                            } else {
                                                self.mem[child_data + 48] = 255;
                                                self.mem[child_data + 49] = 50;
                                                self.mem[child_data + 50] = 0;
                                                self.mem.set_u16(
                                                    character_data + 168,
                                                    self.mem[character_data + 49] as u16 + 15,
                                                );
                                            }
                                            self.mem[child_data + 51] = 1;
                                        }
                                    }

                                    // Reset drown timer...
                                    self.mem[character_data + 49] = 0;

                                    // Call the event function if the drowning killed the character...
                                    if self.mem[character_data + 82] == 0 {
                                        self.mem[character_data + 67] = EVENT_DAMAGED;
                                        self.damage.global_attacker = i;
                                        self.damage.global_attack_spin = self.mem.u16(character_data + 56) + 32768;
                                        self.fast_run_script(
                                            self.object.main_character_script_start[i as usize],
                                            FAST_FUNCTION_EVENT,
                                            character_data,
                                        );
                                    } else {
                                        // Otherwise call the drown event, so we know to spawn some bubbles...
                                        self.mem[character_data + 67] = EVENT_DROWN;
                                        self.fast_run_script(
                                            self.object.main_character_script_start[i as usize],
                                            FAST_FUNCTION_EVENT,
                                            character_data,
                                        );
                                    }
                                }
                            }
                        } else {
                            // Reset drown timer...
                            self.mem[character_data + 49] = 0;

                            // Give us some ripples...
                            if ((self.engine.main_game_frame + i as u32) & 7) < 1 {
                                self.mem[character_data + 67] = EVENT_RIPPLE;
                                self.fast_run_script(
                                    self.object.main_character_script_start[i as usize],
                                    FAST_FUNCTION_EVENT,
                                    character_data,
                                );
                            }
                        }

                        // Make the character sink or swim depending on flag...
                        if self.room.room_water_type == WATER_TYPE_LAVA {
                            self.mem.set_f32(velocity_xyz + 8, self.mem.f32(velocity_xyz + 8) * 0.60);
                            on_ground = 1;
                        } else if self.room.room_water_type == WATER_TYPE_SAND {
                            if self.mem.f32(velocity_xyz + 8) < GRAVITY * -0.5 {
                                self.mem.set_f32(velocity_xyz + 8, GRAVITY * -0.5);
                            }
                            on_ground = 1;
                        } else {
                            let can_swim = self.mem.u16(action_first_frame + 48) != 65535
                                && self.mem[character_data + 82] > 0
                                && self.mem.u16(character_data + 42) == 0;
                            if can_swim {
                                // Swim action...
                                if on_ground == 0
                                    && (self.mem.f32(position_xyz + 8) + height * 0.50) < self.room.room_water_level
                                {
                                    self.mem[character_data + 66] = ACTION_SWIM;
                                }

                                // Float on surface...  Bouy'd up by percentage of height under water...
                                if height < 2.1 {
                                    y = self.room.room_water_level - self.mem.f32(position_xyz + 8) + 4.0;
                                } else {
                                    y = self.room.room_water_level - self.mem.f32(position_xyz + 8) + 2.20;
                                }
                                y += 0.25
                                    * self.common.sine_table
                                        [(((self.engine.main_game_frame + ((i as u32) << 3)) & 63) as usize) << 6]; // waver amount...
                                self.mem
                                    .set_f32(velocity_xyz + 8, self.mem.f32(velocity_xyz + 8) - (GRAVITY * y * 0.25));
                                if self.mem.f32(velocity_xyz + 8) > 2.0 {
                                    // Limit rise rate so characters don't go shooting out of the water...
                                    self.mem.set_f32(velocity_xyz + 8, 2.0);
                                }
                            }
                            self.mem.set_f32(velocity_xyz + 8, self.mem.f32(velocity_xyz + 8) * 0.90);
                        }
                    } else {
                        self.mem.set_u16(character_data + 60, self.mem.u16(character_data + 60) & !CHAR_IN_WATER);
                        if self.mem[character_data + 66] == ACTION_SWIM {
                            self.mem[character_data + 65] = ACTION_STAND;
                            self.mem[character_data + 66] = ACTION_STAND;
                        }

                        // Reset drown timer...
                        self.mem[character_data + 49] = 0;

                        // Pit hurt...
                        if self.mem.f32(position_xyz + 8) < ROOM_PIT_HURT_LEVEL
                            && self.mem.u16(character_data + 60) & CHAR_HOVER_ON == 0
                        {
                            // Call the pit event function...  Should poof character and play scream sound...
                            self.mem[character_data + 67] = EVENT_FELL_IN_PIT;
                            self.fast_run_script(
                                self.object.main_character_script_start[i as usize],
                                FAST_FUNCTION_EVENT,
                                character_data,
                            );
                        }
                    }

                    if on_ground != 0 {
                        if self.mem.u16(character_data + 60) & CHAR_FALL_ON != 0 {
                            self.mem.set_u16(character_data + 60, self.mem.u16(character_data + 60) & !CHAR_FALL_ON);
                            // Call the event function
                            self.mem[character_data + 67] = EVENT_HIT_FLOOR;
                            self.fast_run_script(
                                self.object.main_character_script_start[i as usize],
                                FAST_FUNCTION_EVENT,
                                character_data,
                            );
                        }
                        self.mem.set_u16(character_data + 60, self.mem.u16(character_data + 60) | CHAR_ON_GROUND);
                    } else {
                        self.mem.set_u16(character_data + 60, self.mem.u16(character_data + 60) & !CHAR_ON_GROUND);
                    }

                    // Generate the character's matrix...
                    x = 1.0;
                    sine = self.common.sine_table[(self.mem.u16(character_data + 56) >> 4) as usize];
                    cosine = self.common.cosine_table[(self.mem.u16(character_data + 56) >> 4) as usize];

                    // Flatten'd characters...
                    if self.mem[character_data + 48] < 255 {
                        x = (255 - self.mem[character_data + 48] as i32) as f32 * ONE_OVER_512 + 1.0;
                        sine *= x;
                        cosine *= x;
                        x = self.mem[character_data + 48] as f32 * ONE_OVER_256;
                        let mut j =
                            self.mem[character_data + 48] as u16 + (self.mem[character_data + 48] >> 4) as u16 + 1;
                        if j > 255 {
                            j = 255;
                        }
                        self.mem[character_data + 48] = j as u8;
                    }

                    // Side
                    self.mem.set_f32(character_data + 108, sine);
                    self.mem.set_f32(character_data + 112, -cosine);
                    self.mem.set_f32(character_data + 116, 0.0);

                    // Front
                    self.mem.set_f32(character_data + 120, cosine);
                    self.mem.set_f32(character_data + 124, sine);
                    self.mem.set_f32(character_data + 128, 0.0);

                    // Up
                    self.mem.set_f32(character_data + 132, 0.0);
                    self.mem.set_f32(character_data + 136, 0.0);
                    self.mem.set_f32(character_data + 140, x);

                    // Give character velocity for next time, based on frame...  If character isn't
                    // on the ground, velocity is kept from last frame...
                    if on_ground != 0 {
                        // Do we need to stop swimming?
                        if self.mem[character_data + 66] == ACTION_SWIM {
                            self.mem[character_data + 66] = ACTION_STAND;
                        }

                        // Get the movement offset from the current frame
                        let mut velx = self.mem.f32(data + 3);
                        let mut vely = self.mem.f32(data + 7);

                        velx = velx + velx * dexterity as f32 * 0.02;
                        vely = vely + vely * dexterity as f32 * 0.02;

                        self.mem.set_f32(
                            velocity_xyz,
                            self.mem.f32(character_data + 108) * velx + self.mem.f32(character_data + 120) * vely,
                        );
                        self.mem.set_f32(
                            velocity_xyz + 4,
                            self.mem.f32(character_data + 112) * velx + self.mem.f32(character_data + 124) * vely,
                        );

                        if (turning && self.mem[character_data + 104] & MORE_FLAG_FAST_TURN == 0) || in_water {
                            self.mem.set_f32(velocity_xyz, self.mem.f32(velocity_xyz) * 0.5);
                            self.mem.set_f32(velocity_xyz + 4, self.mem.f32(velocity_xyz + 4) * 0.5);

                            if in_water && self.room.room_water_type != WATER_TYPE_WATER {
                                // Sand and lava slow us down more than water...
                                self.mem.set_f32(velocity_xyz, self.mem.f32(velocity_xyz) * 0.75);
                                self.mem.set_f32(velocity_xyz + 4, self.mem.f32(velocity_xyz + 4) * 0.75);
                            }
                        }

                        // Bounce off ground just a little bit...
                        if self.mem.f32(velocity_xyz + 8) < 0.0 && !in_water {
                            self.mem.set_f32(velocity_xyz + 8, self.mem.f32(velocity_xyz + 8) * BOUNCE_SCALE);
                        }
                    } else {
                        if (ACTION_JUMP_BEGIN..=ACTION_JUMP_END).contains(&action)
                            || (ACTION_DOUBLE_BEGIN..=ACTION_DOUBLE_END).contains(&action)
                        {
                            // Jumping creature...  Allow direct control with goto point...
                            let mut vely = self.mem.f32(data + 7) * 3.75;
                            vely = vely + vely * dexterity as f32 * 0.02;

                            x = self.mem.f32(character_data + 12);
                            y = self.mem.f32(character_data + 16);
                            x -= self.mem.f32(position_xyz);
                            y -= self.mem.f32(position_xyz + 4);
                            let mut velx = x * x + y * y;
                            velx = sqrt(velx);
                            velx += 1.0; // Prevents divide by 0 and shakiness associated with small goto offset...
                            vely /= velx;
                            x *= vely;
                            y *= vely;
                            if self.mem.u16(character_data + 60) & CHAR_HOVER_ON != 0 {
                                // Flying characters have custom friction and poor acceleration...
                                self.mem.set_f32(velocity_xyz, self.mem.f32(velocity_xyz) + (x * 0.1));
                                self.mem.set_f32(velocity_xyz + 4, self.mem.f32(velocity_xyz + 4) + (y * 0.1));
                                self.mem.set_f32(
                                    velocity_xyz,
                                    self.mem.f32(velocity_xyz) * self.mem.f32(character_data + 212),
                                ); // 0.95f;
                                self.mem.set_f32(
                                    velocity_xyz + 4,
                                    self.mem.f32(velocity_xyz + 4) * self.mem.f32(character_data + 212),
                                ); // 0.95f;
                            } else {
                                // Jumping characters have high friction for better control...
                                self.mem.set_f32(velocity_xyz, self.mem.f32(velocity_xyz) + x);
                                self.mem.set_f32(velocity_xyz + 4, self.mem.f32(velocity_xyz + 4) + y);
                                self.mem.set_f32(velocity_xyz, self.mem.f32(velocity_xyz) * 0.75);
                                self.mem.set_f32(velocity_xyz + 4, self.mem.f32(velocity_xyz + 4) * 0.75);
                            }
                        } else {
                            // Swimming or Hovering creature...
                            let mut velx = self.mem.f32(data + 3) * 0.025;
                            let mut vely = self.mem.f32(data + 7) * 0.025;
                            velx = velx + velx * dexterity as f32 * 0.02;
                            vely = vely + vely * dexterity as f32 * 0.02;
                            self.mem.set_f32(
                                velocity_xyz,
                                self.mem.f32(velocity_xyz)
                                    + (self.mem.f32(character_data + 108) * velx
                                        + self.mem.f32(character_data + 120) * vely),
                            );
                            self.mem.set_f32(
                                velocity_xyz + 4,
                                self.mem.f32(velocity_xyz + 4)
                                    + (self.mem.f32(character_data + 112) * velx
                                        + self.mem.f32(character_data + 124) * vely),
                            );
                            self.mem.set_f32(velocity_xyz, self.mem.f32(velocity_xyz) * 0.975);
                            self.mem.set_f32(velocity_xyz + 4, self.mem.f32(velocity_xyz + 4) * 0.975);
                        }
                    }
                }

                // Do frame events and callback...
                if frame_event_flags & 15 != 0 {
                    self.mem[character_data + 67] = frame_event_flags;
                    self.fast_run_script(
                        self.object.main_character_script_start[i as usize],
                        FAST_FUNCTION_FRAMEEVENT,
                        character_data,
                    );
                }

                // Action animations...
                if self.mem[character_data + 65] != ACTION_BONING {
                    // Start a new action if .action isn't what it was before...  Only allow if not petrified...
                    if action != self.mem[character_data + 65] && self.mem.u16(character_data + 42) == 0 {
                        // Start a new action...
                        self.mem.set_u16(
                            character_data + 178,
                            self.mem.u16(action_first_frame + self.mem[character_data + 65] as u32 * 2),
                        );
                        if self.mem.u16(character_data + 178) == 65535 {
                            // Action wasn't found...
                            if self.mem[character_data + 65] >= ACTION_BASH_LEFT
                                && self.mem[character_data + 65] <= ACTION_SLASH_RIGHT
                            {
                                // Tried to do an attack action...  Try a different attack instead...
                                let j = (self.mem[character_data + 65] & 1) as u16;
                                if self.mem.u16(action_first_frame + (ACTION_BASH_LEFT as u32 | j as u32) * 2) != 65535
                                {
                                    // Bash action is valid...
                                    self.mem[character_data + 65] = ACTION_BASH_LEFT | j as u8;
                                    self.mem.set_u16(
                                        character_data + 178,
                                        self.mem.u16(action_first_frame + self.mem[character_data + 65] as u32 * 2),
                                    );
                                } else if self.mem.u16(action_first_frame + (ACTION_THRUST_LEFT as u32 | j as u32) * 2)
                                    != 65535
                                {
                                    // Thrust action is valid...
                                    self.mem[character_data + 65] = ACTION_THRUST_LEFT | j as u8;
                                    self.mem.set_u16(
                                        character_data + 178,
                                        self.mem.u16(action_first_frame + self.mem[character_data + 65] as u32 * 2),
                                    );
                                } else if self.mem.u16(action_first_frame + (ACTION_SLASH_LEFT as u32 | j as u32) * 2)
                                    != 65535
                                {
                                    // Slash action is valid...
                                    self.mem[character_data + 65] = ACTION_SLASH_LEFT | j as u8;
                                    self.mem.set_u16(
                                        character_data + 178,
                                        self.mem.u16(action_first_frame + self.mem[character_data + 65] as u32 * 2),
                                    );
                                } else {
                                    // Default to stand or jump action...
                                    if self.mem.u16(action_first_frame + 2) != 65535 {
                                        self.mem[character_data + 65] = ACTION_STAND;
                                    } else {
                                        self.mem[character_data + 65] = ACTION_JUMP;
                                    }
                                    self.mem.set_u16(
                                        character_data + 178,
                                        self.mem.u16(action_first_frame + self.mem[character_data + 65] as u32 * 2),
                                    );
                                }
                            } else {
                                // Default to stand or jump action...
                                if self.mem.u16(action_first_frame + 2) != 65535 {
                                    self.mem[character_data + 65] = ACTION_STAND;
                                } else {
                                    self.mem[character_data + 65] = ACTION_JUMP;
                                }
                                self.mem.set_u16(
                                    character_data + 178,
                                    self.mem.u16(action_first_frame + self.mem[character_data + 65] as u32 * 2),
                                );
                            }
                        }
                    } else {
                        // Increment the frame...  Only if not petrified...
                        if self.mem.u16(character_data + 42) == 0 {
                            self.mem.set_u16(character_data + 178, self.mem.u16(character_data + 178) + 1);
                            if next_action != self.mem[character_data + 65] {
                                // Done with this action...  Return to the default action...
                                self.mem[character_data + 65] = self.mem[character_data + 66];
                                self.mem.set_u16(
                                    character_data + 178,
                                    self.mem.u16(action_first_frame + self.mem[character_data + 65] as u32 * 2),
                                );
                                if self.mem.u16(character_data + 178) == 65535 {
                                    // Default to stand or jump action
                                    if self.mem.u16(action_first_frame + 2) != 65535 {
                                        self.mem[character_data + 65] = ACTION_STAND;
                                    } else {
                                        self.mem[character_data + 65] = ACTION_JUMP;
                                    }
                                    self.mem[character_data + 66] = self.mem[character_data + 65];
                                    self.mem.set_u16(
                                        character_data + 178,
                                        self.mem.u16(action_first_frame + self.mem[character_data + 65] as u32 * 2),
                                    );
                                }
                            }
                        }
                    }
                }
                // !!!BAD!!!
                // !!!BAD!!!
                // !!!BAD!!!
                // !!!BAD!!!
                // !!!BAD!!!
                // !!!BAD!!!
                // Wall collision delay timer
                if self.mem[character_data + 191] != 0 {
                    self.mem[character_data + 191] -= 1;
                }

                // Refresh timer
                if self.mem.u16(character_data + 52) > 0 {
                    self.mem.set_u16(character_data + 52, self.mem.u16(character_data + 52) - 1);
                    if self.mem.u16(character_data + 52) == 0 {
                        // Call the refresh function
                        self.fast_run_script(
                            self.object.main_character_script_start[i as usize],
                            FAST_FUNCTION_REFRESH,
                            character_data,
                        );
                    }
                }

                // Event timer
                if self.mem.u16(character_data + 54) > 0 {
                    self.mem.set_u16(character_data + 54, self.mem.u16(character_data + 54) - 1);
                    if self.mem.u16(character_data + 54) == 0 {
                        // Call the event handler...
                        self.mem[character_data + 67] = EVENT_TIMER;
                        self.fast_run_script(
                            self.object.main_character_script_start[i as usize],
                            FAST_FUNCTION_EVENT,
                            character_data,
                        );
                    }
                }

                // Secondary event timer
                if self.mem.u16(character_data + 200) > 0 {
                    self.mem.set_u16(character_data + 200, self.mem.u16(character_data + 200) - 1);
                    if self.mem.u16(character_data + 200) == 0 {
                        // Call the event handler...
                        self.mem[character_data + 67] = EVENT_SECONDARY_TIMER;
                        self.fast_run_script(
                            self.object.main_character_script_start[i as usize],
                            FAST_FUNCTION_EVENT,
                            character_data,
                        );
                    }
                }

                // Thirdiary event timer
                if self.mem.u16(character_data + 202) > 0 {
                    self.mem.set_u16(character_data + 202, self.mem.u16(character_data + 202) - 1);
                    if self.mem.u16(character_data + 202) == 0 {
                        // Call the event handler...
                        self.mem[character_data + 67] = EVENT_THIRDIARY_TIMER;
                        self.fast_run_script(
                            self.object.main_character_script_start[i as usize],
                            FAST_FUNCTION_EVENT,
                            character_data,
                        );
                    }
                }

                // No collision timer
                if self.mem.u16(character_data + 166) > 0 {
                    self.mem.set_u16(character_data + 166, self.mem.u16(character_data + 166) - 1);
                }

                // Food timer (food of 0 means don't bother with hunger for this character...)
                if self.mem.u16(character_data + 180) > 0 {
                    self.mem.set_u16(character_data + 180, self.mem.u16(character_data + 180) - 1);

                    // Do hunger damage...
                    if self.mem.u16(character_data + 180) == 0 {
                        self.mem.set_u16(character_data + 180, 3600); // Give 'em a little while 'til we hurt 'em again...

                        if self.mem[character_data + 82] > 0 {
                            // Decrement Hits...  Increment Taps...
                            self.mem[character_data + 82] -= 1;
                            self.mem[character_data + 81] += 1;

                            // Spawn a damage particle...
                            let child_data = self.obj_spawn(
                                PARTICLE,
                                self.mem.f32(position_xyz),
                                self.mem.f32(position_xyz + 4),
                                self.mem.f32(position_xyz + 8) + (self.mem[character_data + 175] as i32 - 1) as f32,
                                self.damage.pnumber_file,
                                MAX_PARTICLE,
                            );
                            if child_data != NULL {
                                // Tint the number...
                                self.mem[child_data + 48] = 255;
                                self.mem[child_data + 49] = 0;
                                self.mem[child_data + 50] = 0;
                                self.mem[child_data + 51] = 1;
                            }

                            // Call the event function if the hunger killed the character...
                            if self.mem[character_data + 82] == 0 {
                                self.mem[character_data + 67] = EVENT_DAMAGED;
                                self.damage.global_attacker = i;
                                self.damage.global_attack_spin = self.mem.u16(character_data + 56) + 32768;
                                self.fast_run_script(
                                    self.object.main_character_script_start[i as usize],
                                    FAST_FUNCTION_EVENT,
                                    character_data,
                                );
                            } else {
                                // Otherwise they get a hunger damaged event...
                                self.mem[character_data + 67] = EVENT_HUNGER_DAMAGED;
                                self.fast_run_script(
                                    self.object.main_character_script_start[i as usize],
                                    FAST_FUNCTION_EVENT,
                                    character_data,
                                );
                            }
                        }
                    }
                }

                // Poison (color) timer
                if self.mem.u16(character_data + 40) > 0 {
                    self.mem.set_u16(character_data + 40, self.mem.u16(character_data + 40) - 1);

                    // Do poison damage...  Every 256 frames...  About once every 4 seconds...
                    if self.mem.u16(character_data + 40) & 255 == 0
                        && self.mem[character_data + 82] > 0
                        && self.mem.u16(character_data + 40) > 64
                    {
                        // Decrement Hits...
                        self.mem[character_data + 82] -= 1;

                        // Spawn a damage particle...
                        let child_data = self.obj_spawn(
                            PARTICLE,
                            self.mem.f32(position_xyz),
                            self.mem.f32(position_xyz + 4),
                            self.mem.f32(position_xyz + 8) + (self.mem[character_data + 175] as i32 - 1) as f32,
                            self.damage.pnumber_file,
                            MAX_PARTICLE,
                        );
                        if child_data != NULL {
                            // Tint the number according to the damage type...
                            self.mem[child_data + 48] = self.damage.damage_color_rgb[DAMAGE_ACID][0];
                            self.mem[child_data + 49] = self.damage.damage_color_rgb[DAMAGE_ACID][1];
                            self.mem[child_data + 50] = self.damage.damage_color_rgb[DAMAGE_ACID][2];
                            self.mem[child_data + 51] = 1;
                        }

                        // Call the event function if the poison killed the character...
                        if self.mem[character_data + 82] == 0 {
                            self.mem[character_data + 67] = EVENT_DAMAGED;
                            self.damage.global_attacker = self.mem.u16(character_data + 208); // self.lasthit
                            self.damage.global_attack_spin = self.mem.u16(character_data + 56) + 32768;
                            self.fast_run_script(
                                self.object.main_character_script_start[i as usize],
                                FAST_FUNCTION_EVENT,
                                character_data,
                            );
                        }
                    }
                }

                // Petrify (texture) timer
                if self.mem.u16(character_data + 42) > 0 {
                    // Character is petrified...
                    self.mem.set_u16(character_data + 42, self.mem.u16(character_data + 42) - 1);

                    // Stop movement...
                    self.mem.set_f32(velocity_xyz, 0.0);
                    self.mem.set_f32(velocity_xyz + 4, 0.0);
                } else {
                    // Character is not petrified...
                    // Increase the combo timer...
                    self.mem[character_data + 72] += 1;
                    // Decrease the combo counter (number of times character has been hit) if the combo timer is high enough...
                    if self.mem[character_data + 72] > 120 {
                        if self.mem[character_data + 75] > 0 {
                            self.mem[character_data + 75] -= 1;
                        }
                        self.mem[character_data + 72] = 60;
                    }
                }

                // Petrify events...
                if self.mem[character_data + 104] & MORE_FLAG_PETRIFY_ON != 0 {
                    // Character was petrified last frame...
                    if self.mem.u16(character_data + 42) == 0 {
                        // Character is no longer petrified...
                        self.mem[character_data + 67] = EVENT_UNPETRIFIED;
                        self.fast_run_script(
                            self.object.main_character_script_start[i as usize],
                            FAST_FUNCTION_EVENT,
                            character_data,
                        );
                    }
                } else {
                    // Character wasn't petrified last frame...
                    if self.mem.u16(character_data + 42) > 0 {
                        // Character is now petrified...
                        self.mem[character_data + 67] = EVENT_PETRIFIED;
                        self.fast_run_script(
                            self.object.main_character_script_start[i as usize],
                            FAST_FUNCTION_EVENT,
                            character_data,
                        );
                    }
                }

                // Remember whether we're petrified or not for next frame...
                self.mem[character_data + 104] = if self.mem.u16(character_data + 42) > 0 {
                    self.mem[character_data + 104] | MORE_FLAG_PETRIFY_ON
                } else {
                    self.mem[character_data + 104] & (255 - MORE_FLAG_PETRIFY_ON)
                };

                // Damage (color) timer
                if self.mem.u16(character_data + 168) > 0 {
                    self.mem.set_u16(character_data + 168, self.mem.u16(character_data + 168) - 1);
                }

                // Invincibility timer
                if self.mem.u16(character_data + 170) > 0 {
                    self.mem.set_u16(character_data + 170, self.mem.u16(character_data + 170) - 1);
                }

                // Reload left timer (doubles as a reload timer for special 1)
                if self.mem.u16(character_data + 194) > 0 {
                    self.mem.set_u16(character_data + 194, self.mem.u16(character_data + 194) - 1);
                }

                // Reload right timer (doubles as a reload timer for special 2)
                if self.mem.u16(character_data + 196) > 0 {
                    self.mem.set_u16(character_data + 196, self.mem.u16(character_data + 196) - 1);
                }

                // AI timer
                if self.mem.u16(character_data + 176) > 0 {
                    self.mem.set_u16(character_data + 176, self.mem.u16(character_data + 176) - 1);
                    if self.mem.u16(character_data + 176) == 0 {
                        // Call the player function...
                        self.fast_run_script(
                            self.object.main_character_script_start[i as usize],
                            FAST_FUNCTION_AISCRIPT,
                            character_data,
                        );
                    }
                }
            }
        }
    }

    /// This function resets the bone frame list for each character to NULL...
    pub fn character_bone_frame_clear(&mut self) {
        for i in 0..MAX_CHARACTER {
            self.character.temp_character_bone_frame[i as usize] = NULL;
        }
    }

    /// This function generates world bone frame data for all the characters in the room.
    /// The bone frame data is stored in mainbuffer, and is used to generate vertex
    /// coordinates for object models.  Bone frames should be generated every game cycle...
    pub fn character_bone_frame_all(&mut self) {
        let mut place_to_stick_bone_frame = self.common.mainbuffer;
        // Handle unmounted characters in first pass...
        for i in 0..MAX_CHARACTER {
            self.character.temp_character_bone_frame[i as usize] = NULL;
            if self.object.main_character_on[i as usize] != 0 {
                let character_data = character_ptr(i as u32);
                let model_data = character_data + 256;
                if self.model_slot_get_ptr(model_data) != NULL {
                    let mut mount_data: Ptr = NULL;
                    let mount = self.mem.u16(character_data + 164);
                    if mount < MAX_CHARACTER && self.object.main_character_on[mount as usize] != 0 {
                        mount_data = character_ptr(mount as u32);
                    }
                    if mount_data == NULL {
                        // We're a normal, unmounted character...
                        // Copy the position matrix from the character's data...
                        self.mem.set_f32(SCRIPT_MATRIX, self.mem.f32(character_data + 108));
                        self.mem.set_f32(SCRIPT_MATRIX + 4, self.mem.f32(character_data + 112));
                        self.mem.set_f32(SCRIPT_MATRIX + 8, self.mem.f32(character_data + 116));
                        self.mem.set_f32(SCRIPT_MATRIX + 12, self.mem.f32(character_data + 120));
                        self.mem.set_f32(SCRIPT_MATRIX + 16, self.mem.f32(character_data + 124));
                        self.mem.set_f32(SCRIPT_MATRIX + 20, self.mem.f32(character_data + 128));
                        self.mem.set_f32(SCRIPT_MATRIX + 24, self.mem.f32(character_data + 132));
                        self.mem.set_f32(SCRIPT_MATRIX + 28, self.mem.f32(character_data + 136));
                        self.mem.set_f32(SCRIPT_MATRIX + 32, self.mem.f32(character_data + 140));
                        self.mem.set_f32(SCRIPT_MATRIX + 36, self.mem.f32(character_data));
                        self.mem.set_f32(SCRIPT_MATRIX + 40, self.mem.f32(character_data + 4));
                        self.mem.set_f32(SCRIPT_MATRIX + 44, self.mem.f32(character_data + 8) + CHARACTER_Z_FLOAT);

                        // Generate the bone frame data...
                        let frame = self.mem.u16(character_data + 178);
                        self.character.temp_character_bone_frame[i as usize] = place_to_stick_bone_frame;
                        place_to_stick_bone_frame = self.render_generate_model_world_data(
                            self.model_slot_get_ptr(model_data),
                            frame,
                            SCRIPT_MATRIX,
                            place_to_stick_bone_frame,
                        );
                    }
                }
            }
        }
        let mut bone: u8 = 0;
        // Handle mounted characters in second pass...
        for i in 0..MAX_CHARACTER {
            if self.object.main_character_on[i as usize] != 0 {
                let character_data = character_ptr(i as u32);
                let model_data = character_data + 256;
                if self.model_slot_get_ptr(model_data) != NULL {
                    let mut mount_data: Ptr = NULL;
                    let mount = self.mem.u16(character_data + 164);
                    if mount < MAX_CHARACTER {
                        if self.object.main_character_on[mount as usize] != 0 {
                            mount_data = character_ptr(mount as u32);
                        }
                        bone = self.mem[character_data + 64]; // Should've been set when we first mounted other character...
                    }
                    if mount_data != NULL {
                        // We're a mounted character...
                        // Generate the position matrix from the mount's saddle bone...
                        self.script_matrix_good_bone(
                            bone,
                            self.character.temp_character_bone_frame[mount as usize],
                            mount_data,
                        );

                        // Set the character's position based on the saddle matrix...
                        self.mem.set_f32(character_data, self.mem.f32(SCRIPT_MATRIX + 36));
                        self.mem.set_f32(character_data + 4, self.mem.f32(SCRIPT_MATRIX + 40));
                        self.mem.set_f32(character_data + 8, self.mem.f32(SCRIPT_MATRIX + 44));
                        self.mem.set_u16(character_data + 56, self.mem.u16(mount_data + 56));

                        // Update the character's matrix...
                        self.mem.set_f32(character_data + 108, self.mem.f32(SCRIPT_MATRIX));
                        self.mem.set_f32(character_data + 112, self.mem.f32(SCRIPT_MATRIX + 4));
                        self.mem.set_f32(character_data + 116, self.mem.f32(SCRIPT_MATRIX + 8));
                        self.mem.set_f32(character_data + 120, self.mem.f32(SCRIPT_MATRIX + 12));
                        self.mem.set_f32(character_data + 124, self.mem.f32(SCRIPT_MATRIX + 16));
                        self.mem.set_f32(character_data + 128, self.mem.f32(SCRIPT_MATRIX + 20));
                        self.mem.set_f32(character_data + 132, self.mem.f32(SCRIPT_MATRIX + 24));
                        self.mem.set_f32(character_data + 136, self.mem.f32(SCRIPT_MATRIX + 28));
                        self.mem.set_f32(character_data + 140, self.mem.f32(SCRIPT_MATRIX + 32));

                        // Generate the bone frame data...
                        let frame = self.mem.u16(character_data + 178);
                        self.character.temp_character_bone_frame[i as usize] = place_to_stick_bone_frame;
                        place_to_stick_bone_frame = self.render_generate_model_world_data(
                            self.model_slot_get_ptr(model_data),
                            frame,
                            SCRIPT_MATRIX,
                            place_to_stick_bone_frame,
                        );
                    }
                }
            }
        }
    }

    /// This function stores button press information (for players or AI's) in a character's
    /// data block...  Character's ButtonEvent() script should be called at a later point to
    /// actually use items and set actions and stuff...
    pub fn character_button_function(&mut self, character: u16, mut code: u8, mut button: u8, axis: u8) {
        if character < MAX_CHARACTER {
            let character_data = character_ptr(character as u32);
            button &= 3;
            code &= 3;
            match code {
                BUTTON_PRESS => {
                    self.mem[character_data + 198] |= (1 << button) as u8;
                    self.mem[character_data + 199] = axis | (16 << button) as u8 | self.mem[character_data + 199] & 240;
                    self.mem[character_data + (36 + button as u32)] = 1; // Release right away...
                }
                BUTTON_UNPRESS => {
                    self.mem[character_data + 198] |= (16 << button) as u8;
                    self.mem[character_data + 199] =
                        axis | self.mem[character_data + 199] & (255 - (16 << button) as u8);
                }
                BUTTON_PRESS_AND_HOLD => {
                    // Axis parameter is really time to hold...  0 means until unpressed...
                    self.mem[character_data + 198] |= (1 << button) as u8;
                    self.mem[character_data + 199] = (16 << button) as u8 | self.mem[character_data + 199] & 240;
                    self.mem[character_data + (36 + button as u32)] = axis; // Really duration...
                }
                BUTTON_HANDLED => {
                    self.engine.global_button_handled = true;
                }
                _ => {}
            }
        }
    }

    /// This function updates the characters controlled by the local players, so that
    /// their gotoxy's & stuff are set correctly...
    pub fn character_local_player_control(&mut self) {
        for i in 0..MAX_LOCAL_PLAYER as u16 {
            let character = self.mem.u16(LOCAL_PLAYER_CHARACTER + i as u32 * 2);
            if character < MAX_CHARACTER {
                if self.object.main_character_on[character as usize] != 0 {
                    let character_data = character_ptr(character as u32);
                    if self.input.player_device_controls_active[i as usize] != 0 {
                        // Generate gotoxy, based on camera rotation...  Map_side_xy shouldn't have gotten corrupted
                        // by window cameras...
                        let mut x = self.mem.f32(character_data);
                        let mut y = self.mem.f32(character_data + 4);
                        x += (self.input.player_device_xy[i as usize][X] * self.display.map_side_xy[X]
                            - self.input.player_device_xy[i as usize][Y] * self.display.map_side_xy[Y])
                            * 10.0;
                        y += (self.input.player_device_xy[i as usize][X] * self.display.map_side_xy[Y]
                            + self.input.player_device_xy[i as usize][Y] * self.display.map_side_xy[X])
                            * 10.0;
                        self.mem.set_f32(character_data + 12, x);
                        self.mem.set_f32(character_data + 16, y);

                        // Turn off the AI timer...
                        self.mem.set_u16(character_data + 176, 0);

                        // Transfer player button presses into character data...
                        let mut axis = ((self.input.player_device_xy[i as usize][Y] < -0.10) as u8) << 3; // 8 = Up
                        axis |= ((self.input.player_device_xy[i as usize][Y] > 0.10) as u8) << 2; // 4 = Down
                        axis |= ((self.input.player_device_xy[i as usize][X] < -0.10) as u8) << 1; // 2 = Left
                        axis |= (self.input.player_device_xy[i as usize][X] > 0.10) as u8; // 1 = Right
                        for button in 0..4u8 {
                            if self.input.player_device_button_pressed[i as usize][button as usize] {
                                self.character_button_function(character, BUTTON_PRESS, button, axis);
                                self.input.player_device_button_pressed[i as usize][button as usize] = false;
                                self.mem[character_data + (36 + button as u32)] = 0;
                                // Make it not release right away...
                            }
                            if self.input.player_device_button_unpressed[i as usize][button as usize] {
                                self.character_button_function(character, BUTTON_UNPRESS, button, axis);
                                self.input.player_device_button_unpressed[i as usize][button as usize] = false;
                                self.input.player_device_button_pressed[i as usize][button as usize] = false;
                            }
                        }
                        self.mem[character_data + 199] = self.mem[character_data + 199] & 240 | axis & 15;
                        // Make sure baxis is always set for players...
                    } else {
                        // Stop the character from moving...
                        let x = self.mem.f32(character_data);
                        let y = self.mem.f32(character_data + 4);
                        self.mem.set_f32(character_data + 12, x);
                        self.mem.set_f32(character_data + 16, y);

                        // Turn off the AI timer...
                        self.mem.set_u16(character_data + 176, 0);

                        // Don't allow button presses just yet...
                        for button in 0..4u8 {
                            self.input.player_device_button_unpressed[i as usize][button as usize] = false;
                            self.input.player_device_button_pressed[i as usize][button as usize] = false;
                        }
                    }
                } else {
                    // Character is defeated...
                    for button in 0..4u8 {
                        self.input.player_device_button_unpressed[i as usize][button as usize] = false;
                        self.input.player_device_button_pressed[i as usize][button as usize] = false;
                    }
                }
            }
        }
    }

    /// Calls the Refresh() script for each of a character's 4 items (weapons & actions)...
    pub fn character_refresh_items_all(&mut self) {
        for i in 0..MAX_CHARACTER {
            if self.object.main_character_on[i as usize] != 0 {
                // Call the refresh function for each of the character's four weapons/specials...
                let character_data = character_ptr(i as u32);

                // Only allow if not petrified and not mounted and not in deep water...
                if self.mem.u16(character_data + 42) == 0
                    && self.mem.u16(character_data + 164) >= MAX_CHARACTER
                    && (self.mem.f32(character_data + 8) > self.room.room_water_level
                        || self.room.room_water_type != WATER_TYPE_WATER
                        || (self.mem.f32(character_data + 8) + self.mem[character_data + 175] as f32 * 0.50
                            > self.room.room_water_level
                            && self.mem.u16(character_data + 60) & CHAR_ON_GROUND != 0))
                {
                    for slot in 0..4u8 {
                        let item_type = self.mem[character_data + slot as u32 + 242] as u16;
                        let item_script = self.item.item_type_script[item_type as usize];
                        if item_script != NULL {
                            // Call the refresh function...  Used to make flame effects & stuff on weapons...
                            self.item.global_item_index = item_type;
                            self.item.global_item_bone_name = slot + 1;
                            self.fast_run_script(item_script, FAST_FUNCTION_REFRESH, character_data);
                        }
                    }
                }
            }
        }
    }
}
