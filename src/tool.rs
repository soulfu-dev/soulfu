// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const KANJI_ADD_VERTEX: u16 = 0;
pub const KANJI_ADD_TRIANGLE: u16 = 1;
pub const KANJI_MOV_VERTEX: u16 = 2;
pub const KANJI_DEL_VERTEX: u16 = 3;
pub const PITCH_DIVISIONS: i32 = 25;

pub struct ToolState {
    pub tracker_adding_note: bool,
    pub tracker_adding_note_time: u16,
    pub tracker_adding_note_duration: u16,
    pub tracker_adding_note_pitch: u8,
    pub tracker_stall: bool,
    pub kanji_copy_from: u16,
    pub kanji_select: [u16; 3],
    pub num_kanji_select: u16,
    pub kanji_last_mode: u16,
}

impl Default for ToolState {
    fn default() -> Self {
        Self {
            tracker_adding_note: false,
            tracker_adding_note_time: 0,
            tracker_adding_note_duration: 0,
            tracker_adding_note_pitch: 0,
            tracker_stall: false,
            kanji_copy_from: 0,
            kanji_select: [NO_ITEM, NO_ITEM, NO_ITEM],
            num_kanji_select: 0,
            kanji_last_mode: 55,
        }
    }
}

impl Game {
    /// This function handles the tracker interface, and draws most of the tracker window.
    pub fn tool_tracker(
        &mut self,
        tlx: f32,
        tly: f32,
        brx: f32,
        bry: f32,
        mut mus_data: Ptr,
        mut position: i32,
        snap: i32,
        instrument: i32,
        volume: i32,
        pan: u8,
    ) -> i32 {
        let stack = self.mem.enter();
        let note_string = self.mem.alloca(32); // [u8; 32]

        display_texture_off();
        let mut divy = PITCH_DIVISIONS as f32;
        divy = (bry - tly) / divy;
        let mut steal_value: i32 = -1;
        let mut i: i32 = 0;

        // Draw the notes...  But first skip over the header...
        if let Some(t1) = self.mem.scan_int(mus_data) {
            i = t1;
        } // Number of instruments
        mus_data += 16 + ((i as u32) << 4);
        let mut notes: i32 = 0;
        if let Some(t2) = self.mem.scan_int(mus_data) {
            notes = t2;
        } // Number of notes...
        let note_string_location = mus_data;
        mus_data += 16;

        // Now find the starting note for our position...
        i = 0;
        position <<= 4;
        let mut keepgoing = true;
        while i < notes && keepgoing {
            let time = self.sdf_read_unsigned_short(mus_data) as i32;
            let duration = self.sdf_read_unsigned_short(mus_data + 2) as i32;
            if time + duration > position {
                // Found the first note
                keepgoing = false;
            } else {
                // Not the note we're lookin' for...
                mus_data += 8;
                i += 1;
            }
        }
        let start_note = i;
        let start_data = mus_data;

        // Now draw the notes belonging to unselected instruments
        let timx = (brx - tlx) / 64.0;
        let mut x: f32;
        let mut y: f32;
        for j in 0..2u8 {
            i = start_note;
            mus_data = start_data;
            keepgoing = true;
            while i < notes && keepgoing {
                let mut time = self.sdf_read_unsigned_short(mus_data) as i32;
                if time > position + 64 {
                    // Stop if we don't need to draw any more...  Notes should be in order of their play times...
                    keepgoing = false;
                } else {
                    let mut duration = self.sdf_read_unsigned_short(mus_data + 2) as i32;
                    if time < position {
                        // Clip the left side...
                        duration -= position - time;
                        time += position - time;
                    }
                    if time + duration > position + 64 {
                        // Clip the right side...
                        duration = position + 64 - time;
                    }
                    if duration > 0 {
                        // Draw the note
                        let note_instrument = self.mem[mus_data + 4];
                        if (note_instrument as i32 == instrument && j == 1)
                            || (note_instrument as i32 != instrument && j == 0)
                        {
                            let note_pitch = self.mem[mus_data + 6];
                            if note_pitch < PITCH_DIVISIONS as u8 {
                                if j == 0 {
                                    self.display_color_alpha(INSTRUMENT_COLOR + (note_instrument & 7) as u32 * 4);
                                } else {
                                    self.display_color(INSTRUMENT_COLOR + (note_instrument & 7) as u32 * 4);
                                }
                                x = tlx + (time - position) as f32 * timx;
                                y = tly + note_pitch as f32 * divy;
                                display_start_fan();
                                display_vertex_xy(x, y);
                                display_vertex_xy(x + timx * duration as f32, y);
                                display_vertex_xy(x + timx * duration as f32, y + divy);
                                display_vertex_xy(x, y + divy);
                                display_end();
                            }
                        }
                    }
                    mus_data += 8;
                    i += 1;
                }
            }
        }

        // The border...
        self.display_color(GOLD);
        display_start_line();
        display_vertex_xy(tlx, tly);
        display_vertex_xy(brx, tly);
        display_end();
        display_start_line();
        display_vertex_xy(tlx, bry);
        display_vertex_xy(brx, bry);
        display_end();
        display_start_line();
        display_vertex_xy(tlx, tly);
        display_vertex_xy(tlx, bry);
        display_end();
        display_start_line();
        display_vertex_xy(brx, tly);
        display_vertex_xy(brx, bry);
        display_end();

        // The second divisions...
        display_start_line();
        x = tlx + (brx - tlx) * 0.25;
        display_vertex_xy(x, tly);
        display_vertex_xy(x, bry);
        display_end();
        display_start_line();
        x = tlx + (brx - tlx) * 0.50;
        display_vertex_xy(x, tly);
        display_vertex_xy(x, bry);
        display_end();
        display_start_line();
        x = tlx + (brx - tlx) * 0.75;
        display_vertex_xy(x, tly);
        display_vertex_xy(x, bry);
        display_end();

        // The second subdivisions...
        self.display_color_alpha(GOLD);
        let mut divx = snap as f32;
        divx = (brx - tlx) / (divx * 4.0);
        x = tlx;
        for i in 0..snap << 2 {
            if i & 15 != 0 {
                display_start_line();
                display_vertex_xy(x, tly);
                display_vertex_xy(x, bry);
                display_end();
            }
            x += divx;
        }

        // The pitch subdivisions...
        self.display_color_alpha(GOLD);
        y = tly + divy;
        for i in 0..PITCH_DIVISIONS - 1 {
            if i == PITCH_DIVISIONS / 2 - 1 {
                self.display_color(GOLD);
            }
            display_start_line();
            display_vertex_xy(tlx, y);
            display_vertex_xy(brx, y);
            display_end();
            if i == PITCH_DIVISIONS / 2 {
                self.display_color_alpha(GOLD);
            }
            y += divy;
        }

        // Check for mouse over...  Add notes and remove notes...
        self.tool.tracker_stall = false;
        if self.input.mouse_x > tlx && self.input.mouse_y > tly && self.input.mouse_x < brx && self.input.mouse_y < bry
        {
            self.input.mouse_current_object = self.script.current_object_data;
            self.input.mouse_current_item = self.script.current_object_item;
            if self.input.mouse_last_object == self.script.current_object_data
                && self.input.mouse_last_item == self.script.current_object_item
            {
                let blockx = ((self.input.mouse_x - tlx) / divx) as i32;
                let blocky = ((self.input.mouse_y - tly) / divy) as i32;
                if self.tool.tracker_adding_note {
                    // Draw a long box...
                    let mut duration = blockx * 16 / snap + position;
                    let mut time = self.tool.tracker_adding_note_time as i32;
                    if duration < time {
                        // Switch 'em around if dragging to the left...
                        time = duration;
                        duration = self.tool.tracker_adding_note_time as i32;
                    }
                    duration += 16 / snap;
                    duration -= time;

                    // Clip left...
                    if time < position {
                        duration -= position - time;
                        time = position;
                    }
                    // Clip right...
                    if duration + time > position + 64 {
                        duration = position + 64 - time;
                    }
                    // Draw it already...
                    x = tlx + (time - position) as f32 * timx;
                    y = tly + self.tool.tracker_adding_note_pitch as f32 * divy;
                    display_start_fan();
                    display_vertex_xy(x, y);
                    display_vertex_xy(x + duration as f32 * timx, y);
                    display_vertex_xy(x + duration as f32 * timx, y + divy);
                    display_vertex_xy(x, y + divy);
                    display_end();
                } else {
                    // Draw a normal box...
                    x = tlx + blockx as f32 * divx;
                    y = tly + blocky as f32 * divy;
                    self.display_color_alpha(GOLD);
                    display_start_fan();
                    display_vertex_xy(x, y);
                    display_vertex_xy(x + divx, y);
                    display_vertex_xy(x + divx, y + divy);
                    display_vertex_xy(x, y + divy);
                    display_end();
                }

                if !self.tool.tracker_stall {
                    if self.input.mouse_pressed[0] && !self.tool.tracker_adding_note {
                        // Start to add a note
                        self.tool.tracker_adding_note = true;
                        self.tool.tracker_adding_note_time = (blockx * 16 / snap) as u16 + position as u16;
                        self.tool.tracker_adding_note_pitch = blocky as u8;
                    }
                    if self.input.mouse_unpressed[0] != 0 && self.tool.tracker_adding_note {
                        // Finish adding a note
                        self.tool.tracker_adding_note = false;

                        // Figure out the duration...
                        self.tool.tracker_adding_note_duration = (blockx * 16 / snap) as u16 + position as u16;
                        if self.tool.tracker_adding_note_duration < self.tool.tracker_adding_note_time {
                            // Switch 'em around if dragging to the left...
                            i = self.tool.tracker_adding_note_duration as i32;
                            self.tool.tracker_adding_note_duration = self.tool.tracker_adding_note_time;
                            self.tool.tracker_adding_note_time = i as u16;
                        }
                        self.tool.tracker_adding_note_duration += (16 / snap) as u16;
                        self.tool.tracker_adding_note_duration -= self.tool.tracker_adding_note_time;

                        // Create the note data string...
                        self.sdf_write_unsigned_short(note_string, self.tool.tracker_adding_note_time);
                        self.sdf_write_unsigned_short(note_string + 2, self.tool.tracker_adding_note_duration);
                        self.mem[note_string + 4] = instrument as u8;
                        self.mem[note_string + 5] = volume as u8;
                        self.mem[note_string + 6] = self.tool.tracker_adding_note_pitch;
                        self.mem[note_string + 7] = pan;

                        // Figure out where to put the string...
                        mus_data = note_string_location + 16;
                        let mut added_okay = false;
                        i = 0;
                        while i < notes {
                            let time = self.sdf_read_unsigned_short(mus_data) as i32;
                            if time > self.tool.tracker_adding_note_time as i32 {
                                // Insert the note...
                                added_okay = self.sdf_insert_data(mus_data, note_string, 8);
                                i = notes + 200;
                            }
                            mus_data += 8;
                            i += 1;
                        }
                        if i == notes && !added_okay {
                            // Got to end of file without adding, so try appending to end...
                            added_okay = self.sdf_insert_data(mus_data, note_string, 8);
                        }

                        // Then write the note header...
                        if added_okay {
                            notes += 1;
                            self.mem.set_str(note_string, &format!("{} NOTES          ", notes));
                            self.mem.copy(note_string_location, note_string, 16);
                        }

                        // Stop the music
                        self.play_music(NULL, 0, MUSIC_STOP);

                        // Don't allow any further operations...
                        self.tool.tracker_stall = true;
                    }
                    if self.input.mouse_pressed[1] || self.input.mouse_pressed[2] {
                        // Remove a note...  Search for the note we're removing...
                        let mut j: u8 = 0;
                        while j < 2 {
                            i = start_note;
                            mus_data = start_data;
                            keepgoing = true;
                            while i < notes && keepgoing {
                                let mut time = self.sdf_read_unsigned_short(mus_data) as i32;
                                if time > position + 64 {
                                    // Stop if we don't need to look any more...  Notes should be in order of their play times...
                                    keepgoing = false;
                                } else {
                                    let mut duration = self.sdf_read_unsigned_short(mus_data + 2) as i32;
                                    if time < position {
                                        // Clip the left side...
                                        duration -= position - time;
                                        time += position - time;
                                    }
                                    if time + duration > position + 64 {
                                        // Clip the right side...
                                        duration = position + 64 - time;
                                    }
                                    if duration > 0 {
                                        // Check the note
                                        let note_instrument = self.mem[mus_data + 4];
                                        if (note_instrument as i32 == instrument && j == 0)
                                            || (note_instrument as i32 != instrument && j == 1)
                                        {
                                            let note_pitch = self.mem[mus_data + 6];
                                            if note_pitch < PITCH_DIVISIONS as u8 {
                                                x = tlx + (time - position) as f32 * timx;
                                                y = tly + note_pitch as f32 * divy;

                                                // Check if mouse is inside the drawn image...
                                                if self.input.mouse_x > x
                                                    && self.input.mouse_y > y
                                                    && self.input.mouse_x < x + timx * duration as f32
                                                    && self.input.mouse_y < y + divy
                                                {
                                                    // Looks like this is the note to kill...
                                                    if self.input.mouse_pressed[2] {
                                                        // Oops...  Just stealing the pan, volume, etc....
                                                        steal_value = self.mem[mus_data + 5] as i32;
                                                        steal_value <<= 8; // Volume
                                                        steal_value += self.mem[mus_data + 7] as i32;
                                                        steal_value <<= 8; // Pan
                                                        steal_value += note_instrument as i32; // Instrument

                                                        // Don't allow any further operations...
                                                        self.tool.tracker_stall = true;
                                                        keepgoing = false;
                                                        j = 3;
                                                    } else {
                                                        // Now get rid of it...
                                                        notes -= 1;
                                                        self.mem.set_str(
                                                            note_string,
                                                            &format!("{} NOTES          ", notes),
                                                        );
                                                        self.mem.copy(note_string_location, note_string, 16);
                                                        self.sdf_insert_data(mus_data, NULL, -8);

                                                        // Stop the music
                                                        self.play_music(NULL, 0, MUSIC_STOP);

                                                        // Don't allow any further operations...
                                                        self.tool.tracker_stall = true;
                                                        keepgoing = false;
                                                        j = 3;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    mus_data += 8;
                                    i += 1;
                                }
                            }
                            j += 1;
                        }
                    }
                }
            }
        }

        display_texture_on();
        self.mem.leave(stack);
        steal_value
    }

    /// This function draws the specified kanji character at x,y on the screen.  Screen size
    /// is assumed to be 400x300.  Also allows editing...
    pub fn tool_kanjiedit(&mut self, mut kanji: u16, x: f32, y: f32, mut scale: f32, edit_mode: u16) {
        let stack = self.mem.enter();
        let new_data = self.mem.alloca(4); // [u8; 4]

        scale *= 0.00390625;
        let mut vx: f32;
        let mut vy: f32;

        // Do we have the kanji file?
        if self.display.kanji_data != NULL {
            // Make sure the desired character is valid...
            let mut num_kanji = self.mem[self.display.kanji_data] as u16;
            num_kanji <<= 8;
            num_kanji += self.mem[self.display.kanji_data + 1] as u16;
            if kanji < num_kanji {
                display_texture_off();
                let mut data = self.display.kanji_data + 2 + ((kanji as u32) << 2);
                let mut offset = self.sdf_read_unsigned_int(data);
                data = self.display.kanji_data + offset;
                let mut num_vertex = self.mem[data] as u16;
                data += 1;
                let vertex_data = data;
                data += (num_vertex as u32) << 1;
                let mut num_triangle = self.mem[data] as u16;
                data += 1;
                let mut triangle_data = data;

                // Draw the kanji character
                self.display_color(WHITE);
                for _i in 0..num_triangle {
                    display_start_fan();
                    let mut vertex = self.mem[data] as u16;
                    vertex <<= 1;
                    data += 1;
                    vx = x + self.mem[vertex_data + vertex as u32] as f32 * scale;
                    vertex += 1;
                    vy = y + self.mem[vertex_data + vertex as u32] as f32 * scale;
                    display_vertex_xy(vx, vy);

                    vertex = self.mem[data] as u16;
                    vertex <<= 1;
                    data += 1;
                    vx = x + self.mem[vertex_data + vertex as u32] as f32 * scale;
                    vertex += 1;
                    vy = y + self.mem[vertex_data + vertex as u32] as f32 * scale;
                    display_vertex_xy(vx, vy);

                    vertex = self.mem[data] as u16;
                    vertex <<= 1;
                    data += 1;
                    vx = x + self.mem[vertex_data + vertex as u32] as f32 * scale;
                    vertex += 1;
                    vy = y + self.mem[vertex_data + vertex as u32] as f32 * scale;
                    display_vertex_xy(vx, vy);
                    display_end();
                }

                // Unselect vertices
                if edit_mode != self.tool.kanji_last_mode {
                    self.tool.num_kanji_select = 0;
                    self.tool.kanji_select[0] = NO_ITEM;
                    self.tool.kanji_select[1] = NO_ITEM;
                    self.tool.kanji_select[2] = NO_ITEM;
                }
                self.tool.kanji_last_mode = edit_mode;

                // Draw its vertices
                for i in 0..num_vertex {
                    let mut vertex = i << 1;
                    vx = x + self.mem[vertex_data + vertex as u32] as f32 * scale;
                    vertex += 1;
                    vy = y + self.mem[vertex_data + vertex as u32] as f32 * scale;
                    if i == self.tool.kanji_select[0]
                        || i == self.tool.kanji_select[1]
                        || i == self.tool.kanji_select[2]
                    {
                        self.display_2d_marker(RED, vx, vy, self.script.script_window_scale * 0.25);
                    } else {
                        self.display_2d_marker(BLUE, vx, vy, self.script.script_window_scale * 0.25);
                    }
                }

                // Draw the guidelines
                self.display_color(RED);
                display_start_line();
                vx = x + 16.0 * scale;
                vy = y + 16.0 * scale;
                display_vertex_xy(vx, vy);
                vy = y + 240.0 * scale;
                display_vertex_xy(vx, vy);
                display_end();
                display_start_line();
                vx = x + 240.0 * scale;
                vy = y + 16.0 * scale;
                display_vertex_xy(vx, vy);
                vy = y + 240.0 * scale;
                display_vertex_xy(vx, vy);
                display_end();
                display_start_line();
                vx = x + 16.0 * scale;
                vy = y + 16.0 * scale;
                display_vertex_xy(vx, vy);
                vx = x + 240.0 * scale;
                display_vertex_xy(vx, vy);
                display_end();
                display_start_line();
                vx = x + 16.0 * scale;
                vy = y + 240.0 * scale;
                display_vertex_xy(vx, vy);
                vx = x + 240.0 * scale;
                display_vertex_xy(vx, vy);
                display_end();

                // Handle clicks
                if edit_mode == KANJI_MOV_VERTEX && self.input.mouse_down[0] == 0 {
                    self.tool.kanji_select[0] = NO_ITEM;
                    self.tool.num_kanji_select = 0;
                }
                let mut bytes_added: i16 = 0;
                if self.input.mouse_x > x
                    && self.input.mouse_y > y
                    && self.input.mouse_x < x + 255.0 * scale
                    && self.input.mouse_y < y + 255.0 * scale
                {
                    self.input.mouse_current_object = self.script.current_object_data;
                    if self.input.mouse_last_object == self.script.current_object_data {
                        vx = (self.input.mouse_x - x) / scale;
                        vy = (self.input.mouse_y - y) / scale;
                        if edit_mode == KANJI_MOV_VERTEX
                            && self.tool.num_kanji_select == 1
                            && self.tool.kanji_select[0] < num_vertex
                        {
                            let mut vertex = self.tool.kanji_select[0];
                            vertex <<= 1;
                            self.mem[vertex_data + vertex as u32] = vx as i32 as u8;
                            vertex += 1;
                            self.mem[vertex_data + vertex as u32] = vy as i32 as u8;
                        }
                        if self.input.mouse_pressed[0] {
                            if edit_mode == KANJI_ADD_VERTEX {
                                if num_vertex < 255 {
                                    self.mem[new_data] = vx as i32 as u8;
                                    self.mem[new_data + Y as u32] = vy as i32 as u8;
                                    if self.sdf_insert_data(triangle_data - 1, new_data, 2) {
                                        num_vertex += 1;
                                        self.mem[vertex_data - 1] = num_vertex as u8;
                                        bytes_added = 2;
                                    }
                                }
                            } else {
                                // Find the nearest vertex to vx, vy
                                let mut best_vertex = NO_ITEM;
                                let mut best_distance: u16 = 10;
                                for i in 0..num_vertex {
                                    let mut vertex = i << 1;
                                    let mut distance_x =
                                        self.mem[vertex_data + vertex as u32] as i16 - vx as i32 as u8 as i16;
                                    vertex += 1;
                                    let mut distance_y =
                                        self.mem[vertex_data + vertex as u32] as i16 - vy as i32 as u8 as i16;
                                    distance_x = distance_x.abs();
                                    distance_y = distance_y.abs();
                                    let distance = distance_x as u16 + distance_y as u16;
                                    if distance < best_distance {
                                        best_vertex = i;
                                        best_distance = distance;
                                    }
                                }
                                if best_vertex < num_vertex {
                                    // Found the closest vertex...
                                    let mut vertex = best_vertex << 1;
                                    vx = x + self.mem[vertex_data + vertex as u32] as f32 * scale;
                                    vertex += 1;
                                    vy = y + self.mem[vertex_data + vertex as u32] as f32 * scale;
                                    self.display_2d_marker(RED, vx, vy, self.script.script_window_scale * 0.25);

                                    if edit_mode == KANJI_MOV_VERTEX {
                                        self.tool.kanji_select[0] = best_vertex;
                                        self.tool.num_kanji_select = 1;
                                    } else if edit_mode == KANJI_ADD_TRIANGLE {
                                        if self.tool.num_kanji_select < 3 {
                                            self.tool.kanji_select[self.tool.num_kanji_select as usize] = best_vertex;
                                            self.tool.num_kanji_select += 1;
                                        }
                                        if self.tool.num_kanji_select == 3 {
                                            if num_triangle < 255 {
                                                // Add a triangle...
                                                if self.tool.kanji_select[0] < num_vertex
                                                    && self.tool.kanji_select[1] < num_vertex
                                                    && self.tool.kanji_select[2] < num_vertex
                                                {
                                                    self.mem[new_data] = self.tool.kanji_select[0] as u8;
                                                    self.mem[new_data + 1] = self.tool.kanji_select[1] as u8;
                                                    self.mem[new_data + 2] = self.tool.kanji_select[2] as u8;
                                                    if self.sdf_insert_data(triangle_data, new_data, 3) {
                                                        num_triangle += 1;
                                                        self.mem[triangle_data - 1] = num_triangle as u8;
                                                        bytes_added = 3;
                                                    }
                                                }
                                            }
                                            self.tool.num_kanji_select = 0;
                                            self.tool.kanji_select[0] = NO_ITEM;
                                            self.tool.kanji_select[1] = NO_ITEM;
                                            self.tool.kanji_select[2] = NO_ITEM;
                                        }
                                    } else if edit_mode == KANJI_DEL_VERTEX
                                        && self.sdf_insert_data(vertex_data + ((best_vertex as u32) << 1), NULL, -2)
                                    {
                                        num_vertex -= 1;
                                        self.mem[vertex_data - 1] = num_vertex as u8;
                                        bytes_added = -2;

                                        // Delete any shared triangles...  Correct vertex indices too...
                                        triangle_data -= 2;
                                        data = triangle_data;
                                        let mut i: u16 = 0;
                                        while i < num_triangle {
                                            if self.mem[data] as u16 == best_vertex
                                                || self.mem[data + 1] as u16 == best_vertex
                                                || self.mem[data + 2] as u16 == best_vertex
                                            {
                                                // Delete shared triangle...
                                                i -= 1;
                                                num_triangle -= 1;
                                                self.sdf_insert_data(data, NULL, -3);
                                                bytes_added -= 3;
                                            } else {
                                                // Renumber higher vertices...
                                                if self.mem[data] as u16 > best_vertex {
                                                    self.mem[data] -= 1;
                                                }
                                                if self.mem[data + 1] as u16 > best_vertex {
                                                    self.mem[data + 1] -= 1;
                                                }
                                                if self.mem[data + 2] as u16 > best_vertex {
                                                    self.mem[data + 2] -= 1;
                                                }
                                                data += 3;
                                            }
                                            i += 1;
                                        }
                                        self.mem[triangle_data - 1] = num_triangle as u8;
                                    }
                                }
                            }
                        }
                    }
                }
                if bytes_added != 0 {
                    // Change later offsets...
                    kanji += 1;
                    while kanji < num_kanji {
                        data = self.display.kanji_data + 2 + ((kanji as u32) << 2);
                        offset = self.sdf_read_unsigned_int(data);
                        offset += bytes_added as u32;
                        self.sdf_write_unsigned_int(data, offset);
                        kanji += 1;
                    }
                }

                display_texture_on();
            }
        }
        self.mem.leave(stack);
    }
}
