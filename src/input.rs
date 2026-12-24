// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::platform::Event;
use crate::prelude::*;

pub const JOY_TOLERANCE: i32 = 5000; // Joystick must move so much before it activates...
pub const MAX_KEY: u16 = 512; // The number of keys
pub const MAX_KEY_BUFFER: i32 = 256; // Must be 256
pub const MAX_ASCII: i32 = 128; // Must be 128
pub const MOUSE_TEXT_TIME: u8 = 10; // Number of ticks mouse text should show after taking off of character...
pub const MAX_MOUSE_BUTTON: i32 = 4;
pub const BUTTON0: usize = 0;
pub const BUTTON1: usize = 1;
pub const BUTTON2: usize = 2;
pub const BUTTON3: usize = 3;
pub const MAX_JOYSTICK: u16 = 8;
pub const MAX_JOYSTICK_BUTTON: u16 = 30;

pub struct InputState {
    /// None, Keyboard, Joystick 1, Joystick 2, Joystick 3, Joystick 4...
    pub player_device_type: [u8; 4],
    /// Either keyboard scan codes or joystick button numbers...
    pub player_device_button: [[u16; 9]; 4],
    /// One if button was just pressed, zero if not...
    pub player_device_button_pressed: [[bool; 4]; 4],
    /// One if button was just let up, zero if not...
    pub player_device_button_unpressed: [[bool; 4]; 4],
    pub player_device_button_pressed_copy: [[bool; 4]; 4],
    /// TRUE if player pressed the inventory button (and script should toggle the gem)...
    pub player_device_inventory_toggle: [bool; 4],
    /// TRUE if player is holding the inventory button...
    pub player_device_inventory_down: [bool; 4],
    /// FALSE if player controls don't actually move character...  But script can still read 'em...  Used to access inventory...
    pub player_device_controls_active: [u8; 4],
    pub player_device_xy: [[f32; 2]; 4],
    /// TRUE if key is held down
    pub key_down: [bool; 512],
    /// TRUE if key was just pressed (updated once per timing cycle)
    pub key_pressed: [bool; 512],
    /// TRUE if key was just released (updated once per timing cycle)
    pub key_unpressed: [bool; 512],
    /// TRUE if key was just pressed (updated once per display)
    pub window_key_pressed: [bool; 512],
    /// For reading keyboard strings
    pub key_buffer: [u8; 256],
    /// FIFO read position
    pub key_buffer_read: u8,
    /// FIFO write position
    pub key_buffer_write: u8,
    /// Convert an SDLK_ to ASCII caps
    pub key_shift: [u8; 128],
    /// The sdlk value of the last key pressed...
    pub last_key_pressed: u16,
    pub last_btn_pressed: u16,
    /// Pointer to data of object last clicked on...
    pub mouse_last_click_object: Ptr,
    /// For names of mouse-over'd characters/items
    pub mouse_text_timer: u8,
    /// Left/Right cursor position, 0-399.99
    pub mouse_x: f32,
    /// Up/Down cursor position, 0-299.99
    pub mouse_y: f32,
    /// Last Left/Right cursor position, 0-399.99
    pub mouse_last_x: f32,
    /// Last Up/Down cursor position, 0-299.99
    pub mouse_last_y: f32,
    /// Distance from highlighted character (for finding nearest)
    pub mouse_character_distance: f32,
    /// Time mouse has been unmoved...
    pub mouse_idle_timer: u16,
    /// Mouse transparency...
    pub mouse_alpha: u8,
    /// Current button states for the mouse
    pub mouse_down: [u8; 4],
    /// Button clicks...  like mouse_button
    pub mouse_pressed: [bool; 4],
    /// Button releases...  ditto
    pub mouse_unpressed: [u8; 4],
    /// Window the mouse cursor was last over
    pub mouse_last_object: Ptr,
    /// Last input item from that window...
    pub mouse_last_item: u16,
    /// Window the mouse cursor is currently over
    pub mouse_current_object: Ptr,
    /// Current input item from that window...
    pub mouse_current_item: u16,
    /// For WindowInput()
    pub last_input_object: Ptr,
    /// For WindowInput()
    pub last_input_item: u16,
    /// For WindowInput()
    pub last_input_cursor_pos: i32,
    pub mouse_draw: u8,
    pub mouse_camera_active: bool,
    pub num_joystick: i32,
    pub joystick_button_pressed: [[bool; 30]; 8],
    pub joystick_button_unpressed: [[bool; 30]; 8],
    pub joystick_button_down: [[bool; 30]; 8],
    /// -1.0 to 1.0...
    pub joystick_position_xy: [[f32; 5]; 8],
    /// = FALSE;
    pub input_active: u8,
    /// = 0;
    pub global_block_keyboard_timer: u16,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            player_device_type: [0; 4],
            player_device_button: [[0; 9]; 4],
            player_device_button_pressed: [[false; 4]; 4],
            player_device_button_unpressed: [[false; 4]; 4],
            player_device_button_pressed_copy: [[false; 4]; 4],
            player_device_inventory_toggle: [false; 4],
            player_device_inventory_down: [false; 4],
            player_device_controls_active: [0; 4],
            player_device_xy: [[0.0; 2]; 4],
            key_down: [false; 512],
            key_pressed: [false; 512],
            key_unpressed: [false; 512],
            window_key_pressed: [false; 512],
            key_buffer: [0; 256],
            key_buffer_read: 0,
            key_buffer_write: 0,
            key_shift: [0; 128],
            last_key_pressed: 0,
            last_btn_pressed: 0,
            mouse_last_click_object: NULL,
            mouse_text_timer: 0,
            mouse_x: 0.0,
            mouse_y: 0.0,
            mouse_last_x: 0.0,
            mouse_last_y: 0.0,
            mouse_character_distance: 0.0,
            mouse_idle_timer: 0,
            mouse_alpha: 255,
            mouse_down: [0; 4],
            mouse_pressed: [false; 4],
            mouse_unpressed: [0; 4],
            mouse_last_object: NULL,
            mouse_last_item: 0,
            mouse_current_object: NULL,
            mouse_current_item: 0,
            last_input_object: NULL,
            last_input_item: NO_ITEM,
            last_input_cursor_pos: 0,
            mouse_draw: 1,
            mouse_camera_active: false,
            num_joystick: 0,
            joystick_button_pressed: [[false; 30]; 8],
            joystick_button_unpressed: [[false; 30]; 8],
            joystick_button_down: [[false; 30]; 8],
            joystick_position_xy: [[0.0; 5]; 8],
            input_active: 0,
            global_block_keyboard_timer: 0,
        }
    }
}

