// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::platform::WindowOptions;
use crate::prelude::*;

pub const TEXTURE_NO_ALPHA: u16 = 0; // Normal texture
pub const TEXTURE_ALPHA: u16 = 1; // Color keyed transparency, Prefix '-'
pub const TEXTURE_SUPER_ALPHA: u16 = 2; // Color keyed with edge blur, Prefix '='
pub const TEXTURE_ON_CARD: u8 = 4; // Has been loaded onto the card
pub const ZNEAR: f32 = 0.625; // The near frustum plane
pub const ALPHA_TOLERANCE: i16 = 64; // Tolerance for color key transparency
pub const ALPHA_BLUR: i32 = 75; // Amount to fade neighbors in '=' prefixed files
pub const ALPHA_MIN: i32 = 0; // Minimum alpha allowed for neighbors
pub const FADE_IN: i8 = -4;
pub const FADE_OUT: i8 = 4;
pub const FADE_TYPE_NONE: u8 = 0; // No fade
pub const FADE_TYPE_CIRCLE: u8 = 1; // Circle fade
pub const FADE_TYPE_WARNING: u8 = 2; // Warning flash
pub const FADE_TYPE_FULL: u8 = 3; // Fullscreen fade
pub const CIRCLE_QUARTER: u32 = 8; // Points in a quarter circle
pub const CIRCLE_POINTS: i32 = CIRCLE_QUARTER as i32 * 4; // Number of points in the circle fade effect
pub const CIRCLE_TOTAL_POINTS: i32 = CIRCLE_POINTS + 5; // 4 for corners, 1 redundant
pub const WARNING_SIZE: f32 = 20.0;
pub const ONE_OVER_255: f32 = 0.003921568627450980392156862745098;

pub struct DisplayState {
    pub kanji_data: Ptr,
    /// Center of the circle
    pub fade_x: f32,
    /// Center of the circle
    pub fade_y: f32,
    pub fade_type: u8,
    /// 0 is normal, 255 is fully faded
    pub fade_time: i16,
    /// In or Out
    pub fade_direction: i8,
    pub screen_shake_timer: i16,
    pub screen_shake_amount: f32,
    pub screen_frustum_x: f32,
    pub screen_frustum_y: f32,
    /// Global control for cartoon lines
    pub line_mode: u8,
    /// Movement offsets for camera...
    pub camera_rotation_add_xy: [i32; 2],
    /// The last distance of the camera from the players
    pub camera_distance: f32,
    /// The desired distance of the camera from the players
    pub camera_to_distance: f32,
    /// The side vector of the camera
    pub camera_side_xyz: [f32; 3],
    /// For doin' the view triangle on the automap...
    pub map_side_xy: [f32; 2],
    pub texture_ascii: u32,
    /// Used for drawing joint number particles in modeler...
    pub texture_ascii_ptr: u32,
    pub texture_bookfnt: u32,
    pub texture_paper: [u32; 2],
    pub texture_winalt: u32,
    pub texture_winside: u32,
    pub texture_wincorn: u32,
    pub texture_wintrim: u32,
    pub texture_winmini: u32,
    pub texture_winminy: u32,
    pub texture_winslid: u32,
    pub texture_wininput: u32,
    pub texture_petrify: u32,
    pub texture_armor: u32,
    pub texture_armorst: u32,
    pub texture_automap_stair: u32,
    pub texture_automap_town: u32,
    pub texture_automap_boss: u32,
    pub texture_automap_virtue: u32,
    pub texture_bad_mpsamp00: u32,
    pub texture_bad_mpsamp01: u32,
    pub texture_bad_mpfence: u32,
    pub texture_bad_mppave: u32,
    pub texture_bad_mpdecal: u32,
    pub texture_bad_mphsbt00: u32,
    pub texture_bad_mphsmd00: u32,
    pub texture_bad_mphstp00: u32,
    pub texture_bad_mpflor00: u32,
    pub max_texture_size: u32,
    pub onscreen_draw_count: u16,
    /// The y screen size
    pub screen_y: i32,
    pub virtual_y: f32,
    pub virtual_x: f32,
    /// = FALSE;
    pub drawing_world: bool,
    /// The x screen size
    pub screen_x: i32,
    pub screen_sizes_xy: [[u16; 2]; 16],
    /// = FALSE;
    pub fast_and_ugly_active: u8,
    /// = FALSE;
    pub volumetric_shadows_on: bool,
    /// = FALSE;
    pub mip_map_active: u8,
}

impl Default for DisplayState {
    fn default() -> Self {
        Self {
            kanji_data: NULL,
            fade_x: 0.0,
            fade_y: 0.0,
            fade_type: 0,
            fade_time: 0,
            fade_direction: 0,
            screen_shake_timer: 0,
            screen_shake_amount: 0.0,
            screen_frustum_x: 0.0,
            screen_frustum_y: 0.0,
            line_mode: 0,
            camera_rotation_add_xy: [0, 0],
            camera_distance: 30.0,
            camera_to_distance: 30.0,
            camera_side_xyz: [0.0; 3],
            map_side_xy: [0.0; 2],
            texture_ascii: 0,
            texture_ascii_ptr: 0,
            texture_bookfnt: 0,
            texture_paper: [0, 0],
            texture_winalt: 0,
            texture_winside: 0,
            texture_wincorn: 0,
            texture_wintrim: 0,
            texture_winmini: 0,
            texture_winminy: 0,
            texture_winslid: 0,
            texture_wininput: 0,
            texture_petrify: 0,
            texture_armor: 0,
            texture_armorst: 0,
            texture_automap_stair: 0,
            texture_automap_town: 0,
            texture_automap_boss: 0,
            texture_automap_virtue: 0,
            texture_bad_mpsamp00: 0,
            texture_bad_mpsamp01: 0,
            texture_bad_mpfence: 0,
            texture_bad_mppave: 0,
            texture_bad_mpdecal: 0,
            texture_bad_mphsbt00: 0,
            texture_bad_mphsmd00: 0,
            texture_bad_mphstp00: 0,
            texture_bad_mpflor00: 0,
            max_texture_size: 256,
            onscreen_draw_count: 0,
            screen_y: 300,
            virtual_y: 300.0,
            virtual_x: 400.0,
            drawing_world: false,
            screen_x: 400,
            screen_sizes_xy: [
                [320, 200],
                [320, 240],
                [640, 400],
                [640, 480],
                [800, 600],
                [1024, 768],
                [1280, 720],
                [1280, 1024],
                [1366, 768],
                [1600, 1200],
                [1920, 1080],
                [2560, 1440],
                [3840, 2160],
                [0, 0],
                [0, 0],
                [0, 0],
            ],
            fast_and_ugly_active: 0,
            volumetric_shadows_on: false,
            mip_map_active: 0,
        }
    }
}

/// This function draws the specified ascii character at x,y on the screen.  Screen size
/// is assumed to be 400x300.  Note that the proper texture must be picked before calling
/// this function, and the vertex color should be set to white (unless tinting is
/// desired).  Perspective should also be turned off prior to calling, and zbuffering
/// should be turned off too.  Alpha blending should be turned on.  Shading should be
/// turned off (we want 'em flat shaded).  Scale of 10 is normal size.  Texturing should
/// be on too.
pub fn display_font(ascii: u8, x: f32, y: f32, scale: f32) {
    let tx = (ascii & 15) as f32 * 0.0625;
    let ty = (ascii >> 4) as f32 * 0.0625;
    display_start_fan();
    display_texpos_xy(tx, ty);
    display_vertex_xy(x, y);
    display_texpos_xy(tx + 0.0625, ty);
    display_vertex_xy(x + scale, y);
    display_texpos_xy(tx + 0.0625, ty + 0.0625);
    display_vertex_xy(x + scale, y + scale);
    display_texpos_xy(tx, ty + 0.0625);
    display_vertex_xy(x, y + scale);
    display_end();
    // !!!BAD!!!
    // !!!BAD!!!
    // !!!BAD!!!
    // !!!BAD!!!
    // !!!BAD!!!  Should probably inline this in display_string...
    // !!!BAD!!!
    // !!!BAD!!!
    // !!!BAD!!!
    // !!!BAD!!!
}

/// This function works just like display_font(), except this one can skew the fonts...
pub fn display_book_font(ascii: u8, x: f32, y: f32, xtr: f32, ytr: f32, scale: f32) {
    let tx = (ascii & 15) as f32 / 16.0;
    let ty = (ascii >> 4) as f32 / 16.0;
    display_start_fan();
    display_texpos_xy(tx, ty);
    display_vertex_xy(x, y);
    display_texpos_xy(tx + 0.0625, ty);
    display_vertex_xy(xtr, ytr);
    display_texpos_xy(tx + 0.0625, ty + 0.0625);
    display_vertex_xy(xtr, ytr + scale);
    display_texpos_xy(tx, ty + 0.0625);
    display_vertex_xy(x, y + scale);
    display_end();
    // !!!BAD!!!
    // !!!BAD!!!
    // !!!BAD!!!
    // !!!BAD!!!
    // !!!BAD!!!  Must inline this!!!  All of the data is setup already, just stick it in whenever
    // !!!BAD!!!  everything is working perfect...
    // !!!BAD!!!
    // !!!BAD!!!
    // !!!BAD!!!
}

pub fn display_zbuffer_write_off() {
    gl::depth_mask(false);
}

pub fn display_stencilbuffer_front() {
    gl::stencil_op(gl::KEEP, gl::KEEP, gl::DECR);
    gl::stencil_func(gl::ALWAYS, 0, 255);
}

pub fn display_viewport(x: i32, y: i32, w: i32, h: i32) {
    gl::viewport(x, y, w, h);
}

pub fn display_zbuffer_on() {
    gl::enable(gl::DEPTH_TEST);
    gl::depth_mask(true);
    gl::depth_func(gl::LEQUAL);
}

pub fn display_blend_light() {
    gl::enable(gl::BLEND);
    gl::blend_func(gl::SRC_ALPHA, gl::ONE);
}

pub fn display_pick_texture(x: u32) {
    gl::bind_texture(gl::TEXTURE_2D, x);
}

pub fn display_vertex_xy(x: f32, y: f32) {
    gl::vertex2f(x, y);
}

pub fn display_texpos_xy(x: f32, y: f32) {
    gl::tex_coord2f(x, y);
}

pub fn display_depth_scene() {
    gl::depth_range(0.5005, 1.0);
}

pub fn display_draw_off() {
    gl::color_mask(false, false, false, false);
}

pub fn display_texture_on() {
    gl::enable(gl::TEXTURE_2D);
}

pub fn display_cull_frontface() {
    gl::enable(gl::CULL_FACE);
    gl::front_face(gl::CCW);
}

pub fn display_stencilbuffer_off() {
    gl::disable(gl::STENCIL_TEST);
}

pub fn display_texture_off() {
    gl::disable(gl::TEXTURE_2D);
}

pub fn display_blend_off() {
    gl::disable(gl::BLEND);
}

pub fn display_paperdoll_off() {
    gl::disable(gl::ALPHA_TEST);
}

pub fn display_shade_off() {
    gl::shade_model(gl::FLAT);
}

pub fn display_cull_off() {
    gl::disable(gl::CULL_FACE);
}

pub fn display_blend_trans() {
    gl::enable(gl::BLEND);
    gl::blend_func(gl::SRC_ALPHA, gl::ONE_MINUS_SRC_ALPHA);
}

pub fn display_end() {
    gl::end();
}

pub fn display_stencilbuffer_on() {
    gl::enable(gl::STENCIL_TEST);
    gl::stencil_mask(255);
}

pub fn display_image(tlx: f32, tly: f32, brx: f32, bry: f32, image_number: u32) {
    display_pick_texture(image_number);
    display_start_fan();
    display_texpos_xy(0.0, 0.0);
    display_vertex_xy(tlx, tly);
    display_texpos_xy(1.0, 0.0);
    display_vertex_xy(brx, tly);
    display_texpos_xy(1.0, 1.0);
    display_vertex_xy(brx, bry);
    display_texpos_xy(0.0, 1.0);
    display_vertex_xy(tlx, bry);
    display_end();
}

pub fn display_draw_on() {
    gl::color_mask(true, true, true, true);
}

pub fn display_zbuffer_write_on() {
    gl::depth_mask(true);
}

pub fn display_shade_on() {
    gl::shade_model(gl::SMOOTH);
}

pub fn display_zbuffer_off() {
    gl::disable(gl::DEPTH_TEST);
    gl::depth_mask(false);
}

pub fn display_depth_layer(layer: i32) {
    if !DEVTOOL {
        gl::depth_range((0.5006 - layer as f32 * 0.0002) as f64, 1.0);
    }
}

pub fn display_start_line() {
    gl::begin(gl::LINES);
}

pub fn display_paperdoll_on() {
    gl::enable(gl::ALPHA_TEST);
}

pub fn display_paperdoll_func(alpha: i32) {
    gl::alpha_func(gl::GREATER, alpha as f32 * 0.00390625);
}

pub fn display_stencilbuffer_shadow(bias: i32) {
    gl::stencil_op(gl::KEEP, gl::KEEP, gl::KEEP);
    gl::stencil_func(gl::NOTEQUAL, bias, 255);
}

pub fn display_start_strip() {
    gl::begin(gl::TRIANGLE_STRIP);
}

