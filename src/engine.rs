// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub struct EngineState {
    pub language_file: [Ptr; 16],
    pub quitgame: u8,
    /// Should update at a rate of GAME_FRAMES_PER_SECOND (but only when game is running...)
    pub main_game_frame: u32,
    /// Number of times the screen has been drawn...
    pub main_video_frame: u32,
    /// Should update at a rate of GAME_FRAMES_PER_SECOND (even when game isn't active...)
    pub main_video_frame_skipped: u32,
    /// TRUE if the local machine has joined or started a game
    pub main_game_active: bool,
    /// TRUE if the local players are actually playing (ie characters are spawned and runnin' around)
    pub play_game_active: bool,
    /// = 0;
    pub user_language: u8,
    /// = 0;
    pub user_language_phrases: i32,
    /// = FALSE;
    pub debug_active: u8,
    /// = FALSE;
    pub global_button_handled: bool,
    /// TRUE if game simulation is paused (F9 or escape menu)
    pub pause_active: u8,
    /// Is the local machine a paying customer?
    pub paying_customer: u8,
    /// Number of game frames in last update...
    pub main_frame_skip: u16,
}

impl Default for EngineState {
    fn default() -> Self {
        Self {
            language_file: [NULL; 16],
            quitgame: 0,
            main_game_frame: 0,
            main_video_frame: 0,
            main_video_frame_skipped: 0,
            main_game_active: false,
            play_game_active: false,
            user_language: 0,
            user_language_phrases: 0,
            debug_active: 0,
            global_button_handled: false,
            pause_active: 0,
            paying_customer: 0,
            main_frame_skip: 0,
        }
    }
}