impl Game {
    /// This function deletes all data in the key_buffer
    pub fn input_setup_key_buffer(&mut self) {
        self.input.key_buffer_read = 0;
        self.input.key_buffer_write = 0;
        for i in 0..MAX_KEY_BUFFER {
            self.input.key_buffer[i as usize] = 0;
        }
    }

    /// This function sets up a lookup table.  The table converts an SDLK_
    /// value into the corresponding ASCII value for a shifted key.
    pub fn input_setup_key_shift(&mut self) {
        // Fill the table
        for i in 0..MAX_ASCII {
            // Default value
            self.input.key_shift[i as usize] = i as u8;
            // Capital letters
            if i >= b'a' as i32 && i <= b'z' as i32 {
                self.input.key_shift[i as usize] = i as u8 - b'a' + b'A';
            }
        }
        // Shifted numbers
        self.input.key_shift[b'0' as usize] = b')';
        self.input.key_shift[b'1' as usize] = b'!';
        self.input.key_shift[b'2' as usize] = b'@';
        self.input.key_shift[b'3' as usize] = b'#';
        self.input.key_shift[b'4' as usize] = b'$';
        self.input.key_shift[b'5' as usize] = b'%';
        self.input.key_shift[b'6' as usize] = b'^';
        self.input.key_shift[b'7' as usize] = b'&';
        self.input.key_shift[b'8' as usize] = b'*';
        self.input.key_shift[b'9' as usize] = b'(';
        // Other symbols
        self.input.key_shift[b'`' as usize] = b'~';
        self.input.key_shift[b'-' as usize] = b'_';
        self.input.key_shift[b'=' as usize] = b'+';
        self.input.key_shift[b'[' as usize] = b'{';
        self.input.key_shift[b']' as usize] = b'}';
        self.input.key_shift[b';' as usize] = b':';
        self.input.key_shift[b',' as usize] = b'<';
        self.input.key_shift[b'.' as usize] = b'>';
        self.input.key_shift[b'/' as usize] = b'?';
        self.input.key_shift[b'\'' as usize] = b'"';
        self.input.key_shift[b'\\' as usize] = b'|';
    }