pub fn display_stencilbuffer_back() {
    gl::stencil_op(gl::KEEP, gl::KEEP, gl::INCR);
    gl::stencil_func(gl::ALWAYS, 0, 255);
}

pub fn display_cull_on() {
    gl::enable(gl::CULL_FACE);
    gl::front_face(gl::CW);
}

pub fn display_vertex_xyz(x: f32, y: f32, z: f32) {
    gl::vertex3f(x, y, z);
}

pub fn display_start_line_loop() {
    gl::begin(gl::LINE_LOOP);
}

pub fn display_start_fan() {
    gl::begin(gl::TRIANGLE_FAN);
}

pub fn display_depth_overlay(depth: f32) {
    gl::depth_range(depth as f64, depth as f64 + 0.5 / MAX_WINDOW as f32 as f64);
}

impl Game {
    /// This function draws a slider bar at x,y.  W is how long it is (horizontal), or H is
    /// how tall it is (vertical).  Scale of 10.0f is normal.  Position is 0 to 1, and
    /// represents the position of the dinglethorpe
    pub fn display_slider(&self, mut x: f32, mut y: f32, w: u8, h: u8, scale: f32, position: f32) {
        // Error check...
        if w == 0 || h == 0 {
            return;
        }

        display_pick_texture(self.display.texture_winslid);
        let mut scale_x: f32;
        let mut scale_y: f32;
        if h > w {
            // Vertical bar
            let mut offset = 0.28125 * scale;
            let scale_h = scale * h as f32;
            let scale_w = 0.4375 * scale;
            scale_y = 0.35 * scale;
            self.display_color(WHITE);
            display_start_fan();
            display_texpos_xy(0.78125, 0.0);
            display_vertex_xy(x + offset, y + scale_y);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x + offset + scale_w, y + scale_y);
            display_texpos_xy(1.0, h as f32);
            display_vertex_xy(x + offset + scale_w, y + scale_h - scale_y);
            display_texpos_xy(0.78125, h as f32);
            display_vertex_xy(x + offset, y + scale_h - scale_y);
            display_end();

            // Book ends...  Bottom
            offset = 0.09375 * scale;
            scale_x = 0.8125 * scale;
            scale_y = 0.5 * scale;
            display_start_fan();
            display_texpos_xy(0.15625, 0.75);
            display_vertex_xy(x + offset, y + scale_h - scale_y);
            display_texpos_xy(0.5625, 0.75);
            display_vertex_xy(x + offset + scale_x, y + scale_h - scale_y);
            display_texpos_xy(0.5625, 1.0);
            display_vertex_xy(x + offset + scale_x, y + scale_h);
            display_texpos_xy(0.15625, 1.0);
            display_vertex_xy(x + offset, y + scale_h);
            display_end();

            // Book ends...  Top
            display_start_fan();
            display_texpos_xy(0.15625, 1.0);
            display_vertex_xy(x + offset, y);
            display_texpos_xy(0.5625, 1.0);
            display_vertex_xy(x + offset + scale_x, y);
            display_texpos_xy(0.5625, 0.75);
            display_vertex_xy(x + offset + scale_x, y + scale_y);
            display_texpos_xy(0.15625, 0.75);
            display_vertex_xy(x + offset, y + scale_y);
            display_end();

            // Dinglethorpe center position...
            x += scale_y;
            y = y + position * (scale_h - scale) + scale_y;
        } else {
            // Horizontal bar
            let mut offset = 0.28125 * scale;
            let scale_h = 0.4375 * scale;
            let scale_w = scale * w as f32;
            scale_x = 0.35 * scale;
            self.display_color(WHITE);
            display_start_fan();
            display_texpos_xy(0.78125, 0.0);
            display_vertex_xy(x + scale_x, y + scale_h + offset);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x + scale_x, y + offset);
            display_texpos_xy(1.0, w as f32);
            display_vertex_xy(x + scale_w - scale_x, y + offset);
            display_texpos_xy(0.78125, w as f32);
            display_vertex_xy(x + scale_w - scale_x, y + scale_h + offset);
            display_end();

            // Book ends...  Right
            offset = 0.09375 * scale;
            scale_x = 0.5 * scale;
            scale_y = 0.8125 * scale;
            display_start_fan();
            display_texpos_xy(0.15625, 0.75);
            display_vertex_xy(x - scale_x + scale_w, y + offset + scale_y);
            display_texpos_xy(0.5625, 0.75);
            display_vertex_xy(x - scale_x + scale_w, y + offset);
            display_texpos_xy(0.5625, 1.0);
            display_vertex_xy(x + scale_w, y + offset);
            display_texpos_xy(0.15625, 1.0);
            display_vertex_xy(x + scale_w, y + offset + scale_y);
            display_end();

            // Book ends...  Left
            display_start_fan();
            display_texpos_xy(0.15625, 1.0);
            display_vertex_xy(x, y + offset + scale_y);
            display_texpos_xy(0.5625, 1.0);
            display_vertex_xy(x, y + offset);
            display_texpos_xy(0.5625, 0.75);
            display_vertex_xy(x + scale_x, y + offset);
            display_texpos_xy(0.15625, 0.75);
            display_vertex_xy(x + scale_x, y + offset + scale_y);
            display_end();

