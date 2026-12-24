// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

//! Minimal safe bindings for the fixed function OpenGL 1.x calls the renderer uses.
//!
//! These entry points are exported directly by `opengl32.dll`, so no function loader is needed.
//! Calls made without a current context are ignored by the driver.

#![allow(dead_code)]

use crate::playtest::{self, drawing};

macro_rules! constants {
    ($($name:ident = $value:expr;)*) => { $(pub const $name: u32 = $value;)* };
}

constants! {
    POINTS = 0x0000; LINES = 0x0001; LINE_LOOP = 0x0002; TRIANGLE_STRIP = 0x0005; TRIANGLE_FAN = 0x0006; QUADS = 0x0007;
    GEQUAL = 0x0206; LEQUAL = 0x0203; GREATER = 0x0204; NOTEQUAL = 0x0205; ALWAYS = 0x0207;
    ONE = 1; SRC_ALPHA = 0x0302; ONE_MINUS_SRC_ALPHA = 0x0303; DST_COLOR = 0x0306;
    CW = 0x0900; CCW = 0x0901;
    CULL_FACE = 0x0B44; LIGHTING = 0x0B50; FOG = 0x0B60; DEPTH_TEST = 0x0B71; STENCIL_TEST = 0x0B90; ALPHA_TEST = 0x0BC0; BLEND = 0x0BE2; TEXTURE_2D = 0x0DE1;
    FOG_START = 0x0B63; FOG_END = 0x0B64; FOG_MODE = 0x0B65; FOG_COLOR = 0x0B66;
    DEPTH_RANGE = 0x0B70; VIEWPORT = 0x0BA2; MODELVIEW_MATRIX = 0x0BA6; PROJECTION_MATRIX = 0x0BA7;
    PERSPECTIVE_CORRECTION_HINT = 0x0C50; MAX_TEXTURE_SIZE = 0x0D33; MAX_CLIP_PLANES = 0x0D32;
    FASTEST = 0x1101; NICEST = 0x1102; UNSIGNED_BYTE = 0x1401;
    MODELVIEW = 0x1700; PROJECTION = 0x1701; TEXTURE = 0x1702;
    RGB = 0x1907; RGBA = 0x1908; FLAT = 0x1D00; SMOOTH = 0x1D01;
    KEEP = 0x1E00; INCR = 0x1E02; DECR = 0x1E03;
    VENDOR = 0x1F00; RENDERER = 0x1F01; VERSION = 0x1F02; EXTENSIONS = 0x1F03;
    NEAREST = 0x2600; LINEAR = 0x2601; LINEAR_MIPMAP_LINEAR = 0x2703;
    TEXTURE_MAG_FILTER = 0x2800; TEXTURE_MIN_FILTER = 0x2801; TEXTURE_WRAP_S = 0x2802; TEXTURE_WRAP_T = 0x2803; CLAMP = 0x2900;
    CLIP_PLANE0 = 0x3000;
    DEPTH_BUFFER_BIT = 0x0100; STENCIL_BUFFER_BIT = 0x0400; COLOR_BUFFER_BIT = 0x4000;
}

macro_rules! wrappers {
    ($($safe:ident $raw:ident ($($arg:ident: $ty:ty),*);)*) => {
        #[link(name = "opengl32")]
        extern "system" { $(fn $raw($($arg: $ty),*);)* }
        $(#[inline] pub fn $safe($($arg: $ty),*) {
            if playtest::active() {
                return drawing::call(stringify!($raw), &[$($arg.into()),*]);
            }
            unsafe { $raw($($arg),*) }
        })*
    };
}

wrappers! {
    matrix_mode glMatrixMode(mode: u32);
    load_identity glLoadIdentity();
    push_matrix glPushMatrix();
    pop_matrix glPopMatrix();
    scalef glScalef(x: f32, y: f32, z: f32);
    translatef glTranslatef(x: f32, y: f32, z: f32);
    rotatef glRotatef(angle: f32, x: f32, y: f32, z: f32);
    ortho glOrtho(left: f64, right: f64, bottom: f64, top: f64, near: f64, far: f64);
    frustum glFrustum(left: f64, right: f64, bottom: f64, top: f64, near: f64, far: f64);
    viewport glViewport(x: i32, y: i32, w: i32, h: i32);
    depth_range glDepthRange(near: f64, far: f64);
    enable glEnable(cap: u32);
    disable glDisable(cap: u32);
    begin glBegin(mode: u32);
    end glEnd();
    vertex2f glVertex2f(x: f32, y: f32);
    vertex3f glVertex3f(x: f32, y: f32, z: f32);
    tex_coord2f glTexCoord2f(s: f32, t: f32);
    color3ub glColor3ub(r: u8, g: u8, b: u8);
    color4ub glColor4ub(r: u8, g: u8, b: u8, a: u8);
    bind_texture glBindTexture(target: u32, texture: u32);
    tex_parameteri glTexParameteri(target: u32, name: u32, value: i32);
    clear glClear(mask: u32);
    clear_color glClearColor(r: f32, g: f32, b: f32, a: f32);
    clear_stencil glClearStencil(value: i32);
    depth_mask glDepthMask(on: bool);
    depth_func glDepthFunc(func: u32);
    color_mask glColorMask(r: bool, g: bool, b: bool, a: bool);
    blend_func glBlendFunc(src: u32, dst: u32);
    alpha_func glAlphaFunc(func: u32, reference: f32);
    stencil_op glStencilOp(fail: u32, zfail: u32, zpass: u32);
    stencil_func glStencilFunc(func: u32, reference: i32, mask: u32);
    stencil_mask glStencilMask(mask: u32);
    front_face glFrontFace(mode: u32);
    shade_model glShadeModel(mode: u32);
    hint glHint(target: u32, mode: u32);
    line_width glLineWidth(width: f32);
    point_size glPointSize(size: f32);
    fogf glFogf(name: u32, value: f32);
}