    /// This function helps in doing the mouse/window interface & stuff...
    pub fn input_update(&mut self) {
        // For WindowInput()...  Clicking outside the input box unsets it...
        if self.input.mouse_pressed[BUTTON0]
            && (self.input.mouse_current_object != self.input.last_input_object
                || self.input.mouse_current_item != self.input.last_input_item)
        {
            self.input.last_input_object = NULL;
            self.input.last_input_item = NO_ITEM;
        }
        if self.input.input_active > 0 {
            self.input.input_active -= 1;
        }
        self.input.mouse_idle_timer = self.input.mouse_idle_timer.saturating_add(1);

        // For all the window functions...
        if self.input.mouse_pressed[BUTTON0] {
            self.input.mouse_last_click_object = self.input.mouse_current_object;
        }
        self.input.mouse_last_object = self.input.mouse_current_object;
        self.input.mouse_last_item = self.input.mouse_current_item;
        self.input.mouse_current_object = NULL;
        self.input.mouse_current_item = NO_ITEM;
        self.input.mouse_last_x = self.input.mouse_x;
        self.input.mouse_last_y = self.input.mouse_y;
        if self.input.mouse_character_distance > 999999.0 {
            let mut i = self.input.mouse_text_timer as u16;
            i -= self.engine.main_frame_skip;
            if i > 255 {
                self.input.mouse_text_timer = 0;
            } else {
                self.input.mouse_text_timer = i as u8;
            }
        }
        self.input.mouse_character_distance = 1000000.0;
        for i in 0..MAX_MOUSE_BUTTON as u16 {
            self.input.mouse_pressed[i as usize] = false;
            self.input.mouse_unpressed[i as usize] = 0;
        }
        let mut button: u16;

        // For player controls...
        for i in 0..MAX_LOCAL_PLAYER as u16 {
            self.input.player_device_inventory_toggle[i as usize] = false;
            self.input.player_device_inventory_down[i as usize] = false;
            if self.input.player_device_type[i as usize] > 1 {
                // Joystick controls...
                let joystick = (self.input.player_device_type[i as usize] as u16 - 2) & (MAX_JOYSTICK - 1);
                self.input.player_device_xy[i as usize][X] = self.input.joystick_position_xy[joystick as usize][X];
                self.input.player_device_xy[i as usize][Y] = self.input.joystick_position_xy[joystick as usize][Y];

                // Fill in button presses...  Only set 'em (don't unset 'em here...  unset when used...)
                // buttons: LEFT, RIGHT, SPECIAL1, SPECIAL2...
                for j in 0..4u16 {
                    button = self.input.player_device_button[i as usize][j as usize];
                    self.input.player_device_button_pressed[i as usize][j as usize] = false;
                    self.input.player_device_button_unpressed[i as usize][j as usize] = false;
                    if button < MAX_JOYSTICK_BUTTON {
                        self.input.player_device_button_pressed[i as usize][j as usize] |=
                            self.input.joystick_button_pressed[joystick as usize][button as usize];
                        if self.input.joystick_button_pressed[joystick as usize][button as usize]
                            && self.input.player_device_button_unpressed[i as usize][j as usize]
                        {
                            self.input.player_device_button_unpressed[i as usize][j as usize] = false;
                        }
                        self.input.player_device_button_unpressed[i as usize][j as usize] |=
                            self.input.joystick_button_unpressed[joystick as usize][button as usize];
                    }
                }
                button = self.input.player_device_button[i as usize][PLAYER_DEVICE_BUTTON_ITEMS];
                if button < MAX_JOYSTICK_BUTTON {
                    self.input.player_device_inventory_toggle[i as usize] =
                        self.input.joystick_button_pressed[joystick as usize][button as usize];
                    self.input.player_device_inventory_down[i as usize] =
                        self.input.joystick_button_down[joystick as usize][button as usize];
                }
            } else {
                self.input.player_device_xy[i as usize][X] = 0.0;
                self.input.player_device_xy[i as usize][Y] = 0.0;
                if self.input.player_device_type[i as usize] == 1 {
                    if self.input.global_block_keyboard_timer > 0 || self.input.input_active > 0 {
                        // Keyboard controls don't work right now...  (Rogue book window is open or typing in a message window...)
                        for j in 0..4u16 {
                            self.input.player_device_button_unpressed[i as usize][j as usize] = false;
                            if self.input.player_device_button_pressed[i as usize][j as usize] {
                                self.input.player_device_button_unpressed[i as usize][j as usize] = true;
                            }
                            self.input.player_device_button_pressed[i as usize][j as usize] = false;
                        }
                    } else {
                        // Keyboard controls...
                        if self.input.key_down[(self.input.player_device_button[i as usize]
                            [PLAYER_DEVICE_BUTTON_MOVE_UP]
                            % MAX_KEY) as usize]
                        {
                            self.input.player_device_xy[i as usize][Y] -= 1.0;
                        }
                        if self.input.key_down[(self.input.player_device_button[i as usize]
                            [PLAYER_DEVICE_BUTTON_MOVE_DOWN]
                            % MAX_KEY) as usize]
                        {
                            self.input.player_device_xy[i as usize][Y] += 1.0;
                        }
                        if self.input.key_down[(self.input.player_device_button[i as usize]
                            [PLAYER_DEVICE_BUTTON_MOVE_LEFT]
                            % MAX_KEY) as usize]
                        {
                            self.input.player_device_xy[i as usize][X] -= 1.0;
                        }
                        if self.input.key_down[(self.input.player_device_button[i as usize]
                            [PLAYER_DEVICE_BUTTON_MOVE_RIGHT]
                            % MAX_KEY) as usize]
                        {
                            self.input.player_device_xy[i as usize][X] += 1.0;
                        }

                        // Button presses...
                        for j in 0..4u16 {
                            button = self.input.player_device_button[i as usize][j as usize] % MAX_KEY;
                            self.input.player_device_button_pressed[i as usize][j as usize] |=
                                self.input.key_pressed[button as usize];
                            if self.input.key_pressed[button as usize]
                                && self.input.player_device_button_unpressed[i as usize][j as usize]
                            {
                                self.input.player_device_button_unpressed[i as usize][j as usize] = false;
                            }
                            self.input.player_device_button_unpressed[i as usize][j as usize] |=
                                self.input.key_unpressed[button as usize];
                        }
                        button = self.input.player_device_button[i as usize][PLAYER_DEVICE_BUTTON_ITEMS] % MAX_KEY;
                        self.input.player_device_inventory_toggle[i as usize] = self.input.key_pressed[button as usize];
                        self.input.player_device_inventory_down[i as usize] = self.input.key_down[button as usize];
                    }
                }
            }
            self.input.player_device_button_pressed_copy[i as usize][0] =
                self.input.player_device_button_pressed[i as usize][0];
            self.input.player_device_button_pressed_copy[i as usize][1] =
                self.input.player_device_button_pressed[i as usize][1];
            self.input.player_device_button_pressed_copy[i as usize][2] =
                self.input.player_device_button_pressed[i as usize][2];
            self.input.player_device_button_pressed_copy[i as usize][3] =
                self.input.player_device_button_pressed[i as usize][3];
        }

        // Block keyboard input for players...
        if self.input.global_block_keyboard_timer > 0 {
            self.input.global_block_keyboard_timer -= 1;
        }
    }