impl Game {
    pub fn main_loop(&mut self) {
        log!("INFO:   Starting main loop");
        display_zbuffer_on();
        display_cull_on();

        // Loop as long as escape isn't pressed
        self.engine.main_game_frame = 0;
        self.engine.main_video_frame = 0;
        self.engine.main_video_frame_skipped = 0;
        self.engine.quitgame = 0;
        while self.engine.quitgame as i32 == 0 {
            self.main_timer_start(); // Game timer...

            // Draw the world, if we're actually playing the game...
            self.mem[COLOR_TEMP] = 0;
            self.mem[COLOR_TEMP + 1] = 0;
            self.mem[COLOR_TEMP + 2] = 0;
            if self.engine.play_game_active {
                if self.map.map_current_room < MAX_MAP_ROOM
                    && self.mem[MAP_ROOM_DATA + self.map.map_current_room as u32 * 40 + 13] & MAP_ROOM_FLAG_OUTSIDE != 0
                {
                    self.mem[COLOR_TEMP] = 64;
                    self.mem[COLOR_TEMP + 1] = 64;
                    self.mem[COLOR_TEMP + 2] = 255;
                }
                self.display_clear_buffers();

                if self.input.key_pressed[SCANCODE_F9] {
                    self.engine.pause_active = (self.engine.pause_active == 0) as u8;
                    self.mem[DEBUG_STRING] = 0;
                }
                // !!!BAD!!!
                // !!!BAD!!!
                // !!!BAD!!!
                // !!!BAD!!!
                // !!!BAD!!!
                // !!!BAD!!!
                // Move characters around...
                self.engine.main_frame_skip = 0;
                if self.common.main_timer_length >= 16 {
                    // Only do up to 4 updates per drawn frame to ensure that the game doesn' get totally
                    // hosed from being too slow to update (and constantly has more and more frames
                    // to catch up on...)
                    while self.common.main_timer_length >= 16 && self.engine.main_frame_skip < 4 {
                        self.character_local_player_control();
                        if self.engine.pause_active == 0 {
                            if self.script.global_luck_timer > 0 {
                                self.script.global_luck_timer -= 1;
                            }
                            self.character_update_all();
                            self.character_collide_all();
                            self.particle_update_all();
                            self.character_bone_frame_all();
                            self.character_refresh_items_all();
                        } else {
                            self.character_bone_frame_all();
                        }

                        self.common.main_timer_length -= 16;
                        self.engine.main_game_frame += 1;
                        self.engine.main_frame_skip += 1;
                    }
                } else {
                    self.character_local_player_control();
                    self.character_bone_frame_all();
                }

                self.display.onscreen_draw_count = 0;

                // Figure out the camera position...
                self.display_camera_position(self.engine.main_frame_skip, 0.95, 0.99);

                // Rotate the camera...
                self.display_look_at(CAMERA_XYZ, TARGET_XYZ);
                // Remember camera facing for automap...  Use side, because fore can look down and
                // that screws up the scaling...
                self.display.map_side_xy[X] = self.display.camera_side_xyz[X];
                self.display.map_side_xy[Y] = self.display.camera_side_xyz[Y];

                // Skyboxcode by MiR 2008
                if self.mem[MAP_ROOM_DATA + self.map.map_current_room as u32 * 40 + 13] & MAP_ROOM_FLAG_OUTSIDE != 0 {
                    display_texture_on();
                    self.skybox_draw();
                }
                // End skybox code
                // Draw the world scene...
                self.display.drawing_world = true;
                self.room_draw(self.common.roombuffer);
                if self.display.volumetric_shadows_on {
                    self.volume_shadow_draw_all();
                } else {
                    self.character_shadow_draw_all();
                }
                self.character_draw_all_prime();
                self.character_draw_all(false, false);
                if self.room.room_water_type == WATER_TYPE_WATER {
                    self.particle_draw_below_water();
                }
                self.water_draw_room(self.common.roombuffer);
                self.character_draw_all(true, false);
                if self.room.room_water_type == WATER_TYPE_WATER {
                    self.particle_draw_above_water();
                } else {
                    self.particle_draw_below_water();
                    self.particle_draw_above_water();
                }
                self.character_draw_all(false, true);
            // Draw axis arrows...
            } else {
                // Game isn't active, but still run our timers so the window scripts
                // work right...
                self.engine.pause_active = 0;
                self.display_clear_buffers();
                self.character_bone_frame_clear();
                self.engine.main_frame_skip = 0;
                while self.common.main_timer_length >= 16 {
                    self.engine.main_frame_skip += 1;
                    self.common.main_timer_length -= 16;
                }
            }
            self.engine.main_video_frame_skipped += self.engine.main_frame_skip as u32;

            // Draw window stuff...
            self.display.drawing_world = false;
            self.gl_load_matrix(WINDOW_CAMERA_MATRIX);
            display_zbuffer_off();
            display_texture_on();
            display_blend_trans();
            display_cull_on();

            self.object.promotion_count = 0;
            let mut i: i32 = 0;
            while i < self.object.main_used_window_count as i32 {
                if DEVTOOL && i < 0 {
                    log!("ERROR:  ");
                    log!("ERROR:  ");
                    log!("ERROR:  Window Poof Count, i == {}", i);
                    log!("ERROR:  ");
                    log!("ERROR:  ");
                    std::process::exit(0);
                }
                let j = self.object.main_window_order[i as usize] as i32;
                self.object.main_window_poof_count = 0;
                self.script.window3d_order = MAX_WINDOW as u8 - i as u8;
                self.fast_run_script(
                    self.object.main_window_script_start[j as usize],
                    FAST_FUNCTION_REFRESH,
                    window_ptr(j as u32),
                );
                if DEVTOOL && self.script.current_object_data != window_ptr(j as u32) {
                    self.mem.set_str(DEBUG_STRING, "Window current object corrupted...");
                    log!("ERROR:  Window current object corrupted...");
                }
                i -= self.object.main_window_poof_count as i32;
                i += 1;
            }
            for i in 0..self.object.promotion_count as i32 {
                self.promote_window(self.object.promotion_buffer[i as usize] as i32);
            }

            // Handle funky enchantment targeting clicks...
            if self.script.enchant_cursor_active {
                // Constantly check for dead character...
                self.script.enchant_cursor_active = false;
                if self.script.enchant_cursor_character < MAX_CHARACTER
                    && self.object.main_character_on[self.script.enchant_cursor_character as usize] != 0
                    && self.mem[character_ptr(self.script.enchant_cursor_character as u32) + 82] > 0
                {
                    self.script.enchant_cursor_active = true;
                }
            }
            if self.input.mouse_draw != 0 && self.script.enchant_cursor_active {
                // Is player still alive?
                if self.input.mouse_pressed[BUTTON0] {
                    // Was it clicked on a character?
                    if self.input.mouse_current_object == NULL && self.input.mouse_current_item < MAX_CHARACTER {
                        // Figger out who the target is...
                        self.script.enchant_cursor_target = self.input.mouse_current_item;
                        self.script.enchant_cursor_target_item = 0; // Means character itself...
                        self.call_enchantment_function();
                        if self.script.return_int != 0 {
                            // Revert to normal cursor if EnchantUsage() returns TRUE
                            self.script.enchant_cursor_active = false;
                        }
                    }
                }
            }

            // Handle input changes...
            self.input_update();
            if DEVTOOL {
                self.render.selection_close_type = 0;
                if self.render.select_pick_on && self.input.mouse_down[BUTTON0] == 0 {
                    self.render.select_pick_on = false;
                }
                if self.render.select_move_on && self.input.mouse_down[BUTTON0] == 0 {
                    self.render.select_move_on = false;
                    self.render.selection_close_type = BORDER_MOVE;
                }
                if self.render.selection_box_on {
                    // It's on...
                    self.render_box();

                    // Close if button released
                    if self.input.mouse_down[BUTTON0] == 0 {
                        self.render.selection_box_on = false;
                        self.render.selection_close_type = BORDER_SELECT;
                        // Ensure that top left is less than bottom right...
                        if self.render.selection_box_tl[X] > self.render.selection_box_br[X] {
                            std::mem::swap(&mut self.render.selection_box_tl[X], &mut self.render.selection_box_br[X]);
                        }
                        if self.render.selection_box_tl[Y] > self.render.selection_box_br[Y] {
                            std::mem::swap(&mut self.render.selection_box_tl[Y], &mut self.render.selection_box_br[Y]);
                        }
                    }
                }
            }

            // Draw the cursor...
            display_pick_texture(self.display.texture_ascii);
            if self.input.mouse_idle_timer > 1800 && self.input.mouse_alpha > 0 {
                self.input.mouse_alpha -= 1;
            }
            if self.input.mouse_idle_timer < 30 && self.input.mouse_alpha < 255 {
                self.input.mouse_alpha += 1;
                self.input.mouse_alpha = ((self.input.mouse_alpha as i32
                    + self.input.mouse_alpha as i32
                    + self.input.mouse_alpha as i32
                    + 255)
                    >> 2) as u8;
            }
            self.mem[COLOR_TEMP] = 255;
            self.mem[COLOR_TEMP + 1] = 255;
            self.mem[COLOR_TEMP + 2] = 255;
            self.mem[COLOR_TEMP + 3] = self.input.mouse_alpha;
            self.display_color_alpha(COLOR_TEMP);
            if self.input.mouse_draw != 0 {
                let mut x = self.input.mouse_x;
                let mut y = self.input.mouse_y;

                // Draw the cursor
                if self.script.enchant_cursor_active {
                    self.display_string(CURSOR_TARGET, x - 7.5, y - 7.5, 15.0);
                } else {
                    if self.input.mouse_down[BUTTON0] != 0 {
                        // Draw a click cursor...
                        self.display_string(CURSOR_CLICK, x, y, 15.0);
                    } else {
                        // Draw a normal cursor...
                        self.display_string(CURSOR_NORMAL, x, y, 15.0);
                    }
                }

                // Draw the alternate text...
                if self.mem[MOUSE_TEXT] != 0 {
                    x += 12.0;
                    y += 12.0;
                    let alt_text = MOUSE_TEXT;
                    let mut brx = x + self.script.script_window_scale * (self.mem.strlen(alt_text) + 1) as f32;
                    let bry = y + self.script.script_window_scale * 1.2;
                    if brx > self.display.virtual_x {
                        x = self.display.virtual_x - (brx - x);
                        brx = self.display.virtual_x;
                    }
                    self.display_color_alpha(WHITER);
                    self.display_mouse_text_box(x, y, brx, bry, self.display.texture_winalt);
                    self.display_color(WHITE);
                    display_pick_texture(self.display.texture_ascii);
                    self.display_string(
                        alt_text,
                        x + self.script.script_window_scale * 0.5,
                        y + self.script.script_window_scale * 0.1,
                        self.script.script_window_scale,
                    );
                    if self.input.mouse_text_timer == 0 {
                        self.mem[MOUSE_TEXT] = 0;
                    }
                }
            }

            // Draw the debug string
            self.display_color(WHITE);
            if self.compiler.compiler_error {
            } else {
                if DEVTOOL {
                    if self.input.key_down[SCANCODE_F11] {
                        self.mem.set_str(
                            DEBUG_STRING,
                            &format!("Obj == {}, Item == {}", self.input.mouse_last_object, self.input.mouse_last_item),
                        );
                    }
                    if self.engine.pause_active == 0 {
                        self.display_string(DEBUG_STRING, 0.0, 290.0, 10.0);
                    }
                }
            }
            if self.engine.pause_active != 0 && self.engine.play_game_active {
                self.main_draw_paused();
            }

            // Do fade out effect...
            display_texture_off();
            display_blend_off();
            display_shade_on();
            self.display_fade();
            display_shade_off();
            display_zbuffer_on();
            // Display everything once it's drawn...
            self.display_swap();

            // Reset our input...  Do once per display
            self.input_reset_window_key_pressed();
            self.input_read();
            self.fill_music();
            self.fill_sound_buffer();
            // !!!BAD!!!
            // !!!BAD!!!
            // !!!BAD!!!
            // !!!BAD!!!
            // !!!BAD!!!
            // !!!BAD!!!
            // Handle camera controls...
            self.input_camera_controls();

            self.engine.main_video_frame += 1;
            if DEVTOOL && self.input.key_pressed[SCANCODE_F10] {
                self.engine.debug_active = (self.engine.debug_active + 1) & 1;
            }
            self.main_timer_end();
        }
    }
}