#[link(name = "opengl32")]
extern "system" {
    fn glFogfv(name: u32, values: *const f32);
    fn glClipPlane(plane: u32, equation: *const f64);
    fn glLoadMatrixf(matrix: *const f32);
    fn glMultMatrixf(matrix: *const f32);
    fn glGetFloatv(name: u32, values: *mut f32);
    fn glGetIntegerv(name: u32, values: *mut i32);
    fn glGetString(name: u32) -> *const std::ffi::c_char;
    fn glGenTextures(count: i32, textures: *mut u32);
    fn glDeleteTextures(count: i32, textures: *const u32);
    fn glTexImage2D(
        target: u32,
        level: i32,
        internal: i32,
        w: i32,
        h: i32,
        border: i32,
        format: u32,
        kind: u32,
        pixels: *const u8,
    );
}

pub fn fog_color(color: [f32; 4]) {
    if playtest::active() {
        return drawing::call("glFogfv", &color.map(Into::into));
    }
    unsafe { glFogfv(FOG_COLOR, color.as_ptr()) }
}

pub fn clip_plane(plane: u32, equation: [f64; 4]) {
    if playtest::active() {
        let [a, b, c, d] = equation.map(Into::into);
        return drawing::call("glClipPlane", &[plane.into(), a, b, c, d]);
    }
    unsafe { glClipPlane(plane, equation.as_ptr()) }
}

pub fn load_matrix(matrix: &[f32; 16]) {
    if playtest::active() {
        return drawing::call("glLoadMatrixf", &matrix.map(Into::into));
    }
    unsafe { glLoadMatrixf(matrix.as_ptr()) }
}

pub fn mult_matrix(matrix: &[f32; 16]) {
    if playtest::active() {
        return drawing::call("glMultMatrixf", &matrix.map(Into::into));
    }
    unsafe { glMultMatrixf(matrix.as_ptr()) }
}

/// Reads one of the matrix state variables.
pub fn get_matrix(name: u32) -> [f32; 16] {
    if playtest::active() {
        return drawing::get_matrix(name);
    }
    let mut matrix = [0.0; 16];
    unsafe { glGetFloatv(name, matrix.as_mut_ptr()) }
    matrix
}

/// Reads a state variable that has two numbers.
pub fn get_floats2(name: u32) -> [f32; 2] {
    if playtest::active() {
        return drawing::depth_range();
    }
    let mut values = [0.0; 16];
    unsafe { glGetFloatv(name, values.as_mut_ptr()) }
    [values[0], values[1]]
}

/// Reads up to four integers of state.
pub fn get_integers(name: u32) -> [i32; 4] {
    if playtest::active() {
        return match name {
            VIEWPORT => drawing::viewport(),
            MAX_TEXTURE_SIZE => [4096, 0, 0, 0],
            _ => [6, 0, 0, 0],
        };
    }
    // The largest state the driver writes for a single name is 16 values.
    let mut values = [0; 16];
    unsafe { glGetIntegerv(name, values.as_mut_ptr()) }
    [values[0], values[1], values[2], values[3]]
}

pub fn get_string(name: u32) -> String {
    if playtest::active() {
        return String::new();
    }
    let text = unsafe { glGetString(name) };
    if text.is_null() {
        return String::new();
    }
    unsafe { std::ffi::CStr::from_ptr(text) }.to_string_lossy().into_owned()
}

pub fn gen_texture() -> u32 {
    if playtest::active() {
        return drawing::gen_texture();
    }
    let mut texture = 0;
    unsafe { glGenTextures(1, &mut texture) }
    texture
}

pub fn delete_texture(texture: u32) {
    if playtest::active() {
        return drawing::call("glDeleteTextures", &[texture.into()]);
    }
    unsafe { glDeleteTextures(1, &texture) }
}

/// Uploads tightly packed 8 bit pixels with 3 (RGB) or 4 (RGBA) channels.
pub fn tex_image(level: i32, channels: u32, w: i32, h: i32, pixels: &[u8]) {
    let needed = w.max(0) as usize * h.max(0) as usize * channels as usize;
    // Rows are read with the default 4 byte alignment, so round each row up.
    let row = (w.max(0) as usize * channels as usize + 3) & !3;
    assert!(pixels.len() >= needed.max(row * h.max(0) as usize), "texture data too small");
    if playtest::active() {
        return drawing::tex_image(level, channels, w, h, &pixels[..needed]);
    }
    let format = if channels == 4 { RGBA } else { RGB };
    unsafe { glTexImage2D(TEXTURE_2D, level, channels as i32, w, h, 0, format, UNSIGNED_BYTE, pixels.as_ptr()) }
}