    /// This function sets up all of our Human Interface Devices...
    pub fn input_setup(&mut self) {
        // Setup keyboard information
        for i in 0..MAX_KEY as i32 {
            self.input.key_down[i as usize] = false;
            self.input.key_pressed[i as usize] = false;
            self.input.key_unpressed[i as usize] = false;
            self.input.window_key_pressed[i as usize] = false;
        }
        self.input_setup_key_buffer();
        self.input_setup_key_shift();

        // Setup mouse information
        self.input.mouse_last_click_object = NULL;
        self.input.mouse_x = self.display.virtual_x / 2.0;
        self.input.mouse_y = self.display.virtual_y / 2.0;
        for i in 0..MAX_MOUSE_BUTTON {
            self.input.mouse_down[i as usize] = 0;
            self.input.mouse_pressed[i as usize] = false;
            self.input.mouse_unpressed[i as usize] = 0;
        }
        self.input.mouse_current_object = NULL;
        self.input.mouse_current_item = NO_ITEM;
        self.input.mouse_last_object = NULL;
        self.input.mouse_last_item = NO_ITEM;
        self.mem[MOUSE_TEXT] = 0;
        self.input.mouse_idle_timer = 0;
        self.input.mouse_alpha = 255;

        // Turn on the joysticks
        for i in 0..MAX_JOYSTICK as i32 {
            self.input.joystick_position_xy[i as usize][X] = 0.0;
            self.input.joystick_position_xy[i as usize][Y] = 0.0;
            for j in 0..MAX_JOYSTICK_BUTTON as i32 {
                self.input.joystick_button_pressed[i as usize][j as usize] = false;
                self.input.joystick_button_unpressed[i as usize][j as usize] = false;
                self.input.joystick_button_down[i as usize][j as usize] = false;
            }
        }

        self.input_open_joysticks();

        // Turn off all of the player devices...
        for i in 0..MAX_LOCAL_PLAYER {
            self.input.player_device_type[i as usize] = PLAYER_DEVICE_NONE;
            self.input.player_device_inventory_toggle[i as usize] = false;
            self.input.player_device_inventory_down[i as usize] = false;
            self.input.player_device_controls_active[i as usize] = 1;
            self.mem.set_u16(LOCAL_PLAYER_CHARACTER + i as u32 * 2, MAX_CHARACTER);
        }
    }