            // Dinglethorpe center position...
            y += scale_x;
            x = x + position * (scale_w - scale) + scale_x;
        }

        // Draw the dinglethorpe...  Rotate as it moves
        // !!!BAD!!!
        // !!!BAD!!!  Do sin/cos look up
        // !!!BAD!!!
        scale_x = cos(position * 3.1415 * 4.0) * scale;
        scale_y = sin(position * 3.1415 * 4.0) * scale;

        display_start_fan();
        display_texpos_xy(0.03125, 0.03125);
        display_vertex_xy(x - scale_x, y - scale_y);
        display_texpos_xy(0.75, 0.03125);
        display_vertex_xy(x + scale_y, y - scale_x);
        display_texpos_xy(0.75, 0.71875);
        display_vertex_xy(x + scale_x, y + scale_y);
        display_texpos_xy(0.03125, 0.71875);
        display_vertex_xy(x - scale_y, y + scale_x);
        display_end();
    }

    /// This function draws a standard-style window.  The top left of the font area is given
    /// in x,y.  W is the number of fonts that can fit across.  H is the number of fonts that
    /// can fit downwards.  Scale of 10.0 is normal size.  Side_mask tells us which of the 4
    /// sides and 4 corners of the border to draw.  Also tells us which of the 4 fancy
    /// corner trims to draw, and also whether or not to draw the background.  Alpha blend
    /// should be turned on.  Shading should be off (flat).  Perspective and zbuffering
    /// should be off.  W and H should both be positive whole numbers...  Texturing should be
    /// on too.
    pub fn display_window(&self, mut x: f32, mut y: f32, w: f32, h: f32, mut scale: f32, side_mask: u16) {
        // Do some calculations...
        let scale_w = scale * w;
        let scale_h = scale * h;
        let half = scale * 0.5;

        // First draw the background...
        if side_mask & 240 != 0 {
            display_texture_off();
            self.display_color_alpha(BROWN);
            display_start_fan();
            display_vertex_xy(x - half, y - half);
            display_vertex_xy(x + scale_w + half, y - half);
            display_vertex_xy(x + scale_w + half, y + scale_h + half);
            display_vertex_xy(x - half, y + scale_h + half);
            display_end();
            display_texture_on();
        }
        self.display_color(WHITE);

        // Now draw the sides and corners...
        if side_mask & 61440 != 0 {
            display_pick_texture(self.display.texture_winside);
        }

        // Top side...
        if side_mask & 32768 != 0 {
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x, y - scale);
            display_texpos_xy(w, 0.0);
            display_vertex_xy(x + scale_w, y - scale);
            display_texpos_xy(w, 1.0);
            display_vertex_xy(x + scale_w, y);
            display_texpos_xy(0.0, 1.0);
            display_vertex_xy(x, y);
            display_end();
        }

        // Right side
        if side_mask & 16384 != 0 {
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x + scale_w + scale, y);
            display_texpos_xy(h, 0.0);
            display_vertex_xy(x + scale_w + scale, y + scale_h);
            display_texpos_xy(h, 1.0);
            display_vertex_xy(x + scale_w, y + scale_h);
            display_texpos_xy(0.0, 1.0);
            display_vertex_xy(x + scale_w, y);
            display_end();
        }

        // Bottom side
        if side_mask & 8192 != 0 {
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x + scale_w, y + scale_h + scale);
            display_texpos_xy(w, 0.0);
            display_vertex_xy(x, y + scale_h + scale);
            display_texpos_xy(w, 1.0);
            display_vertex_xy(x, y + scale_h);
            display_texpos_xy(0.0, 1.0);
            display_vertex_xy(x + scale_w, y + scale_h);
            display_end();
        }

        // Left side
        if side_mask & 4096 != 0 {
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x - scale, y + scale_h);
            display_texpos_xy(h, 0.0);
            display_vertex_xy(x - scale, y);
            display_texpos_xy(h, 1.0);
            display_vertex_xy(x, y);
            display_texpos_xy(0.0, 1.0);
            display_vertex_xy(x, y + scale_h);
            display_end();
        }

        // Now draw the corners...
        if side_mask & 3840 != 0 {
            display_pick_texture(self.display.texture_wincorn);
        }

        // Top left corner
        if side_mask & 2048 != 0 {
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x - scale, y - scale);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x, y - scale);
            display_texpos_xy(1.0, 1.0);
            display_vertex_xy(x, y);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x - scale, y);
            display_end();
        }

        // Top right corner
        if side_mask & 1024 != 0 {
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x + scale_w + scale, y - scale);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x + scale_w + scale, y);
            display_texpos_xy(1.0, 1.0);
            display_vertex_xy(x + scale_w, y);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x + scale_w, y - scale);
            display_end();
        }

        // Bottom right corner
        if side_mask & 512 != 0 {
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x + scale_w + scale, y + scale_h + scale);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x + scale_w, y + scale_h + scale);
            display_texpos_xy(1.0, 1.0);
            display_vertex_xy(x + scale_w, y + scale_h);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x + scale_w + scale, y + scale_h);
            display_end();
        }

        // Bottom left corner
        if side_mask & 256 != 0 {
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x - scale, y + scale_h + scale);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x - scale, y + scale_h);
            display_texpos_xy(1.0, 1.0);
            display_vertex_xy(x, y + scale_h);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x, y + scale_h + scale);
            display_end();
        }

        // Now draw the trim...
        if side_mask & 15 != 0 {
            display_pick_texture(self.display.texture_wintrim);
            scale *= 0.115;
        }

        // Top left corner
        if side_mask & 8 != 0 {
            x -= scale;
            y -= scale;
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x - half, y - half);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x + half, y - half);
            display_texpos_xy(1.0, 1.0);
            display_vertex_xy(x + half, y + half);
            display_texpos_xy(0.0, 1.0);
            display_vertex_xy(x - half, y + half);
            display_end();
            x += scale;
            y += scale;
        }

        // Top right corner
        if side_mask & 4 != 0 {
            x += scale;
            y -= scale;
            x += scale_w;
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x + half, y - half);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x + half, y + half);
            display_texpos_xy(1.0, 1.0);
            display_vertex_xy(x - half, y + half);
            display_texpos_xy(0.0, 1.0);
            display_vertex_xy(x - half, y - half);
            display_end();
            x -= scale_w;
            x -= scale;
            y += scale;
        }

        // Bottom right corner
        if side_mask & 2 != 0 {
            x += scale;
            y += scale;
            y += scale_h;
            x += scale_w;
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x + half, y + half);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x - half, y + half);
            display_texpos_xy(1.0, 1.0);
            display_vertex_xy(x - half, y - half);
            display_texpos_xy(0.0, 1.0);
            display_vertex_xy(x + half, y - half);
            display_end();
            x -= scale_w;
            y -= scale_h;
            x -= scale;
            y -= scale;
        }

        // Bottom left corner
        if side_mask & 1 != 0 {
            x -= scale;
            y += scale;
            y += scale_h;
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x - half, y + half);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x - half, y - half);
            display_texpos_xy(1.0, 1.0);
            display_vertex_xy(x + half, y - half);
            display_texpos_xy(0.0, 1.0);
            display_vertex_xy(x + half, y + half);
            display_end();
        }
    }

    /// Draws a little box for the mouse text with nice little edges...
    pub fn display_mouse_text_box(&self, tlx: f32, tly: f32, brx: f32, bry: f32, image_number: u32) {
        let xlx = tlx + self.script.script_window_scale * 0.5;
        let xrx = brx - self.script.script_window_scale * 0.5;

        display_pick_texture(image_number);
        display_start_fan();
        display_texpos_xy(0.000, 0.00);
        display_vertex_xy(tlx, tly);
        display_texpos_xy(0.025, 0.00);
        display_vertex_xy(xlx, tly);
        display_texpos_xy(0.025, 1.00);
        display_vertex_xy(xlx, bry);
        display_texpos_xy(0.000, 1.00);
        display_vertex_xy(tlx, bry);
        display_end();
        display_start_fan();
        display_texpos_xy(0.025, 0.00);
        display_vertex_xy(xlx, tly);
        display_texpos_xy(0.975, 0.00);
        display_vertex_xy(xrx, tly);
        display_texpos_xy(0.975, 1.00);
        display_vertex_xy(xrx, bry);
        display_texpos_xy(0.025, 1.00);
        display_vertex_xy(xlx, bry);
        display_end();
        display_start_fan();
        display_texpos_xy(0.975, 0.00);
        display_vertex_xy(xrx, tly);
        display_texpos_xy(1.000, 0.00);
        display_vertex_xy(brx, tly);
        display_texpos_xy(1.000, 1.00);
        display_vertex_xy(brx, bry);
        display_texpos_xy(0.975, 1.00);
        display_vertex_xy(xrx, bry);
        display_end();
    }

    pub fn display_marker(&self, color: Ptr, x: f32, y: f32, z: f32, scale: f32) {
        self.display_color(color);
        display_start_line();
        display_vertex_xyz(x - scale, y, z);
        display_vertex_xyz(x + scale, y, z);

        display_vertex_xyz(x, y - scale, z);
        display_vertex_xyz(x, y + scale, z);

        display_vertex_xyz(x, y, z - scale);
        display_vertex_xyz(x, y, z + scale);
        display_end();
    }

    pub fn display_crosshairs(&self, color: Ptr, x: f32, y: f32, scale: f32) {
        self.display_color(color);
        display_start_line();
        display_vertex_xyz(-scale, y, 0.0);
        display_vertex_xyz(scale, y, 0.0);

        display_vertex_xyz(x, -scale, 0.0);
        display_vertex_xyz(x, scale, 0.0);
        display_end();
    }

    pub fn display_riser_marker(&self, color: Ptr, x: f32, y: f32, z: f32, scale: f32) {
        self.display_color(color);
        display_start_line();
        display_vertex_xyz(x - scale, y, z);
        display_vertex_xyz(x + scale, y, z);

        display_vertex_xyz(x, y - scale, z);
        display_vertex_xyz(x, y + scale, z);

        display_vertex_xyz(x, y, 0.0);
        display_vertex_xyz(x, y, z);
        display_end();
    }

    pub fn display_2d_marker(&self, color: Ptr, x: f32, y: f32, scale: f32) {
        self.display_color(color);
        display_start_line();
        display_vertex_xyz(x - scale, y, 0.0);
        display_vertex_xyz(x + scale, y, 0.0);

        display_vertex_xyz(x, y - scale, 0.0);
        display_vertex_xyz(x, y + scale, 0.0);
        display_end();
    }

    pub fn display_solid_marker(&self, color: Ptr, x: f32, y: f32, z: f32, scale: f32) {
        self.display_color(color);
        display_start_fan();
        display_vertex_xyz(x, y, z - scale);
        display_vertex_xyz(x, y - scale, z);
        display_vertex_xyz(x + scale, y, z);
        display_vertex_xyz(x, y + scale, z);
        display_vertex_xyz(x - scale, y, z);
        display_vertex_xyz(x, y - scale, z);
        display_end();

        display_start_fan();
        display_vertex_xyz(x, y, z + scale);
        display_vertex_xyz(x, y - scale, z);
        display_vertex_xyz(x - scale, y, z);
        display_vertex_xyz(x, y + scale, z);
        display_vertex_xyz(x + scale, y, z);
        display_vertex_xyz(x, y - scale, z);
        display_end();
    }

    /// This function draws the specified kanji character at x,y on the screen.  Screen size
    /// is assumed to be 400x300.
    pub fn display_kanji(&self, kanji: u16, x: f32, y: f32, mut scale_x: f32, mut scale_y: f32) {
        scale_x *= 0.003921568627451;
        scale_y *= 0.003921568627451;

        // Do we have the kanji file?
        if self.display.kanji_data != NULL {
            // Make sure the desired character is valid...
            let mut num_kanji = self.mem[self.display.kanji_data] as u16;
            num_kanji <<= 8;
            num_kanji += self.mem[self.display.kanji_data + 1] as u16;
            if kanji < num_kanji {
                display_texture_off();
                let mut data = self.display.kanji_data + 2 + ((kanji as u32) << 2);
                let mut offset = self.mem[data] as u32;
                offset <<= 8;
                data += 1;
                offset += self.mem[data] as u32;
                offset <<= 8;
                data += 1;
                offset += self.mem[data] as u32;
                offset <<= 8;
                data += 1;
                offset += self.mem[data] as u32;
                data = self.display.kanji_data + offset;
                let num_vertex = self.mem[data] as u16;
                data += 1;
                let vertex_data = data;
                data += (num_vertex as u32) << 1;
                let num_triangle = self.mem[data] as u16;
                data += 1;

                for _i in 0..num_triangle {
                    display_start_fan();
                    let mut vertex = self.mem[data] as u16;
                    vertex <<= 1;
                    data += 1;
                    let mut vx = x + self.mem[vertex_data + vertex as u32] as f32 * scale_x;
                    vertex += 1;
                    let mut vy = y + self.mem[vertex_data + vertex as u32] as f32 * scale_y;
                    display_vertex_xy(vx, vy);

                    vertex = self.mem[data] as u16;
                    vertex <<= 1;
                    data += 1;
                    vx = x + self.mem[vertex_data + vertex as u32] as f32 * scale_x;
                    vertex += 1;
                    vy = y + self.mem[vertex_data + vertex as u32] as f32 * scale_y;
                    display_vertex_xy(vx, vy);

                    vertex = self.mem[data] as u16;
                    vertex <<= 1;
                    data += 1;
                    vx = x + self.mem[vertex_data + vertex as u32] as f32 * scale_x;
                    vertex += 1;
                    vy = y + self.mem[vertex_data + vertex as u32] as f32 * scale_y;
                    display_vertex_xy(vx, vy);
                    display_end();
                }

                display_texture_on();
            }
        }
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!  Should probably inline this in display_string...
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
    }

    /// This function draws the text of a book...  And the text...
    /// Offsets_xy is an array that controls how the page curves...
    pub fn display_book_page(
        &self,
        mut page_start: Ptr,
        mut x_start: f32,
        mut y_start: f32,
        offsets_xy: Ptr,
        scale: f32,
        mut num_columns: i32,
        num_rows: i32,
        draw_back_page: bool,
        mut page_number: u8,
    ) {
        // Figure out which texture to use for the paper...  Alternate every page
        page_number >>= 1; // Paper pages, not printed sides...
        self.display_color(WHITE);
        display_pick_texture(self.display.texture_paper[(page_number & 1) as usize]);

        // Draw the blank paper...
        let mut x = x_start;
        let mut y = y_start - scale; // Space for page edge...
        let vertical_size = (num_rows + 2) as f32 * scale;
        let mut y_down = y + vertical_size;
        num_columns += 2; // 2 additional columns for gutter and edge...
        let mut tx: f32 = 0.0;
        let ty = 0.9765625 / num_columns as f32;
        for current_column in 0..num_columns {
            let x_right = x + self.mem.f32(offsets_xy + ((current_column as u32) << 1) * 4) * scale;
            let y_right = y + self.mem.f32(offsets_xy + ((current_column as u32) << 1) * 4 + 4) * scale;
            let y_right_down = y_right + vertical_size;
            // Draw the paper...
            if x_right > x {
                if !draw_back_page {
                    display_start_fan();
                    display_texpos_xy(tx, 0.0);
                    display_vertex_xy(x, y);
                    display_texpos_xy(tx + ty, 0.0);
                    display_vertex_xy(x_right, y_right);
                    display_texpos_xy(tx + ty, 1.0);
                    display_vertex_xy(x_right, y_right_down);
                    display_texpos_xy(tx, 1.0);
                    display_vertex_xy(x, y_down);
                    display_end();
                }
            } else {
                if draw_back_page {
                    display_start_fan();
                    display_texpos_xy(tx + ty, 0.0);
                    display_vertex_xy(x_right, y_right);
                    display_texpos_xy(tx, 0.0);
                    display_vertex_xy(x, y);
                    display_texpos_xy(tx, 1.0);
                    display_vertex_xy(x, y_down);
                    display_texpos_xy(tx + ty, 1.0);
                    display_vertex_xy(x_right, y_right_down);
                    display_end();
                }
            }
            x = x_right;
            y = y_right;
            y_down = y_right_down;
            tx += ty;
        }
        num_columns -= 2;

        // Draw the text on the page...
        if page_start != NULL {
            display_pick_texture(self.display.texture_bookfnt);
            if draw_back_page {
                page_start = page_start + num_columns as u32 - 1;
            }
            x_start += self.mem.f32(offsets_xy) * scale; // Skip over the gutter...
            y_start += self.mem.f32(offsets_xy + 4) * scale;
            x = x_start;
            for current_column in 0..num_columns {
                y = y_start;
                let x_right = x + self.mem.f32(offsets_xy + ((current_column as u32) << 1) * 4 + 8) * scale;
                let mut y_right = y + self.mem.f32(offsets_xy + ((current_column as u32) << 1) * 4 + 12) * scale;
                y_start = y_right;
                if x_right > x {
                    if !draw_back_page {
                        // Normal page text...
                        let mut page = page_start + current_column as u32;
                        // Walk down the page vertically writing characters...
                        for _current_row in 0..num_rows {
                            y_down = y + scale;
                            let y_right_down = y_right + scale;
                            if self.mem[page] != b' ' {
                                display_book_font(self.mem[page], x, y, x_right, y_right, scale);
                            }
                            y = y_down;
                            y_right = y_right_down;
                            page += num_columns as u32;
                        }
                    }
                } else {
                    if draw_back_page {
                        // Text for next page...
                        let mut page = page_start - current_column as u32;
                        // Walk down the page vertically writing characters...
                        for _current_row in 0..num_rows {
                            y_down = y + scale;
                            let y_right_down = y_right + scale;
                            if self.mem[page] != b' ' {
                                display_book_font(self.mem[page], x_right, y_right, x, y, scale);
                            }
                            y = y_down;
                            y_right = y_right_down;
                            page += num_columns as u32;
                        }
                    }
                }
                x = x_right;
            }
        }
    }

    /// This function draws a mini list input box.  Options is a string of different choices
    /// for the user to pick from.  X and y are the top left coordinates.  10.0 scale is
    /// normal.  W is the number of characters that can fit in a box (width).  Expansion
    /// ranges from 0 to 255, with 255 being fully expanded, 0 being unhighlighted, 128 being
    /// highlighted.  H is the number of options.
    pub fn display_mini_list(&mut self, mut options: Ptr, x: f32, y: f32, w: u8, h: u8, scale: f32, value: u16) {
        let stack = self.mem.enter();
        let alpha_complex_uv = self.mem.alloca(4); // [u8; 4]

        // Decode the value argument...
        let current_choice = (value >> 8) as u8;
        let expansion = value as u8;

        // Draw the top level choice box...
        display_pick_texture(self.display.texture_winmini);
        let half = scale * 0.5;
        self.mem[alpha_complex_uv] = 255;
        self.mem[alpha_complex_uv + 1] = 255;
        self.mem[alpha_complex_uv + 2] = 255;
        let offset: f32;
        if expansion > 127 {
            // Solid blue box
            offset = 0.5;
            self.mem[alpha_complex_uv + 3] = 255;
        } else {
            // Transparent grey box
            offset = 0.0;
            self.mem[alpha_complex_uv + 3] = expansion + 64;
        }
        let mut scale_w = scale * w as f32;
        self.display_color_alpha(alpha_complex_uv);
        display_start_fan();
        display_texpos_xy(0.0, 0.0 + offset);
        display_vertex_xy(x, y);
        display_texpos_xy(1.0, 0.0 + offset);
        display_vertex_xy(x + scale_w, y);
        display_texpos_xy(1.0, 0.53125 + offset);
        display_vertex_xy(x + scale_w, y + scale);
        display_texpos_xy(0.0, 0.53125 + offset);
        display_vertex_xy(x, y + scale);
        display_end();
        let mut scale_h: f32;
        let mut scale_t: f32;

        // Now draw the expanded list, if the mini list is clicked...
        if expansion > 128 {
            self.mem[alpha_complex_uv] = 128;
            self.mem[alpha_complex_uv + 1] = 128;
            self.mem[alpha_complex_uv + 2] = 128;
            self.mem[alpha_complex_uv + 3] = 230;
            self.display_color_alpha(alpha_complex_uv);
            scale_t = ((expansion as i32 - 128) * h as i32) as f32 * 0.0078125;
            scale_h = scale_t * scale;

            // Top segment, with corners...
            display_start_fan();
            display_texpos_xy(0.0, 0.5);
            display_vertex_xy(x, y + scale);
            display_texpos_xy(1.0, 0.5);
            display_vertex_xy(x + scale_w, y + scale);
            display_texpos_xy(1.0, 0.765625);
            display_vertex_xy(x + scale_w, y + half + scale);
            display_texpos_xy(0.0, 0.765625);
            display_vertex_xy(x, y + half + scale);
            display_end();

            // Bottom segment, with corners...
            display_start_fan();
            display_texpos_xy(0.0, 0.765625);
            display_vertex_xy(x, y + scale + scale_h + half);
            display_texpos_xy(1.0, 0.765625);
            display_vertex_xy(x + scale_w, y + scale + scale_h + half);
            display_texpos_xy(1.0, 1.03125);
            display_vertex_xy(x + scale_w, y + half + scale + scale_h + half);
            display_texpos_xy(0.0, 1.03125);
            display_vertex_xy(x, y + half + scale + scale_h + half);
            display_end();

            // Mid segment...
            display_pick_texture(self.display.texture_winminy);
            display_start_fan();
            display_texpos_xy(0.0, 0.0);
            display_vertex_xy(x, y + half + scale);
            display_texpos_xy(1.0, 0.0);
            display_vertex_xy(x + scale_w, y + half + scale);
            display_texpos_xy(1.0, scale_t);
            display_vertex_xy(x + scale_w, y + scale + scale_h + half);
            display_texpos_xy(0.0, scale_t);
            display_vertex_xy(x, y + scale + scale_h + half);
            display_end();
        }

        // Now draw the text for the list
        display_pick_texture(self.display.texture_ascii);
        scale_h = scale;
        self.display_color(WHITE);
        scale_w = (expansion as i32 - 128) as f32 * 0.0078125;
        scale_t = scale * scale_w;
        scale_w *= half;
        for i in 0..h as i32 {
            let next_option = self.mem.strpbrk(options, ",");
            if next_option != NULL {
                self.mem[next_option] = 0;
            }
            if expansion > 128 {
                self.display_string(options, x + half, y + scale_h + scale_w, scale);
                scale_h += scale_t;
            }
            if i == current_choice as i32 {
                self.display_string(options, x + half, y, scale);
            }
            if next_option != NULL {
                self.mem[next_option] = b',';
            }
            options = next_option + 1;
        }
        self.mem.leave(stack);
    }

    /// This function draws a text input box.  Current_text is the text that has been input
    /// so far.  X and y are the top left coordinates.  10.0 scale is normal.  W is the
    /// number of characters that can fit in a box (width).  Current_position is the spot where
    /// the next letter goes (-1 for not typing).
    pub fn display_input(&mut self, current_text: Ptr, mut x: f32, y: f32, w: i8, scale: f32, current_position: i8) {
        // Draw the top level choice box...
        display_pick_texture(self.display.texture_wininput);
        self.display_color_alpha(WHITER);
        let scale_w = scale * w as f32;
        display_start_fan();
        display_texpos_xy(0.0, 0.0);
        display_vertex_xy(x, y);
        display_texpos_xy(1.0, 0.0);
        display_vertex_xy(x + scale_w, y);
        display_texpos_xy(1.0, 1.0625);
        display_vertex_xy(x + scale_w, y + scale);
        display_texpos_xy(0.0, 1.0625);
        display_vertex_xy(x, y + scale);
        display_end();

        // Then draw the text string...
        x += scale * 0.5;
        display_pick_texture(self.display.texture_ascii);
        self.display_color(WHITE);
        self.display_string(current_text, x, y, scale);

        // Then draw the cursor...
        if current_position >= 0 && current_position < w && self.engine.main_video_frame_skipped >> 3 & 1 != 0 {
            self.display_string("_", x + scale * current_position as f32, y, scale);
        }
    }

    /// This function draws an emacs text editor box, with text and cursor.
    /// Must be in DEVTOOL mode...
    pub fn display_emacs(
        &mut self,
        x: f32,
        y: f32,
        mut w: i32,
        mut h: i32,
        curx: u8,
        cury: u8,
        scrollx: u8,
        scrolly: u16,
        mut text: Ptr,
        mut scale: f32,
    ) {
        // Draw the background
        let xr = x + scale * w as f32;
        let mut yb = y + scale * h as f32;
        display_texture_off();
        self.display_color_alpha(DARK_GREEN);
        display_start_fan();
        display_vertex_xy(x, y);
        display_vertex_xy(xr, y);
        display_vertex_xy(xr, yb);
        display_vertex_xy(x, yb);
        display_end();
        display_texture_on();

        // Skip down several rows depending on the scrolly setting...  Make sure we don't run out of data...
        let mut line: i32 = 0;
        let mut read: i32 = 0;
        while line < scrolly as i32 && read < TEXT_SIZE {
            if self.mem[text + read as u32] == 0 {
                line += 1;
            }
            read += 1;
        }

        // Make sure file ends with a 0...
        self.mem[text + 131071] = 0;

        // Print out each line until we're done...
        scale *= 0.66666666;
        w += w >> 1;
        h += h >> 1;
        display_pick_texture(self.display.texture_ascii);
        self.display_color(LIGHT_GREEN);
        text += read as u32;
        line = 0;
        yb = y;
        while line < h && read < TEXT_SIZE {
            let mut length = self.mem.strlen(text);
            if length > scrollx as i32 {
                text += scrollx as u32;
                length -= scrollx as i32;
                if length > w {
                    // Cropped string
                    let letter = self.mem[text + w as u32];
                    self.mem[text + w as u32] = 0;
                    self.display_string(text, x, yb, scale);
                    self.mem[text + w as u32] = letter;
                } else {
                    // Full string
                    self.display_string(text, x, yb, scale);
                }
            }
            length += 1;
            read += length;
            text += length as u32;
            yb += scale;
            line += 1;
        }

        // Then draw the cursor...
        if (curx as i32) < w && (cury as i32) < h && self.engine.main_video_frame_skipped >> 3 & 1 != 0 {
            self.display_string("_", x + scale * curx as f32, y + scale * cury as f32, scale);
        }
    }

    /// This function removes all texture data from the video card
    pub fn display_unload_all_textures(&self) {
        log!("INFO:   Removing all textures from the graphics card...");
        for i in 0..self.datafile.sdf_num_files {
            let index = self.datafile.sdf_index + ((i as u32) << 4);

            let filetype = self.mem[index + 4];
            if filetype & 15 == SDF_FILE_IS_RGB {
                let data = self.sdf_index_get_data(index);
                if self.mem[data + 1] & TEXTURE_ON_CARD != 0 {
                    gl::delete_texture(self.mem.u32(data + 2));
                }
            }
        }
    }

    /// This function loads an RGB file onto the graphics card as a texture.  Index is the
    /// SDF index for the file.  Returns TRUE (good) or FALSE (bad).
    pub fn display_load_texture(&mut self, index: Ptr) -> bool {
        let stack = self.mem.enter();
        let filename = self.mem.alloca(9); // [u8; 9]

        // Make sure the file is the correct type...
        if self.mem[index + 4] != SDF_FILE_IS_RGB {
            self.mem.leave(stack);
            return false;
        }

        // Make sure the file isn't prefixed with a '+' sign...  Means don't load onto card...
        if self.mem[index + 8] == b'+' {
            self.mem.leave(stack);
            return false;
        }

        // Make sure the file isn't prefixed with a 'HITE'...  Means it's a special heightmap thing that doesn't get loaded onto card...
        if self.mem[index + 8] == b'H'
            && self.mem[index + 9] == b'I'
            && self.mem[index + 10] == b'T'
            && self.mem[index + 11] == b'E'
        {
            self.mem.leave(stack);
            return false;
        }

        // Log what we're doing...
        self.mem.copy(filename, index + 8, 8);
        self.mem[filename + 8] = 0;

        // Start reading the file...
        let mut data = self.sdf_index_get_data(index);
        let mut size_x = self.sdf_read_unsigned_short(data + 6) as i32;
        let mut size_y = self.sdf_read_unsigned_short(data + 8) as i32;
        data += 10;

        // Don't allow incorrect texture sizes...
        if size_x != 8
            && size_x != 16
            && size_x != 32
            && size_x != 64
            && size_x != 128
            && size_x != 256
            && size_x != 512
        {
            log!("ERROR:  Texture size X was bad (8, 16, 32, 64, 128, 256, 512)...  {}x{}", size_x, size_y);
            self.mem.leave(stack);
            return false;
        }
        if size_y != 8
            && size_y != 16
            && size_y != 32
            && size_y != 64
            && size_y != 128
            && size_y != 256
            && size_y != 512
        {
            log!("ERROR:  Texture size Y was bad (8, 16, 32, 64, 128, 256, 512)...  {}x{}", size_x, size_y);
            self.mem.leave(stack);
            return false;
        }

        // Start writing the data to a temporary location
        let mut file_is_shadow = self.mem[filename] == b'S'
            && self.mem[filename + 1] == b'H'
            && self.mem[filename + 2] == b'A'
            && self.mem[filename + 3] == b'D';
        file_is_shadow |= self.mem[filename] == b'M'
            && self.mem[filename + 1] == b'P'
            && self.mem[filename + 2] == b'S'
            && self.mem[filename + 3] == b'H'
            && self.mem[filename + 4] == b'A'
            && self.mem[filename + 5] == b'D';
        let mut file_is_light = self.mem[filename] == b'L'
            && self.mem[filename + 1] == b'I'
            && self.mem[filename + 2] == b'T'
            && self.mem[filename + 3] == b'E';
        file_is_light |= self.mem[filename] == b'M'
            && self.mem[filename + 1] == b'P'
            && self.mem[filename + 2] == b'L'
            && self.mem[filename + 3] == b'I'
            && self.mem[filename + 4] == b'T'
            && self.mem[filename + 5] == b'E';
        let mut file_is_mip = false;
        if self.display.mip_map_active != 0 {
            // User allows mip mapping...
            file_is_mip = (self.mem[filename] == b'M' && self.mem[filename + 1] == b'P')
                || ((self.mem[filename] == b'=' || self.mem[filename] == b'-')
                    && self.mem[filename + 1] == b'M'
                    && self.mem[filename + 2] == b'P');
        }
        let alpha_channel_used =
            self.mem[filename] == b'-' || self.mem[filename] == b'=' || file_is_shadow || file_is_light;
        let mut write = TEMP_TEXTURE_DATA;
        for _y in 0..size_y {
            for _x in 0..size_x {
                let red = self.mem[data];
                data += 1;
                let green = self.mem[data];
                data += 1;
                let blue = self.mem[data];
                data += 1;
                self.mem[write] = red;
                write += 1;
                self.mem[write] = green;
                write += 1;
                self.mem[write] = blue;
                write += 1;
                if alpha_channel_used {
                    self.mem[write] = 255;
                    write += 1;
                }
            }
        }

        // Go through and set alpha channel to 0 in places where it's color keyed...
        if alpha_channel_used {
            let red = self.mem[TEMP_TEXTURE_DATA];
            let green = self.mem[TEMP_TEXTURE_DATA + 1];
            let blue = self.mem[TEMP_TEXTURE_DATA + 2];
            data = TEMP_TEXTURE_DATA;

            // Turn off all texels that are close in value...
            for y in 0..size_y {
                for x in 0..size_x {
                    // Copy in the RGB values...
                    let mut variance: i16 = 0;
                    if self.mem[data] > red {
                        variance += self.mem[data] as i16 - red as i16;
                    } else {
                        variance += red as i16 - self.mem[data] as i16;
                    }
                    data += 1;
                    if self.mem[data] > green {
                        variance += self.mem[data] as i16 - green as i16;
                    } else {
                        variance += green as i16 - self.mem[data] as i16;
                    }
                    data += 1;
                    if self.mem[data] > blue {
                        variance += self.mem[data] as i16 - blue as i16;
                    } else {
                        variance += blue as i16 - self.mem[data] as i16;
                    }
                    data += 1;

                    // Write the new Alpha value...
                    if variance < ALPHA_TOLERANCE || file_is_shadow || file_is_light {
                        if file_is_light {
                            // Set the alpha equal to the highest channel value......
                            self.mem[data] = self.mem[data - 1];
                            if self.mem[data - 2] > self.mem[data] {
                                self.mem[data] = self.mem[data - 2];
                            }
                            if self.mem[data - 3] > self.mem[data] {
                                self.mem[data] = self.mem[data - 3];
                            }

                            // Multiply the color, so the highest channel is 255...
                            if self.mem[data] > 0 {
                                self.mem[data - 1] = (self.mem[data - 1] as i32 * 255 / self.mem[data] as i32) as u8;
                                self.mem[data - 2] = (self.mem[data - 2] as i32 * 255 / self.mem[data] as i32) as u8;
                                self.mem[data - 3] = (self.mem[data - 3] as i32 * 255 / self.mem[data] as i32) as u8;
                            }
                        } else if file_is_shadow {
                            // Set the alpha depending on darkness of rgb...
                            let mut color =
                                self.mem[data - 3] as i32 + self.mem[data - 2] as i32 + self.mem[data - 1] as i32;
                            color /= 3;
                            color = 250 - color;
                            if color < 0 {
                                color = 0;
                            }
                            self.mem[data] = color as u8;

                            // ...And set the color to black...
                            self.mem[data - 3] = 0;
                            self.mem[data - 2] = 0;
                            self.mem[data - 1] = 0;
                        } else {
                            // Set the color to black...
                            self.mem[data - 3] = 0;
                            self.mem[data - 2] = 0;
                            self.mem[data - 1] = 0;

                            // ...And the alpha to 0...
                            self.mem[data] = 0;

                            // A super alpha file has blurry alpha along the edges...
                            if self.mem[filename] == b'=' {
                                {
                                    if x + -1 >= 0 && y + -1 >= 0 && (x + -1) < size_x && (y + -1) < size_y {
                                        write = data + ((4294967295 + size_x as u32 * 4294967295) << 2);
                                        if self.mem[write] as i32 - ALPHA_BLUR / 2 > ALPHA_MIN {
                                            self.mem[write] -= (ALPHA_BLUR / 2) as u8;
                                        }
                                    }
                                }
                                {
                                    if x >= 0 && y + -1 >= 0 && x < size_x && (y + -1) < size_y {
                                        write = data + ((size_x as u32 * 4294967295) << 2);
                                        if self.mem[write] as i32 - ALPHA_BLUR > ALPHA_MIN {
                                            self.mem[write] -= ALPHA_BLUR as u8;
                                        }
                                    }
                                }
                                {
                                    if x + 1 >= 0 && y + -1 >= 0 && (x + 1) < size_x && (y + -1) < size_y {
                                        write = data + ((1 + size_x as u32 * 4294967295) << 2);
                                        if self.mem[write] as i32 - ALPHA_BLUR / 2 > ALPHA_MIN {
                                            self.mem[write] -= (ALPHA_BLUR / 2) as u8;
                                        }
                                    }
                                }

                                {
                                    if x + -1 >= 0 && y >= 0 && (x + -1) < size_x && y < size_y {
                                        write = data + ((4294967295 + size_x as u32 * 0) << 2);
                                        if self.mem[write] as i32 - ALPHA_BLUR > ALPHA_MIN {
                                            self.mem[write] -= ALPHA_BLUR as u8;
                                        }
                                    }
                                }
                                {
                                    if x + 1 >= 0 && y >= 0 && (x + 1) < size_x && y < size_y {
                                        write = data + ((1 + size_x as u32 * 0) << 2);
                                        if self.mem[write] as i32 - ALPHA_BLUR > ALPHA_MIN {
                                            self.mem[write] -= ALPHA_BLUR as u8;
                                        }
                                    }
                                }

                                {
                                    if x + -1 >= 0 && y + 1 >= 0 && (x + -1) < size_x && (y + 1) < size_y {
                                        write = data + ((4294967295 + (size_x as u32)) << 2);
                                        if self.mem[write] as i32 - ALPHA_BLUR / 2 > ALPHA_MIN {
                                            self.mem[write] -= (ALPHA_BLUR / 2) as u8;
                                        }
                                    }
                                }
                                {
                                    if x >= 0 && y + 1 >= 0 && x < size_x && (y + 1) < size_y {
                                        write = data + ((size_x as u32) << 2);
                                        if self.mem[write] as i32 - ALPHA_BLUR > ALPHA_MIN {
                                            self.mem[write] -= ALPHA_BLUR as u8;
                                        }
                                    }
                                }
                                {
                                    if x + 1 >= 0 && y + 1 >= 0 && (x + 1) < size_x && (y + 1) < size_y {
                                        write = data + ((1 + (size_x as u32)) << 2);
                                        if self.mem[write] as i32 - ALPHA_BLUR / 2 > ALPHA_MIN {
                                            self.mem[write] -= (ALPHA_BLUR / 2) as u8;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    data += 1;
                }
            }

            // Bleed edges on super alpha files...
            if self.mem[filename] == b'=' {
                data = TEMP_TEXTURE_DATA;

                // Look for blocks that are alpha 0...
                for y in 0..size_y {
                    for x in 0..size_x {
                        if self.mem[data + 3] == 0 {
                            // It's transparent...  Get the color from one of it's neighbors...
                            {
                                if x + -1 >= 0 && y >= 0 && (x + -1) < size_x && y < size_y {
                                    write = data + ((4294967295 + size_x as u32 * 0) << 2);
                                    if self.mem[write] > self.mem[data]
                                        && self.mem[write + 1] > self.mem[data + 1]
                                        && self.mem[write + 2] > self.mem[data + 2]
                                    {
                                        self.mem[data] = self.mem[write];
                                        self.mem[data + 1] = self.mem[write + 1];
                                        self.mem[data + 2] = self.mem[write + 2];
                                    }
                                }
                            }
                            {
                                if x + 1 >= 0 && y >= 0 && (x + 1) < size_x && y < size_y {
                                    write = data + ((1 + size_x as u32 * 0) << 2);
                                    if self.mem[write] > self.mem[data]
                                        && self.mem[write + 1] > self.mem[data + 1]
                                        && self.mem[write + 2] > self.mem[data + 2]
                                    {
                                        self.mem[data] = self.mem[write];
                                        self.mem[data + 1] = self.mem[write + 1];
                                        self.mem[data + 2] = self.mem[write + 2];
                                    }
                                }
                            }
                            {
                                if x >= 0 && y + -1 >= 0 && x < size_x && (y + -1) < size_y {
                                    write = data + ((size_x as u32 * 4294967295) << 2);
                                    if self.mem[write] > self.mem[data]
                                        && self.mem[write + 1] > self.mem[data + 1]
                                        && self.mem[write + 2] > self.mem[data + 2]
                                    {
                                        self.mem[data] = self.mem[write];
                                        self.mem[data + 1] = self.mem[write + 1];
                                        self.mem[data + 2] = self.mem[write + 2];
                                    }
                                }
                            }
                            {
                                if x >= 0 && y + 1 >= 0 && x < size_x && (y + 1) < size_y {
                                    write = data + ((size_x as u32) << 2);
                                    if self.mem[write] > self.mem[data]
                                        && self.mem[write + 1] > self.mem[data + 1]
                                        && self.mem[write + 2] > self.mem[data + 2]
                                    {
                                        self.mem[data] = self.mem[write];
                                        self.mem[data + 1] = self.mem[write + 1];
                                        self.mem[data + 2] = self.mem[write + 2];
                                    }
                                }
                            }
                        }
                        data += 4;
                    }
                }
            }
        }

        // Now load the texture onto the graphics card...  We do have a graphics card, right?
        data = self.sdf_index_get_data(index);
        if self.mem[data + 1] & TEXTURE_ON_CARD != 0 {
            gl::delete_texture(self.mem.u32(data + 2));
        }
        match self.mem[filename] {
            b'-' => {
                // The texture should be alpha blended to cut out color keys...
                self.sdf_write_unsigned_short(data, TEXTURE_ALPHA);
            }
            b'=' => {
                // The texture should be alpha blended to cut out color keys and to antialias...
                self.sdf_write_unsigned_short(data, TEXTURE_SUPER_ALPHA);
            }
            _ => {
                // The texture is a normal RGB texture...
                self.sdf_write_unsigned_short(data, TEXTURE_NO_ALPHA);
            }
        }
        self.mem.set_u32(data + 2, gl::gen_texture());
        gl::bind_texture(gl::TEXTURE_2D, self.mem.u32(data + 2));

        // changes for the skyboxing mode by MiR 2008 Block 1
        if self.skybox_texture(filename, self.mem.u32(data + 2)) {
        } else {
            // end of block 1
            // Fast and Ugly mode...
            if self.display.fast_and_ugly_active != 0 {
                file_is_mip = false;
                gl::tex_parameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST as i32);
                gl::tex_parameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST as i32);
            } else {
                gl::tex_parameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
                if file_is_mip {
                    gl::tex_parameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR_MIPMAP_LINEAR as i32);
                    // Best, but looks noisy (graphics card issue?)
                } else {
                    gl::tex_parameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR as i32);
                }
            }
            // changes for the skyboxing mode by MiR 2008 Block 1
        }
        // End of BLock 2 , no further changes down this way
        // !!!BAD!!!
        // !!!BAD!!!  Leave this code here, but don't use...  It's for the old tile based stuff...
        // !!!BAD!!!
        //    // Make mip mapped files not wrap...
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        if alpha_channel_used {
            if file_is_mip {
                let mut level: u16 = 0;
                while size_x >= 1 || size_y >= 1 {
                    // Add the image to the texture...
                    if (size_x as u32) <= self.display.max_texture_size
                        && (size_y as u32) <= self.display.max_texture_size
                    {
                        self.display_upload_texture(level as i32, 4, size_x, size_y);
                        level += 1;
                    }
                    size_x >>= 1;
                    size_y >>= 1;

                    // Fix for non-square images...
                    if size_x == 0 || size_y == 0 {
                        if size_x < size_y {
                            size_x += 1;
                        } else if size_y < size_x {
                            size_y += 1;
                        }
                    }

                    // Generate the mip map image...
                    for y in 0..size_y {
                        for x in 0..size_x {
                            // Rescale the image by half in each direction...  4 samples...
                            write = TEMP_TEXTURE_DATA + (((y as u32 * size_x as u32) << 2) + ((x as u32) << 1)) * 4;
                            let mut red = self.mem[write] >> 2;
                            let mut green = self.mem[write + 1] >> 2;
                            let mut blue = self.mem[write + 2] >> 2;
                            let mut alpha = self.mem[write + 3] >> 2;
                            write += 4;
                            red += self.mem[write] >> 2;
                            green += self.mem[write + 1] >> 2;
                            blue += self.mem[write + 2] >> 2;
                            alpha += self.mem[write + 3] >> 2;
                            write += size_x as u32 * 8;
                            red += self.mem[write] >> 2;
                            green += self.mem[write + 1] >> 2;
                            blue += self.mem[write + 2] >> 2;
                            alpha += self.mem[write + 3] >> 2;
                            write -= 4;
                            red += self.mem[write] >> 2;
                            green += self.mem[write + 1] >> 2;
                            blue += self.mem[write + 2] >> 2;
                            alpha += self.mem[write + 3] >> 2;

                            // Write the final color...
                            write = TEMP_TEXTURE_DATA + (y as u32 * size_x as u32 + x as u32) * 4;
                            self.mem[write] = red;
                            self.mem[write + 1] = green;
                            self.mem[write + 2] = blue;
                            self.mem[write + 3] = alpha;
                        }
                    }
                }
            } else {
                // Non-mipmapped texture...
                self.display_upload_texture(0, 4, size_x, size_y);
            }
        } else {
            if file_is_mip {
                let mut level: u16 = 0;
                while size_x >= 1 || size_y >= 1 {
                    // Add the image to the texture...
                    if (size_x as u32) <= self.display.max_texture_size
                        && (size_y as u32) <= self.display.max_texture_size
                    {
                        self.display_upload_texture(level as i32, 3, size_x, size_y);
                        // !!!BAD!!!
                        // !!!BAD!!! Mip map scaling test export...
                        // !!!BAD!!!
                        // !!!BAD!!!
                        // !!!BAD!!!
                        // !!!BAD!!!
                        level += 1;
                    }
                    size_x >>= 1;
                    size_y >>= 1;

                    // Fix for non-square images...
                    if size_x == 0 || size_y == 0 {
                        if size_x < size_y {
                            size_x += 1;
                        } else if size_y < size_x {
                            size_y += 1;
                        }
                    }

                    // Generate the mip map image...
                    for y in 0..size_y {
                        for x in 0..size_x {
                            // Rescale the image by half in each direction...  4 samples...
                            write = TEMP_TEXTURE_DATA + (((y as u32 * size_x as u32) << 2) + ((x as u32) << 1)) * 3;
                            let mut red = self.mem[write] >> 2;
                            let mut green = self.mem[write + 1] >> 2;
                            let mut blue = self.mem[write + 2] >> 2;
                            write += 3;
                            red += self.mem[write] >> 2;
                            green += self.mem[write + 1] >> 2;
                            blue += self.mem[write + 2] >> 2;
                            write += size_x as u32 * 6;
                            red += self.mem[write] >> 2;
                            green += self.mem[write + 1] >> 2;
                            blue += self.mem[write + 2] >> 2;
                            write -= 3;
                            red += self.mem[write] >> 2;
                            green += self.mem[write + 1] >> 2;
                            blue += self.mem[write + 2] >> 2;

                            // Write the final color...
                            write = TEMP_TEXTURE_DATA + (y as u32 * size_x as u32 + x as u32) * 3;
                            self.mem[write] = red;
                            self.mem[write + 1] = green;
                            self.mem[write + 2] = blue;
                        }
                    }
                }
            } else {
                // Non-mipmapped texture...
                self.display_upload_texture(0, 3, size_x, size_y);
            }
        }

        self.mem[data + 1] |= TEXTURE_ON_CARD;

        // Remember important textures that I hardcoded for windows and stuff...
        if self.mem.strcmp(filename, "=ASCII") == 0 {
            self.display.texture_ascii = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=ASCII") == 0 {
            let index = self.sdf_find_index_by_data(data);
            self.display.texture_ascii_ptr = if index != 65535 { index as u32 + 1 } else { 0 };
        }
        if self.mem.strcmp(filename, "=BOOKFNT") == 0 {
            self.display.texture_bookfnt = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=PAPER0") == 0 {
            self.display.texture_paper[0] = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=PAPER1") == 0 {
            self.display.texture_paper[1] = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "WINALT") == 0 {
            self.display.texture_winalt = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=WINSIDE") == 0 {
            self.display.texture_winside = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=WINCORN") == 0 {
            self.display.texture_wincorn = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=WINTRIM") == 0 {
            self.display.texture_wintrim = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "WINMINI") == 0 {
            self.display.texture_winmini = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "WINMINY") == 0 {
            self.display.texture_winminy = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=WINSLID") == 0 {
            self.display.texture_winslid = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "WININPUT") == 0 {
            self.display.texture_wininput = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "DWHITE") == 0 {
            self.display.texture_petrify = self.mem.u32(data + 2);
        }

        if self.mem.strcmp(filename, "=ARMOR") == 0 {
            self.display.texture_armor = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=ARMORST") == 0 {
            self.display.texture_armorst = self.mem.u32(data + 2);
        }

        if self.mem.strcmp(filename, "=AMSTAIR") == 0 {
            self.display.texture_automap_stair = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=AMTOWN") == 0 {
            self.display.texture_automap_town = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=AMBOSS") == 0 {
            self.display.texture_automap_boss = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=AMVIRTU") == 0 {
            self.display.texture_automap_virtue = self.mem.u32(data + 2);
        }

        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        if self.mem.strcmp(filename, "MPSAMP00") == 0 {
            self.display.texture_bad_mpsamp00 = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "MPSAMP01") == 0 {
            self.display.texture_bad_mpsamp01 = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "MPFENCE") == 0 {
            self.display.texture_bad_mpfence = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "MPPAVE") == 0 {
            self.display.texture_bad_mppave = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "=MPDECAL") == 0 {
            self.display.texture_bad_mpdecal = self.mem.u32(data + 2);
        }

        if self.mem.strcmp(filename, "MPHSBT00") == 0 {
            self.display.texture_bad_mphsbt00 = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "MPHSMD00") == 0 {
            self.display.texture_bad_mphsmd00 = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "MPHSTP00") == 0 {
            self.display.texture_bad_mphstp00 = self.mem.u32(data + 2);
        }
        if self.mem.strcmp(filename, "MPFLOR00") == 0 {
            self.display.texture_bad_mpflor00 = self.mem.u32(data + 2);
        }
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        self.mem.leave(stack);
        true
    }

    /// This function loads all of the textures in the datafile onto the graphics card.
    pub fn display_load_all_textures(&mut self) {
        // Go through each file and try to load it...
        log!("INFO:   Trying to load all textures into graphics memory...");
        for i in 0..self.datafile.sdf_num_files {
            let index = self.datafile.sdf_index + ((i as u32) << 4);

            self.display_load_texture(index);
        }
        self.setup_shadow();
    }

    pub fn display_handle_resize(&mut self, w: i32, h: i32) {
        self.display.screen_x = w;
        self.display.screen_y = h;
        self.display.virtual_y = 300.0;
        self.display.virtual_x = self.display.screen_x as f32 * self.display.virtual_y / self.display.screen_y as f32;
        display_viewport(0, 0, self.display.screen_x, self.display.screen_y);

        // Recalculate projection matrix
        gl::matrix_mode(gl::PROJECTION);
        gl::load_identity();
        self.display.screen_frustum_x = self.display.virtual_x / 1000.0;
        self.display.screen_frustum_y = self.display.virtual_y / 1000.0;
        gl::frustum(
            -(self.display.screen_frustum_x as f64),
            self.display.screen_frustum_x as f64,
            -(self.display.screen_frustum_y as f64),
            self.display.screen_frustum_y as f64,
            ZNEAR as f64,
            MAX_TERRAIN_DISTANCE as f64,
        );

        // Recalculate window camera matrix
        gl::matrix_mode(gl::MODELVIEW);
        gl::load_identity();
        gl::scalef(1.0, -1.0, 1.0);
        gl::translatef(-2.0 * self.display.screen_frustum_x, -2.0 * self.display.screen_frustum_y, -2.0 * ZNEAR);
        gl::scalef(0.004, 0.004, 1.0);
        self.gl_get_matrix(gl::MODELVIEW_MATRIX, WINDOW_CAMERA_MATRIX);
    }

    /// Sets up the matrices and GL state for a freshly opened window...
    pub fn display_setup_state(&mut self) {
        // Setup the fades...
        for i in 0..CIRCLE_TOTAL_POINTS {
            self.mem.set_f32(CIRCLE_XYZ + i as u32 * 12 + 8, 0.0);
        }
        self.mem.set_f32(CIRCLE_XYZ, 0.0);
        self.mem.set_f32(CIRCLE_XYZ + 4, 0.0);
        self.mem.set_f32(CIRCLE_XYZ + 12, self.display.virtual_x);
        self.mem.set_f32(CIRCLE_XYZ + 12 + 4, 0.0);
        self.mem.set_f32(CIRCLE_XYZ + 24, self.display.virtual_x);
        self.mem.set_f32(CIRCLE_XYZ + 24 + 4, self.display.virtual_y);
        self.mem.set_f32(CIRCLE_XYZ + 36, 0.0);
        self.mem.set_f32(CIRCLE_XYZ + 36 + 4, self.display.virtual_y);

        // Clear the buffers
        self.display_clear_buffers();
        self.display_swap();

        // Make sure the graphics library doesn't try to do its own lighting...
        gl::disable(gl::LIGHTING);

        // Setup our camera's field of view...
        gl::matrix_mode(gl::PROJECTION);
        gl::load_identity();
        self.display.screen_frustum_x = self.display.virtual_x / 1000.0;
        self.display.screen_frustum_y = self.display.virtual_y / 1000.0;
        gl::frustum(
            -(self.display.screen_frustum_x as f64),
            self.display.screen_frustum_x as f64,
            -(self.display.screen_frustum_y as f64),
            self.display.screen_frustum_y as f64,
            ZNEAR as f64,
            MAX_TERRAIN_DISTANCE as f64,
        );

        // Setup the texture matrix...
        gl::matrix_mode(gl::TEXTURE);
        gl::load_identity();

        // Setup our initial camera matrix
        // This fixes rotation so it makes sense...  x,y checkerboard...  z height off ground
        // It also scoots the camera back a tad, so the near clipping plane is where it should be...
        gl::matrix_mode(gl::MODELVIEW);
        gl::load_identity();
        self.gl_get_matrix(gl::MODELVIEW_MATRIX, ROTATE_CAMERA_MATRIX);
        gl::translatef(0.0, 0.0, -(ZNEAR + 1.0));
        gl::rotatef(90.0, 1.0, 0.0, 0.0);
        gl::rotatef(180.0, 0.0, 1.0, 0.0);
        gl::scalef(-1.0, 1.0, 1.0);
        self.gl_get_matrix(gl::MODELVIEW_MATRIX, INITIAL_CAMERA_MATRIX);

        // Setup the window matrix...  Don't worry about projection...  Just turn off z...
        // Top left corner is 0, 0...  Bottom right is 400, 300...
        gl::load_identity();
        gl::scalef(1.0, -1.0, 1.0);
        gl::translatef(-2.0 * self.display.screen_frustum_x, -2.0 * self.display.screen_frustum_y, -2.0 * ZNEAR);
        gl::scalef(0.004, 0.004, 1.0);
        self.gl_get_matrix(gl::MODELVIEW_MATRIX, WINDOW_CAMERA_MATRIX);
        log!("INFO:   ------------------------------------------");

        // Setup the paperdoll stuff...  Draw or don't draw texture elements based on alpha value...  Used for unsorted transparency (trees)...
        display_paperdoll_func(1);
    }

    /// Draws some stuff onscreen so the player doesn't get too impatient waiting for it
    /// to start...  Amount_done ranges from 0.0 (0%) to 1.0 (100%)
    pub fn display_loadin(&mut self, mut amount_done: f32) {
        display_blend_off();
        display_shade_off();
        display_zbuffer_off();
        display_cull_on();
        self.display_clear_buffers();
        self.gl_load_matrix(WINDOW_CAMERA_MATRIX);
        let x_add: f32 = 15.0;
        let mut x = (self.display.virtual_x - x_add * 7.0) * 0.5;
        for i in 0..7u16 {
            self.display_color(GREY);
            self.display_kanji(i, x - 2.5, 135.0, 30.0, 30.0);
            self.display_color(WHITE);
            self.display_kanji(i, x, 137.5, 25.0, 25.0);
            x += x_add;
        }
        // Draw the amount done bar...
        display_texture_off();
        if amount_done < 0.0 {
            amount_done = 0.0;
        }
        if amount_done > 1.0 {
            amount_done = 1.0;
        }
        amount_done *= self.display.virtual_x - 200.0;
        self.display_color(GREY);
        display_start_fan();
        display_vertex_xy(100.0 - 2.5, 250.0 - 2.5);
        display_vertex_xy(self.display.virtual_x - 100.0 + 2.5, 250.0 - 2.5);
        display_vertex_xy(self.display.virtual_x - 100.0 + 2.5, 275.0 + 2.5);
        display_vertex_xy(100.0 - 2.5, 275.0 + 2.5);
        display_end();
        self.display_color(WHITE);
        display_start_fan();
        display_vertex_xy(100.0, 250.0);
        display_vertex_xy(100.0 + amount_done, 250.0);
        display_vertex_xy(100.0 + amount_done, 275.0);
        display_vertex_xy(100.0, 275.0);
        display_end();
        self.display_swap();
        display_texture_on();
    }

    /// This function begins a new fade
    pub fn display_start_fade(&mut self, type_: u8, direction: i8, x: f32, y: f32, color: Ptr) {
        if type_ != FADE_TYPE_WARNING
            || self.display.fade_type == FADE_TYPE_NONE
            || self.display.fade_type == FADE_TYPE_WARNING
        {
            self.display.fade_type = type_;
            self.display.fade_x = x;
            self.display.fade_y = y;
            self.display.fade_direction = direction;
            self.mem[FADE_COLOR] = self.mem[color];
            self.mem[FADE_COLOR + 1] = self.mem[color + 1];
            self.mem[FADE_COLOR + 2] = self.mem[color + 2];
            self.mem[FADE_COLOR + 3] = 255;
            self.display.fade_time = 0;
            if direction < 0 {
                self.display.fade_time = 255;
            }
        }
    }

    /// This function draws the fade out effect on screen...
    pub fn display_fade(&mut self) {
        if self.display.fade_type != FADE_TYPE_NONE {
            // Change the time
            self.display.fade_time += self.display.fade_direction as i16 * self.engine.main_frame_skip as i16;
            self.display.fade_time = self.display.fade_time.max(0).min(255);

            if self.display.fade_type == FADE_TYPE_CIRCLE {
                // Generate the points...
                let scale_outer = 1.00 * (255 - self.display.fade_time as i32) as f32;
                for i in 0..CIRCLE_POINTS + 1 {
                    // !!!BAD!!!
                    // !!!BAD!!! Sin Cos lookup...
                    // !!!BAD!!!
                    self.mem.set_f32(
                        CIRCLE_XYZ + i as u32 * 12 + 48,
                        scale_outer * f64::sin(i as f64 * (6.2831858 / CIRCLE_POINTS as f64)) as f32
                            + self.display.fade_x,
                    );
                    self.mem.set_f32(
                        CIRCLE_XYZ + i as u32 * 12 + 48 + 4,
                        scale_outer * -f64::cos(i as f64 * (6.2831858 / CIRCLE_POINTS as f64)) as f32
                            + self.display.fade_y,
                    );
                }

                // Draw the main circle
                self.display_color(FADE_COLOR);
                display_shade_off();
                {
                    display_start_fan();
                    self.display_vertex(CIRCLE_XYZ + 12);
                    self.display_vertex(CIRCLE_XYZ + 24);
                    for i in 0..CIRCLE_QUARTER as i32 + 1 {
                        self.display_vertex(CIRCLE_XYZ + (4 + (CIRCLE_QUARTER - i as u32)) * 12);
                    }
                    display_end();
                }
                {
                    display_start_fan();
                    self.display_vertex(CIRCLE_XYZ + 24);
                    self.display_vertex(CIRCLE_XYZ + 36);
                    for i in 0..CIRCLE_QUARTER as i32 + 1 {
                        self.display_vertex(CIRCLE_XYZ + (4 + CIRCLE_QUARTER + (CIRCLE_QUARTER - i as u32)) * 12);
                    }
                    display_end();
                }
                {
                    display_start_fan();
                    self.display_vertex(CIRCLE_XYZ + 36);
                    self.display_vertex(CIRCLE_XYZ);
                    for i in 0..CIRCLE_QUARTER as i32 + 1 {
                        self.display_vertex(CIRCLE_XYZ + (4 + 2 * CIRCLE_QUARTER + (CIRCLE_QUARTER - i as u32)) * 12);
                    }
                    display_end();
                }
                {
                    display_start_fan();
                    self.display_vertex(CIRCLE_XYZ);
                    self.display_vertex(CIRCLE_XYZ + 12);
                    for i in 0..CIRCLE_QUARTER as i32 + 1 {
                        self.display_vertex(CIRCLE_XYZ + (4 + 3 * CIRCLE_QUARTER + (CIRCLE_QUARTER - i as u32)) * 12);
                    }
                    display_end();
                }
            }
            if self.display.fade_type == FADE_TYPE_WARNING {
                // Generate the points...
                self.mem.set_f32(CIRCLE_XYZ + 48, WARNING_SIZE);
                self.mem.set_f32(CIRCLE_XYZ + 48 + 4, WARNING_SIZE);
                self.mem.set_f32(CIRCLE_XYZ + 60, self.display.virtual_x - WARNING_SIZE);
                self.mem.set_f32(CIRCLE_XYZ + 60 + 4, WARNING_SIZE);
                self.mem.set_f32(CIRCLE_XYZ + 72, self.display.virtual_x - WARNING_SIZE);
                self.mem.set_f32(CIRCLE_XYZ + 72 + 4, self.display.virtual_y - WARNING_SIZE);
                self.mem.set_f32(CIRCLE_XYZ + 84, WARNING_SIZE);
                self.mem.set_f32(CIRCLE_XYZ + 84 + 4, self.display.virtual_y - WARNING_SIZE);

                // Draw the effect
                if self.display.fade_time > 30 {
                    self.display.fade_direction = FADE_IN;
                    self.display.fade_time = 30;
                }
                display_blend_trans();
                {
                    display_start_fan();
                    self.mem[FADE_COLOR + 3] = (self.display.fade_time as u8) << 2;
                    self.display_color_alpha(FADE_COLOR);
                    self.display_vertex(CIRCLE_XYZ);
                    self.display_vertex(CIRCLE_XYZ + 12);
                    self.mem[FADE_COLOR + 3] = 0;
                    self.display_color_alpha(FADE_COLOR);
                    self.display_vertex(CIRCLE_XYZ + 60);
                    self.display_vertex(CIRCLE_XYZ + 48);
                    display_end();
                }
                {
                    display_start_fan();
                    self.mem[FADE_COLOR + 3] = (self.display.fade_time as u8) << 2;
                    self.display_color_alpha(FADE_COLOR);
                    self.display_vertex(CIRCLE_XYZ + 12);
                    self.display_vertex(CIRCLE_XYZ + 24);
                    self.mem[FADE_COLOR + 3] = 0;
                    self.display_color_alpha(FADE_COLOR);
                    self.display_vertex(CIRCLE_XYZ + 72);
                    self.display_vertex(CIRCLE_XYZ + 60);
                    display_end();
                }
                {
                    display_start_fan();
                    self.mem[FADE_COLOR + 3] = (self.display.fade_time as u8) << 2;
                    self.display_color_alpha(FADE_COLOR);
                    self.display_vertex(CIRCLE_XYZ + 24);
                    self.display_vertex(CIRCLE_XYZ + 36);
                    self.mem[FADE_COLOR + 3] = 0;
                    self.display_color_alpha(FADE_COLOR);
                    self.display_vertex(CIRCLE_XYZ + 84);
                    self.display_vertex(CIRCLE_XYZ + 72);
                    display_end();
                }
                {
                    display_start_fan();
                    self.mem[FADE_COLOR + 3] = (self.display.fade_time as u8) << 2;
                    self.display_color_alpha(FADE_COLOR);
                    self.display_vertex(CIRCLE_XYZ + 36);
                    self.display_vertex(CIRCLE_XYZ);
                    self.mem[FADE_COLOR + 3] = 0;
                    self.display_color_alpha(FADE_COLOR);
                    self.display_vertex(CIRCLE_XYZ + 48);
                    self.display_vertex(CIRCLE_XYZ + 84);
                    display_end();
                }
            }
            if self.display.fade_type == FADE_TYPE_FULL {
                // Draw the effect
                display_blend_trans();
                display_start_fan();
                self.mem[FADE_COLOR + 3] = self.display.fade_time as u8;
                self.display_color_alpha(FADE_COLOR);
                self.display_vertex(CIRCLE_XYZ);
                self.display_vertex(CIRCLE_XYZ + 12);
                self.display_vertex(CIRCLE_XYZ + 24);
                self.display_vertex(CIRCLE_XYZ + 36);
                display_end();
            }

            if self.display.fade_time == 255 {
                self.display.fade_direction = -self.display.fade_direction;
            }
            if self.display.fade_time == 0 {
                self.display.fade_type = FADE_TYPE_NONE;
            }
        }
    }

    /// This function generates the camera's xyz position, based on its rotation...
    pub fn display_camera_position(&mut self, mut times_to_slog: u16, slog_weight: f32, slog_z_weight: f32) {
        let stack = self.mem.enter();
        let offset_xyz = self.mem.alloca(12); // [f32; 3]
        let mut target_temp_xyz: [f32; 3] = [0.0; 3];

        // Track local player characters...  Centrid of local players is the camera target...
        target_temp_xyz[X] = 0.0;
        target_temp_xyz[Y] = 0.0;
        target_temp_xyz[Z] = 0.0;
        let mut num_local_player: u16 = 0;
        for i in 0..MAX_LOCAL_PLAYER as u16 {
            // Is this player active?
            if self.input.player_device_type[i as usize] != 0 {
                // Find this player's character
                let character = self.mem.u16(LOCAL_PLAYER_CHARACTER + i as u32 * 2);
                if character < MAX_CHARACTER && self.object.main_character_on[character as usize] != 0 {
                    target_temp_xyz[X] += self.mem.f32(character_ptr(character as u32));
                    target_temp_xyz[Y] += self.mem.f32(character_ptr(character as u32) + 4);
                    target_temp_xyz[Z] += self.mem.f32(character_ptr(character as u32) + 8) + 4.0; // Plus 4 so we center more on character faces...
                    num_local_player += 1;
                }
            }
        }
        if num_local_player > 0 {
            target_temp_xyz[X] /= num_local_player as f32;
            target_temp_xyz[Y] /= num_local_player as f32;
            target_temp_xyz[Z] /= num_local_player as f32;
        } else {
            target_temp_xyz[X] = self.mem.f32(TARGET_XYZ);
            target_temp_xyz[Y] = self.mem.f32(TARGET_XYZ + 4);
            target_temp_xyz[Z] = self.mem.f32(TARGET_XYZ + 8);
        }

        let mut centrid_distance: f32 = 0.0;
        if num_local_player > 1 {
            // Do auto zoom out if more than one player...
            for i in 0..MAX_LOCAL_PLAYER as u16 {
                // Is this player active?
                if self.input.player_device_type[i as usize] != 0 {
                    // Find this player's character
                    let character = self.mem.u16(LOCAL_PLAYER_CHARACTER + i as u32 * 2);
                    if character < MAX_CHARACTER && self.object.main_character_on[character as usize] != 0 {
                        self.mem
                            .set_f32(offset_xyz, target_temp_xyz[X] - self.mem.f32(character_ptr(character as u32)));
                        self.mem.set_f32(
                            offset_xyz + 4,
                            target_temp_xyz[Y] - self.mem.f32(character_ptr(character as u32) + 4),
                        );
                        self.mem.set_f32(offset_xyz + 8, 0.0);
                        centrid_distance += self.vector_length(offset_xyz);
                    }
                }
            }
            centrid_distance /= num_local_player as f32;
            centrid_distance += (num_local_player as i32 - 1) as f32 * 3.0;
        }

        // Do auto zoom out if any player is mounted...
        let mut found = false;
        for i in 0..MAX_LOCAL_PLAYER as u16 {
            // Is this player active?
            if self.input.player_device_type[i as usize] != 0 {
                // Find this player's character
                let character = self.mem.u16(LOCAL_PLAYER_CHARACTER + i as u32 * 2);
                if character < MAX_CHARACTER && self.object.main_character_on[character as usize] != 0 {
                    let mount = self.mem.u16(character_ptr(character as u32) + 164);
                    if mount < MAX_CHARACTER {
                        found = true;
                    }
                }
            }
        }
        if found {
            centrid_distance += 20.0;
        }

        // Slog the target so it's more squishy...
        let inverse_weight = 1.0 - slog_weight;
        let inverse_z_weight = 1.0 - slog_z_weight;
        times_to_slog += 1;
        for _i in 0..times_to_slog {
            self.mem.set_f32(TARGET_XYZ, self.mem.f32(TARGET_XYZ) * slog_weight + target_temp_xyz[X] * inverse_weight);
            self.mem.set_f32(
                TARGET_XYZ + 4,
                self.mem.f32(TARGET_XYZ + 4) * slog_weight + target_temp_xyz[Y] * inverse_weight,
            );
            self.mem.set_f32(
                TARGET_XYZ + 8,
                self.mem.f32(TARGET_XYZ + 8) * slog_z_weight + target_temp_xyz[Z] * inverse_z_weight,
            );

            self.display.camera_distance = self.display.camera_distance * 0.90
                + self.display.camera_to_distance * 0.05
                + (self.display.camera_distance + centrid_distance) * 0.05;
            self.display.camera_to_distance = self.display.camera_to_distance * 0.99 + 35.0 * 0.01; // Gradually return camera to default zoom...

            self.mem.set_u16(
                CAMERA_ROTATION_XY,
                self.mem.u16(CAMERA_ROTATION_XY) + (self.display.camera_rotation_add_xy[X] >> 4) as u16,
            );
            self.display.camera_rotation_add_xy[X] -= self.display.camera_rotation_add_xy[X] >> 4;
            self.mem.set_u16(
                CAMERA_ROTATION_XY + 2,
                self.mem.u16(CAMERA_ROTATION_XY + 2) + (self.display.camera_rotation_add_xy[Y] >> 4) as u16,
            );
            self.display.camera_rotation_add_xy[Y] -= self.display.camera_rotation_add_xy[Y] >> 4;
        }

        // Limit camera rotation
        if (self.mem.u16(CAMERA_ROTATION_XY + 2) as i16) < MIN_CAMERA_Y as i16 {
            self.mem.set_u16(CAMERA_ROTATION_XY + 2, MIN_CAMERA_Y);
        }
        if self.mem.u16(CAMERA_ROTATION_XY + 2) > MAX_CAMERA_Y {
            self.mem.set_u16(CAMERA_ROTATION_XY + 2, MAX_CAMERA_Y);
        }

        // Do screen shake effect...
        if self.display.screen_shake_timer > 0 {
            self.mem.set_f32(
                offset_xyz,
                (self.mem[self.random.random_table
                    + ((self.display.screen_shake_timer as i32 >> 2) as u32 & self.random.and_random as u32)]
                    as i32
                    - 128) as f32
                    * self.display.screen_shake_amount,
            );
            self.mem.set_f32(
                offset_xyz + 4,
                (self.mem[self.random.random_table
                    + (((self.display.screen_shake_timer as i32 >> 2) as u32 + 1) & self.random.and_random as u32)]
                    as i32
                    - 128) as f32
                    * self.display.screen_shake_amount,
            );
            self.mem.set_f32(
                offset_xyz + 8,
                (self.mem[self.random.random_table
                    + (((self.display.screen_shake_timer as i32 >> 2) as u32 + 2) & self.random.and_random as u32)]
                    as i32
                    - 128) as f32
                    * self.display.screen_shake_amount,
            );
            let shake_modifier = sin((self.display.screen_shake_timer as i32 & 3) as f32 * 0.7854);
            self.mem.set_f32(offset_xyz, self.mem.f32(offset_xyz) * shake_modifier);
            self.mem.set_f32(offset_xyz + 4, self.mem.f32(offset_xyz + 4) * shake_modifier);
            self.mem.set_f32(offset_xyz + 8, self.mem.f32(offset_xyz + 8) * shake_modifier);

            self.mem.set_f32(TARGET_XYZ, self.mem.f32(TARGET_XYZ) + self.mem.f32(offset_xyz));
            self.mem.set_f32(TARGET_XYZ + 4, self.mem.f32(TARGET_XYZ + 4) + self.mem.f32(offset_xyz + 4));
            self.mem.set_f32(TARGET_XYZ + 8, self.mem.f32(TARGET_XYZ + 8) + self.mem.f32(offset_xyz + 8));

            self.display.screen_shake_timer -= self.engine.main_frame_skip as i16;
        }
        let mut angle_xy: [f32; 2] = [0.0; 2];

        // !!!BAD!!!
        // !!!BAD!!!  Use look up table...
        // !!!BAD!!!
        angle_xy[X] = (self.mem.u16(CAMERA_ROTATION_XY) as i32 * 2) as f32 * PI / 65536.0;
        angle_xy[Y] = (self.mem.u16(CAMERA_ROTATION_XY + 2) as i32 * 2) as f32 * PI / 65536.0;
        self.mem.set_f32(CAMERA_XYZ, sin(angle_xy[X]));
        self.mem.set_f32(CAMERA_XYZ + 4, cos(angle_xy[X]));

        self.mem.set_f32(CAMERA_XYZ + 8, cos(angle_xy[Y]));
        self.mem.set_f32(CAMERA_XYZ, self.mem.f32(CAMERA_XYZ) * self.mem.f32(CAMERA_XYZ + 8));
        self.mem.set_f32(CAMERA_XYZ + 4, self.mem.f32(CAMERA_XYZ + 4) * self.mem.f32(CAMERA_XYZ + 8));
        self.mem.set_f32(CAMERA_XYZ + 8, sin(angle_xy[Y]));

        self.mem.set_f32(CAMERA_XYZ, self.mem.f32(CAMERA_XYZ) * self.display.camera_distance);
        self.mem.set_f32(CAMERA_XYZ + 4, self.mem.f32(CAMERA_XYZ + 4) * self.display.camera_distance);
        self.mem.set_f32(CAMERA_XYZ + 8, self.mem.f32(CAMERA_XYZ + 8) * self.display.camera_distance);

        self.mem.set_f32(CAMERA_XYZ, self.mem.f32(CAMERA_XYZ) + self.mem.f32(TARGET_XYZ));
        self.mem.set_f32(CAMERA_XYZ + 4, self.mem.f32(CAMERA_XYZ + 4) + self.mem.f32(TARGET_XYZ + 4));
        self.mem.set_f32(CAMERA_XYZ + 8, self.mem.f32(CAMERA_XYZ + 8) + self.mem.f32(TARGET_XYZ + 8));
        self.mem.leave(stack);
    }

    pub fn display_look_at(&mut self, lilcam_xyz: Ptr, liltarg_xyz: Ptr) {
        // Front
        self.gl_load_matrix(INITIAL_CAMERA_MATRIX);
        let mut x = self.mem.f32(lilcam_xyz) - self.mem.f32(liltarg_xyz);
        let mut y = self.mem.f32(lilcam_xyz + 4) - self.mem.f32(liltarg_xyz + 4);
        let z = self.mem.f32(lilcam_xyz + 8) - self.mem.f32(liltarg_xyz + 8);
        let mut distance = sqrt(x * x + y * y + z * z);
        if (distance as f64) < 0.0001 {
            distance = 0.0001;
        }
        self.mem.set_f32(ROTATE_CAMERA_MATRIX + 4, x / distance);
        self.mem.set_f32(ROTATE_CAMERA_MATRIX + 20, y / distance);
        self.mem.set_f32(ROTATE_CAMERA_MATRIX + 36, z / distance);

        // Side
        x = self.mem.f32(ROTATE_CAMERA_MATRIX + 4);
        y = self.mem.f32(ROTATE_CAMERA_MATRIX + 20);
        distance = sqrt(x * x + y * y);
        if (distance as f64) < 0.0001 {
            y = 1.0;
            distance = 1.0;
        }
        self.mem.set_f32(ROTATE_CAMERA_MATRIX, y / distance);
        self.mem.set_f32(ROTATE_CAMERA_MATRIX + 16, -x / distance);
        self.mem.set_f32(ROTATE_CAMERA_MATRIX + 32, 0.0);

        // Up
        self.mem.set_f32(
            ROTATE_CAMERA_MATRIX + 8,
            self.mem.f32(ROTATE_CAMERA_MATRIX + 16) * self.mem.f32(ROTATE_CAMERA_MATRIX + 36),
        );
        self.mem.set_f32(
            ROTATE_CAMERA_MATRIX + 24,
            -self.mem.f32(ROTATE_CAMERA_MATRIX) * self.mem.f32(ROTATE_CAMERA_MATRIX + 36),
        );
        self.mem.set_f32(
            ROTATE_CAMERA_MATRIX + 40,
            self.mem.f32(ROTATE_CAMERA_MATRIX) * self.mem.f32(ROTATE_CAMERA_MATRIX + 20)
                - self.mem.f32(ROTATE_CAMERA_MATRIX + 16) * self.mem.f32(ROTATE_CAMERA_MATRIX + 4),
        );
        self.gl_mult_matrix(ROTATE_CAMERA_MATRIX);
        gl::translatef(-self.mem.f32(lilcam_xyz), -self.mem.f32(lilcam_xyz + 4), -self.mem.f32(lilcam_xyz + 8));

        // Stuff for cartoon lighting
        self.mem.set_f32(ROTATE_ENVIRO_MATRIX, self.mem.f32(ROTATE_CAMERA_MATRIX) * 0.5);
        self.mem.set_f32(ROTATE_ENVIRO_MATRIX + 4, self.mem.f32(ROTATE_CAMERA_MATRIX + 16) * 0.5);
        self.mem.set_f32(ROTATE_ENVIRO_MATRIX + 8, self.mem.f32(ROTATE_CAMERA_MATRIX + 32) * 0.5);
        self.mem.set_f32(ROTATE_ENVIRO_MATRIX + 12, self.mem.f32(ROTATE_CAMERA_MATRIX + 8) * -0.5);
        self.mem.set_f32(ROTATE_ENVIRO_MATRIX + 16, self.mem.f32(ROTATE_CAMERA_MATRIX + 24) * -0.5);
        self.mem.set_f32(ROTATE_ENVIRO_MATRIX + 20, self.mem.f32(ROTATE_CAMERA_MATRIX + 40) * -0.5);

        // Remember where the camera is lookin'
        self.mem.set_f32(CAMERA_FORE_XYZ, -self.mem.f32(ROTATE_CAMERA_MATRIX + 4));
        self.mem.set_f32(CAMERA_FORE_XYZ + 4, -self.mem.f32(ROTATE_CAMERA_MATRIX + 20));
        self.mem.set_f32(CAMERA_FORE_XYZ + 8, -self.mem.f32(ROTATE_CAMERA_MATRIX + 36));
        self.display.camera_side_xyz[X] = self.mem.f32(ROTATE_CAMERA_MATRIX);
        self.display.camera_side_xyz[Y] = self.mem.f32(ROTATE_CAMERA_MATRIX + 16);
        self.display.camera_side_xyz[Z] = self.mem.f32(ROTATE_CAMERA_MATRIX + 32);

        // Figure out the onscreen point matrix...
        self.gl_get_matrix(gl::MODELVIEW_MATRIX, MODELVIEW_MATRIX);
        gl::matrix_mode(gl::PROJECTION);
        gl::push_matrix();
        self.gl_mult_matrix(MODELVIEW_MATRIX);
        self.gl_get_matrix(gl::PROJECTION_MATRIX, ONSCREEN_MATRIX);
        gl::pop_matrix();
        gl::matrix_mode(gl::MODELVIEW);
    }

    /// This function finds the kanji file for us...
    pub fn display_kanji_setup(&mut self) {
        self.display.kanji_data = self.sdf_find_filetype("KANJI", SDF_FILE_IS_DAT);
        if self.display.kanji_data != NULL {
            self.display.kanji_data = self.sdf_index_get_data(self.display.kanji_data);
        }
    }

    pub fn display_color_alpha(&self, ptr: Ptr) {
        self.gl_color4(ptr);
    }

    pub fn display_vertex(&self, ptr: Ptr) {
        self.gl_vertex3(ptr);
    }

    pub fn display_texpos(&self, ptr: Ptr) {
        self.gl_tex_coord2(ptr);
    }

    pub fn display_highlight(&self, x: f32, y: f32, xr: f32, yb: f32) {
        display_texture_off();
        self.display_color_alpha(WHITE);
        display_start_fan();
        display_vertex_xy(x, y);
        display_vertex_xy(xr, y);
        display_vertex_xy(xr, yb);
        display_vertex_xy(x, yb);
        display_end();
        display_texture_on();
    }

    pub fn display_color(&self, ptr: Ptr) {
        self.gl_color3(ptr);
    }

    pub fn display_clear_buffers(&self) {
        gl::clear_color(
            self.mem[COLOR_TEMP] as f32 * ONE_OVER_255,
            self.mem[COLOR_TEMP + 1] as f32 * ONE_OVER_255,
            self.mem[COLOR_TEMP + 2] as f32 * ONE_OVER_255,
            1.0,
        );
        if self.display.volumetric_shadows_on {
            gl::clear_stencil(8);
            gl::clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT | gl::STENCIL_BUFFER_BIT);
        } else {
            gl::clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
        }
    }

    pub fn display_point(&self, ptr: Ptr) {
        self.gl_vertex2(ptr);
    }
}

