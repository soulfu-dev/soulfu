// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

//! Skybox drawing, after code by Bill Baxter (C) 1999, 2004 and MiR 2008.
//!
//! The six textures are SKYBOX11 to SKYBOX16, drawn on the inside of a big box.

use crate::prelude::*;

#[derive(Default)]
pub struct SkyboxState {
    /// Texture numbers by sky (SKYBOX1x is sky 1) and side.
    textures: [[u32; 6]; 10],
}

/// Which texture goes on each of the FACES.
const TEXTURE_ORDER: [usize; 6] = [4, 3, 5, 2, 0, 1];

/// Corner numbers of each side: back, bottom, front, right, left, top.
const FACES: [[usize; 4]; 6] = [[1, 2, 6, 5], [5, 4, 0, 1], [3, 0, 4, 7], [6, 7, 4, 5], [1, 0, 3, 2], [2, 3, 7, 6]];

/// Opposite corners of the box.
const LOW: [f32; 3] = [-200.0, -200.0, -100.0];
const HIGH: [f32; 3] = [200.0, 200.0, 100.0];

impl Game {
    /// Remembers a freshly loaded texture if it's part of a skybox.  Returns FALSE for other
    /// textures...
    pub fn skybox_texture(&mut self, filename: Ptr, texture: u32) -> bool {
        let name = self.mem.cstr(filename);
        if !name.starts_with(b"SKYBOX") {
            return false;
        }
        gl::tex_parameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::CLAMP as i32);
        gl::tex_parameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP as i32);
        gl::tex_parameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
        gl::tex_parameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::NEAREST as i32);
        if let [sky @ b'0'..=b'9', side @ b'1'..=b'6', ..] = name[6..] {
            self.skybox.textures[(sky - b'0') as usize][(side - b'1') as usize] = texture;
        }
        true
    }

    pub fn skybox_draw(&self) {
        // Corners 0 to 3 are on the low x side...
        let corner = |i: usize| {
            let x = if i < 4 { LOW[0] } else { HIGH[0] };
            let y = if matches!(i & 3, 0 | 1) { LOW[1] } else { HIGH[1] };
            let z = if matches!(i & 3, 0 | 3) { LOW[2] } else { HIGH[2] };
            gl::vertex3f(x, y, z);
        };
        for (face, texture) in FACES.iter().zip(TEXTURE_ORDER).rev() {
            gl::bind_texture(gl::TEXTURE_2D, self.skybox.textures[1][texture]);
            gl::begin(gl::QUADS);
            for (i, (s, t)) in face.iter().zip([(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)]) {
                gl::tex_coord2f(s, t);
                corner(*i);
            }
            gl::end();
        }
    }
}