    /// This function returns the next character in the key_buffer, or 0 if there is
    /// is no data
    pub fn input_read_key_buffer(&mut self) -> u8 {
        // Is there data?
        let mut returnvalue: u8 = 0;
        if self.input.key_buffer_read != self.input.key_buffer_write {
            returnvalue = self.input.key_buffer[self.input.key_buffer_read as usize];
            self.input.key_buffer_read += 1;
        }
        returnvalue
    }

    /// This function adds a character to the key_buffer
    pub fn input_write_key_buffer(&mut self, keytowrite: u8) {
        self.input.key_buffer_write += 1;
        if self.input.key_buffer_read == self.input.key_buffer_write {
            // Wasn't room in the buffer, so back up
            self.input.key_buffer_write -= 1;
        } else {
            // Tested okay, so backup and add the key
            self.input.key_buffer_write -= 1;
            self.input.key_buffer[self.input.key_buffer_write as usize] = keytowrite;
            self.input.key_buffer_write += 1;
        }
    }

    /// This function clears out all of the keypresses for windows
    pub fn input_reset_window_key_pressed(&mut self) {
        // Unpress all of the keys
        for i in 0..MAX_KEY as i32 {
            self.input.window_key_pressed[i as usize] = false;
        }
    }

    /// This function allows the players to rotate the camera and zoom in and out...
    pub fn input_camera_controls(&mut self) {
        if self.engine.play_game_active {
            // Make sure the mouse isn't over a window...
            if self.input.mouse_last_object == NULL {
                // Also that camera control isn't turn'd off...
                if self.input.mouse_camera_active {
                    if self.input.mouse_down[BUTTON0] != 0
                        || self.input.mouse_down[BUTTON1] != 0
                        || self.input.mouse_down[BUTTON2] != 0
                    {
                        // Motion...
                        let off_x = (self.input.mouse_x - self.input.mouse_last_x) as i32 as i16;
                        let off_y = (self.input.mouse_y - self.input.mouse_last_y) as i32 as i16;

                        // Keep the mouse in one spot...
                        self.warp_mouse(self.input.mouse_last_x, self.input.mouse_last_y);
                        self.input.mouse_x = self.input.mouse_last_x;
                        self.input.mouse_y = self.input.mouse_last_y;

                        // Count number of buttons pressed...
                        let mut count: u8 = 0;
                        if self.input.mouse_down[BUTTON0] != 0 {
                            count += 1;
                        }
                        if self.input.mouse_down[BUTTON1] != 0 {
                            count += 1;
                        }
                        if self.input.mouse_down[BUTTON2] != 0 {
                            count += 1;
                        }
                        if self.input.mouse_down[BUTTON3] != 0 {
                            count += 1;
                        }

                        // Zoom control if two buttons held...
                        if count > 1 {
                            // Zoom control...
                            self.display.camera_to_distance += off_y as f32 * CAMERA_ZOOM_RATE;
                            if self.display.camera_to_distance < MIN_CAMERA_DISTANCE {
                                self.display.camera_to_distance = MIN_CAMERA_DISTANCE;
                            }
                            if self.display.camera_to_distance > MAX_CAMERA_DISTANCE {
                                self.display.camera_to_distance = MAX_CAMERA_DISTANCE;
                            }
                        } else {
                            // Rotational control...
                            self.display.camera_rotation_add_xy[X] += (off_x as f32 * CAMERA_ROTATION_RATE) as i32;
                            self.display.camera_rotation_add_xy[Y] -= (off_y as f32 * CAMERA_ROTATION_RATE) as i32;
                        }
                    } else {
                        // No buttons down means we're done moving the camera...
                        self.input.mouse_camera_active = false;
                    }
                } else {
                    // Check for initiation of mouse camera control (clicking on empty area)...
                    if self.input.mouse_pressed[BUTTON0]
                        || self.input.mouse_pressed[BUTTON1]
                        || self.input.mouse_pressed[BUTTON2]
                    {
                        // Allow camera movement next time...
                        self.input.mouse_camera_active = true;
                    }
                }
            }

            // Allow special +/- zoom controls...  Also 7 and 9 on keypad for rotation...
            if self.input.input_active == 0 && self.input.global_block_keyboard_timer == 0 {
                // Zoom in
                if self.input.key_down[SCANCODE_KP_PLUS] || self.input.key_down[SCANCODE_EQUALS] {
                    self.display.camera_to_distance -= CAMERA_ZOOM_RATE * self.engine.main_frame_skip as f32;
                    if self.display.camera_to_distance < MIN_CAMERA_DISTANCE {
                        self.display.camera_to_distance = MIN_CAMERA_DISTANCE;
                    }
                }

                // Zoom out
                if self.input.key_down[SCANCODE_KP_MINUS] || self.input.key_down[SCANCODE_MINUS] {
                    self.display.camera_to_distance += CAMERA_ZOOM_RATE * self.engine.main_frame_skip as f32;
                    if self.display.camera_to_distance > MAX_CAMERA_DISTANCE {
                        self.display.camera_to_distance = MAX_CAMERA_DISTANCE;
                    }
                }

                // Rotation
                let mut off_x: i16 = 0;
                if self.input.key_down[SCANCODE_KP_7] {
                    off_x += 3;
                }
                if self.input.key_down[SCANCODE_KP_9] {
                    off_x -= 3;
                }
                self.display.camera_rotation_add_xy[X] +=
                    (off_x as f32 * CAMERA_ROTATION_RATE * self.engine.main_frame_skip as f32) as i32;
            }

            // Allow joystick players to move camera too...
            for i in 0..MAX_LOCAL_PLAYER as u16 {
                // Is the player a joystick player?
                if self.input.player_device_type[i as usize] > 1 {
                    // Yup...  Check buttons
                    let joystick = self.input.player_device_type[i as usize] - PLAYER_DEVICE_JOYSTICK_1;

                    // Zoom in button...
                    let mut button = self.input.player_device_button[i as usize][PLAYER_DEVICE_BUTTON_MOVE_UP];
                    if button < MAX_JOYSTICK_BUTTON
                        && self.input.joystick_button_down[joystick as usize][button as usize]
                    {
                        self.display.camera_to_distance -= CAMERA_ZOOM_RATE * self.engine.main_frame_skip as f32;
                        if self.display.camera_to_distance < MIN_CAMERA_DISTANCE {
                            self.display.camera_to_distance = MIN_CAMERA_DISTANCE;
                        }
                    }

                    // Zoom out button...
                    button = self.input.player_device_button[i as usize][PLAYER_DEVICE_BUTTON_MOVE_DOWN];
                    if button < MAX_JOYSTICK_BUTTON
                        && self.input.joystick_button_down[joystick as usize][button as usize]
                    {
                        self.display.camera_to_distance += CAMERA_ZOOM_RATE * self.engine.main_frame_skip as f32;
                        if self.display.camera_to_distance > MAX_CAMERA_DISTANCE {
                            self.display.camera_to_distance = MAX_CAMERA_DISTANCE;
                        }
                    }

                    // Rotate buttons...
                    let mut off_x: i16 = 0;
                    button = self.input.player_device_button[i as usize][PLAYER_DEVICE_BUTTON_MOVE_LEFT];
                    if button < MAX_JOYSTICK_BUTTON
                        && self.input.joystick_button_down[joystick as usize][button as usize]
                    {
                        off_x += 3;
                    }
                    button = self.input.player_device_button[i as usize][PLAYER_DEVICE_BUTTON_MOVE_RIGHT];
                    if button < MAX_JOYSTICK_BUTTON
                        && self.input.joystick_button_down[joystick as usize][button as usize]
                    {
                        off_x -= 3;
                    }
                    self.display.camera_rotation_add_xy[X] +=
                        (off_x as f32 * CAMERA_ROTATION_RATE * self.engine.main_frame_skip as f32) as i32;
                }
            }
        }
    }
}