// ---- OpenGL calls that take their arguments from memory

impl Game {
    pub fn gl_color3(&self, color: Ptr) {
        gl::color3ub(self.mem[color], self.mem[color + 1], self.mem[color + 2]);
    }

    pub fn gl_color4(&self, color: Ptr) {
        gl::color4ub(self.mem[color], self.mem[color + 1], self.mem[color + 2], self.mem[color + 3]);
    }

    pub fn gl_tex_coord2(&self, xy: Ptr) {
        gl::tex_coord2f(self.mem.f32(xy), self.mem.f32(xy + 4));
    }

    pub fn gl_vertex2(&self, xy: Ptr) {
        gl::vertex2f(self.mem.f32(xy), self.mem.f32(xy + 4));
    }

    pub fn gl_vertex3(&self, xyz: Ptr) {
        gl::vertex3f(self.mem.f32(xyz), self.mem.f32(xyz + 4), self.mem.f32(xyz + 8));
    }

    pub fn gl_load_matrix(&self, matrix: Ptr) {
        gl::load_matrix(&self.mem.floats(matrix));
    }

    pub fn gl_mult_matrix(&self, matrix: Ptr) {
        gl::mult_matrix(&self.mem.floats(matrix));
    }

    pub fn gl_get_matrix(&mut self, name: u32, matrix: Ptr) {
        self.mem.set_floats(matrix, &gl::get_matrix(name));
    }

