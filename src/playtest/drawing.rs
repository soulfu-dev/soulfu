// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

//! Stands in for OpenGL: writes down which functions were called, and does the matrix math that the
//! game asks for later.

use super::{hash, with};
use crate::gl::{MODELVIEW, MODELVIEW_MATRIX};
use std::cell::RefCell;

/// A number that was given to a drawing function.
#[derive(Clone, Copy)]
pub struct Arg {
    /// What goes in the summary
    bits: u32,
    value: f64,
}

macro_rules! args {
    ($($ty:ty: $value:ident => $bits:expr;)*) => {
        $(impl From<$ty> for Arg {
            fn from($value: $ty) -> Arg {
                Arg { bits: $bits, value: f64::from($value) }
            }
        })*
    };
}

args! {
    i32: value => value as u32;
    u32: value => value;
    u8: value => value as u32;
    bool: value => value as u32;
    // Adding 0 turns -0 into 0
    f32: value => (value + 0.0).to_bits();
    f64: value => (value as f32 + 0.0).to_bits();
}

type Matrix = [f32; 16];
const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

struct State {
    /// For the model view, the projection and textures
    stacks: [Vec<Matrix>; 3],
    mode: usize,
    depth_range: [f32; 2],
    viewport: [i32; 4],
    textures: u32,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        stacks: std::array::from_fn(|_| vec![IDENTITY]),
        mode: 0,
        depth_range: [0.0, 1.0],
        viewport: [0; 4],
        textures: 0,
    });
}

/// Writes down a call.
pub fn call(name: &str, args: &[Arg]) {
    with(|playtest| {
        playtest.calls += 1;
        playtest.drawing = hash(playtest.drawing, name.as_bytes());
        for arg in args {
            playtest.drawing = hash(playtest.drawing, &arg.bits.to_le_bytes());
        }
    });
    STATE.with_borrow_mut(|state| state.update(name, args));
}

impl State {
    fn matrix(&mut self) -> &mut Matrix {
        self.stacks[self.mode].last_mut().unwrap()
    }

    fn multiply(&mut self, by: Matrix) {
        let matrix = self.matrix();
        let old = *matrix;
        for (i, value) in matrix.iter_mut().enumerate() {
            let (column, row) = (i / 4, i % 4);
            *value = (0..4).fold(0.0, |sum, k| sum + old[k * 4 + row] * by[column * 4 + k]);
        }
    }

    fn update(&mut self, name: &str, args: &[Arg]) {
        let arg = |i: usize| args[i].value;
        let float = |i: usize| args[i].value as f32;
        match name {
            "glMatrixMode" => self.mode = (args[0].bits - MODELVIEW) as usize,
            "glLoadIdentity" => *self.matrix() = IDENTITY,
            "glLoadMatrixf" => *self.matrix() = std::array::from_fn(float),
            "glMultMatrixf" => self.multiply(std::array::from_fn(float)),
            "glPushMatrix" => {
                let matrix = *self.matrix();
                self.stacks[self.mode].push(matrix);
            }
            "glPopMatrix" => {
                if self.stacks[self.mode].len() > 1 {
                    self.stacks[self.mode].pop();
                }
            }
            "glScalef" => {
                let mut by = IDENTITY;
                (by[0], by[5], by[10]) = (float(0), float(1), float(2));
                self.multiply(by);
            }
            "glTranslatef" => {
                let mut by = IDENTITY;
                (by[12], by[13], by[14]) = (float(0), float(1), float(2));
                self.multiply(by);
            }
            "glRotatef" => self.multiply(rotation(float(0), [float(1), float(2), float(3)])),
            "glOrtho" => {
                let (l, r, b, t, n, f) = (arg(0), arg(1), arg(2), arg(3), arg(4), arg(5));
                let mut by = IDENTITY;
                (by[0], by[5], by[10]) = ((2.0 / (r - l)) as f32, (2.0 / (t - b)) as f32, (-2.0 / (f - n)) as f32);
                by[12] = (-(r + l) / (r - l)) as f32;
                by[13] = (-(t + b) / (t - b)) as f32;
                by[14] = (-(f + n) / (f - n)) as f32;
                self.multiply(by);
            }
            "glFrustum" => {
                let (l, r, b, t, n, f) = (arg(0), arg(1), arg(2), arg(3), arg(4), arg(5));
                let mut by = [0.0; 16];
                (by[0], by[5]) = ((2.0 * n / (r - l)) as f32, (2.0 * n / (t - b)) as f32);
                (by[8], by[9]) = (((r + l) / (r - l)) as f32, ((t + b) / (t - b)) as f32);
                by[10] = (-(f + n) / (f - n)) as f32;
                by[11] = -1.0;
                by[14] = (-2.0 * f * n / (f - n)) as f32;
                self.multiply(by);
            }
            "glViewport" => self.viewport = std::array::from_fn(|i| args[i].bits as i32),
            "glDepthRange" => self.depth_range = [float(0), float(1)],
            _ => {}
        }
    }
}

fn rotation(angle: f32, axis: [f32; 3]) -> Matrix {
    let length = axis.iter().fold(0.0, |sum, v| sum + v * v) as f64;
    let [x, y, z] = axis.map(|v| v / length.sqrt() as f32);
    let angle = angle as f64 * std::f64::consts::PI / 180.0;
    let (c, s) = (angle.cos() as f32, angle.sin() as f32);
    let d = 1.0 - c;
    [
        x * x * d + c,
        y * x * d + z * s,
        x * z * d - y * s,
        0.0,
        x * y * d - z * s,
        y * y * d + c,
        y * z * d + x * s,
        0.0,
        x * z * d + y * s,
        y * z * d - x * s,
        z * z * d + c,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

pub fn get_matrix(name: u32) -> Matrix {
    STATE.with_borrow(|state| *state.stacks[(name - MODELVIEW_MATRIX) as usize].last().unwrap())
}

pub fn depth_range() -> [f32; 2] {
    STATE.with_borrow(|state| state.depth_range)
}

pub fn viewport() -> [i32; 4] {
    STATE.with_borrow(|state| state.viewport)
}

pub fn gen_texture() -> u32 {
    call("glGenTextures", &[]);
    STATE.with_borrow_mut(|state| {
        state.textures += 1;
        state.textures
    })
}

pub fn tex_image(level: i32, channels: u32, w: i32, h: i32, pixels: &[u8]) {
    let picture = hash(with(|playtest| playtest.drawing), pixels);
    let picture = (picture ^ (picture >> 32)) as u32;
    call("glTexImage2D", &[level.into(), w.into(), h.into(), channels.into(), picture.into()]);
}