// ---- events

/// How far a stick must move before it does something...
const JOY_STICK_TOLERANCE: f32 = JOY_TOLERANCE as f32 / 32768.0;

impl Game {
    /// Looks for gamepads...
    pub fn input_open_joysticks(&mut self) {
        self.input_joysticks();
        log!("INFO:   Found {} joysticks...", self.input.num_joystick);
    }

    /// Puts the pointer somewhere, without that counting as a movement...
    pub fn warp_mouse(&mut self, x: f32, y: f32) {
        let x = x * self.display.screen_x as f32 / self.display.virtual_x;
        let y = y * self.display.screen_y as f32 / self.display.virtual_y;
        self.platform.warp_mouse(x as i32, y as i32);
    }

    /// This function asks the system what's happening, and translates that into something more
    /// useful.  It fills up lots of input arrays...
    pub fn input_read(&mut self) {
        self.input.key_pressed.fill(false);
        self.input.key_unpressed.fill(false);
        for i in 0..MAX_JOYSTICK as usize {
            self.input.joystick_button_pressed[i].fill(false);
            self.input.joystick_button_unpressed[i].fill(false);
        }
        if DEVTOOL {
            self.input_show_errors();
        }
        for event in self.platform.take_events() {
            match event {
                Event::Key { scancode, down, character } => self.input_key(scancode, down, character),
                Event::MouseMoved { x, y } => {
                    self.input.mouse_idle_timer = 0;
                    self.input.mouse_x = x * self.display.virtual_x / self.display.screen_x as f32;
                    self.input.mouse_y = y * self.display.virtual_y / self.display.screen_y as f32;
                }
                Event::MouseButton { button, down } => self.input_mouse_button(button, down),
                Event::Resized { w, h } => self.display_handle_resize(w, h),
                Event::Quit => self.engine.quitgame = 1,
            }
        }
        // Buttons are ignored while the pointer is hidden, so now and then check which ones are really
        // being held...
        if self.engine.main_video_frame & 15 == 8 {
            for button in 0..MAX_MOUSE_BUTTON as usize {
                let down = self.platform.mouse_button_down(button);
                if down as u8 != self.input.mouse_down[button] {
                    if !down {
                        self.input.mouse_unpressed[button] = 1;
                    } else if self.input.mouse_draw as i32 != 0 {
                        self.input.mouse_pressed[button] = true;
                    }
                    self.input.mouse_down[button] = down as u8;
                }
            }
        }
        self.input_joysticks();
    }