    /// Uploads the picture in TEMP_TEXTURE_DATA to the current texture.
    pub fn display_upload_texture(&self, level: i32, channels: i32, size_x: i32, size_y: i32) {
        let row = (size_x * channels + 3) & !3;
        gl::tex_image(level, channels as u32, size_x, size_y, self.mem.slice(TEMP_TEXTURE_DATA, (row * size_y) as u32));
    }

    /// This function displays a string onscreen at the given location.  All of the notes for
    /// display_font apply here too.
    pub fn display_string(&mut self, ascii_string: impl Text, mut x: f32, y: f32, scale: f32) {
        for c in ascii_string.bytes(&self.mem).to_vec() {
            if c != b' ' {
                display_font(c, x, y, scale);
            }
            x += scale;
        }
    }

    /// Tells the player that the game is paused...
    pub fn main_draw_paused(&mut self) {
        let text = match self.engine.user_language {
            1 => "-Pause-",
            2 => "-Pausado-",
            3 => "-Percepito-",
            5 => "-Pauza-",
            _ => "-Paused-",
        };
        self.display_string(text, (self.display.virtual_x - text.len() as f32 * 15.0) / 2.0, 15.0, 15.0);
    }
}

// ---- finding out where points end up onscreen

impl Game {
    /// Projects a point to window coordinates, or gives None if it isn't in view...
    fn display_project(&self, xyz: [f32; 3]) -> Option<[f32; 3]> {
        let transform = |m: [f32; 16], v: [f32; 4]| -> [f32; 4] {
            std::array::from_fn(|i| m[i] * v[0] + m[i + 4] * v[1] + m[i + 8] * v[2] + m[i + 12] * v[3])
        };
        let eye = transform(gl::get_matrix(gl::MODELVIEW_MATRIX), [xyz[0], xyz[1], xyz[2], 1.0]);
        let [x, y, z, w] = transform(gl::get_matrix(gl::PROJECTION_MATRIX), eye);
        if w <= 0.0 || x.abs() > w || y.abs() > w || z.abs() > w {
            return None;
        }
        let view = gl::get_integers(gl::VIEWPORT).map(|v| v as f32);
        let depth = gl::get_floats2(gl::DEPTH_RANGE);
        Some([
            view[0] + (x / w + 1.0) * view[2] * 0.5,
            view[1] + (y / w + 1.0) * view[3] * 0.5,
            depth[0] + (z / w + 1.0) * (depth[1] - depth[0]) * 0.5,
        ])
    }