    fn input_key(&mut self, scancode: usize, down: bool, character: Option<u8>) {
        if down {
            if !self.input.key_down[scancode] {
                self.input.key_down[scancode] = true;
                self.input.key_pressed[scancode] = true;
                self.input.window_key_pressed[scancode] = true;

                // Remember the key...
                self.input.last_key_pressed = scancode as u16;
            }
            if let Some(character) = character {
                self.input_write_key_buffer(character);
            }
        } else if self.input.key_down[scancode] {
            self.input.key_down[scancode] = false;
            self.input.key_unpressed[scancode] = true;
        }
    }

    fn input_mouse_button(&mut self, button: usize, down: bool) {
        self.input.mouse_idle_timer = 0;
        if down {
            if self.input.mouse_draw != 0 && self.input.mouse_down[button] == 0 {
                self.input.mouse_pressed[button] = true;
                self.input.mouse_down[button] = 1;
            }
        } else if self.input.mouse_down[button] != 0 {
            self.input.mouse_unpressed[button] = 1;
            self.input.mouse_down[button] = 0;
        }
    }

    fn input_joystick_button(&mut self, joystick: usize, button: usize, down: bool) {
        if self.input.joystick_button_down[joystick][button] == down {
            return;
        }
        self.input.joystick_button_down[joystick][button] = down;
        if down {
            self.input.joystick_button_pressed[joystick][button] = true;
            self.input.last_btn_pressed = button as u16;
        } else {
            self.input.joystick_button_unpressed[joystick][button] = true;
        }
    }