    /// This function takes a 3D point and figures out its virtual screen position and depth...
    /// Gives -9999.9 for points that aren't onscreen...
    pub fn render_get_point_xyd(&self, x: f32, y: f32, z: f32) -> (f32, f32, f32) {
        match self.display_project([x, y, z]) {
            Some([x, y, depth]) => (
                x * self.display.virtual_x / self.display.screen_x as f32,
                self.display.virtual_y - y * self.display.virtual_y / self.display.screen_y as f32,
                depth,
            ),
            None => (-9999.9, -9999.9, -9999.9),
        }
    }

    /// Like render_get_point_xyd, without the depth...
    pub fn render_get_point_xy(&self, x: f32, y: f32, z: f32) -> (f32, f32) {
        let (x, y, _) = self.render_get_point_xyd(x, y, z);
        (x, y)
    }
}

// ---- the window

impl Game {
    /// This function opens the window and sets up OpenGL...  Returns FALSE if that's impossible...
    pub fn display_setup(&mut self, size: (u16, u16), color_depth: u8, z_depth: u8, full_screen: bool) -> bool {
        log!(
            "INFO:   Trying to turn on the display{}",
            if self.display.volumetric_shadows_on { " with volumetric shadows" } else { "" }
        );
        let mut options = WindowOptions {
            width: size.0 as u32,
            height: size.1 as u32,
            color_bits: if matches!(color_depth, 8 | 15 | 16) { 15 } else { 24 },
            depth_bits: z_depth,
            stencil: self.display.volumetric_shadows_on,
            full_screen,
        };
        let mut opened = self.platform.open_window(&options);
        if let Err(e) = &opened {
            log!("ERROR:  Couldn't turn on GL, trying 640x480 mode...  {e}");
            self.display.volumetric_shadows_on = false;
            options =
                WindowOptions { width: 640, height: 480, color_bits: 15, depth_bits: 16, stencil: false, ..options };
            opened = self.platform.open_window(&options);
        }
        let (w, h) = match opened {
            Ok(size) => size,
            Err(e) => {
                log!("ERROR:  Even 640x480 didn't work...  {e}");
                return false;
            }
        };

        // Remember how big our display is...
        self.display.screen_x = w as i32;
        self.display.screen_y = h as i32;
        self.display.virtual_y = 300.0;
        self.display.virtual_x = self.display.screen_x as f32 * self.display.virtual_y / self.display.screen_y as f32;
        display_viewport(0, 0, self.display.screen_x, self.display.screen_y);

        // Log some information
        log!("INFO:     Vendor        == {}", gl::get_string(gl::VENDOR));
        log!("INFO:     Renderer      == {}", gl::get_string(gl::RENDERER));
        log!("INFO:     Version       == {}", gl::get_string(gl::VERSION));
        self.display.max_texture_size = gl::get_integers(gl::MAX_TEXTURE_SIZE)[0] as u32;
        log!("INFO:     Max Tex Size  == {}", self.display.max_texture_size);
        log!("INFO:     Resolution    == {w}x{h}");
        self.display_setup_state();
        true
    }

    pub fn display_swap(&mut self) {
        if playtest::active() {
            return self.playtest_frame();
        }
        self.platform.swap_buffers();
    }
}