    /// Reads the gamepads...
    fn input_joysticks(&mut self) {
        let pads = self.platform.read_gamepads();
        self.input.num_joystick = pads.iter().rposition(Option::is_some).map_or(0, |last| last as i32 + 1);
        for (joystick, pad) in pads.into_iter().enumerate() {
            // A missing one is the same as one that nobody touches...
            let pad = pad.unwrap_or_default();
            for axis in 0..2 {
                let distance = (pad.left[axis].abs() - JOY_STICK_TOLERANCE).max(0.0) / (1.0 - JOY_STICK_TOLERANCE);
                self.input.joystick_position_xy[joystick][axis] = distance.copysign(pad.left[axis]);
            }
            let mut buttons = pad.buttons;
            for (value, low, high) in [(pad.right[X], 24, 27), (pad.right[Y], 25, 28)] {
                // The right stick acts like four buttons...
                buttons |= ((value < -JOY_STICK_TOLERANCE) as u32) << low;
                buttons |= ((value > JOY_STICK_TOLERANCE) as u32) << high;
            }
            for button in 1..MAX_JOYSTICK_BUTTON as usize {
                self.input_joystick_button(joystick, button, buttons >> button & 1 != 0);
            }
        }
    }

    /// Puts new errors from the log file in the message window...
    fn input_show_errors(&mut self) {
        let stack = self.mem.enter();
        let text = self.mem.alloca(80);
        for error in crate::logfile::take_errors() {
            self.mem.set_str(text, &error);
            self.message_add(text, NULL, false);
        }
        self.mem.leave(stack);
    }
}
