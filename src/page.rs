// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const PAGE_COL: i32 = 25 + 2; // The number of columns in the page animation
pub const PAGE_FRAME: i32 = 32; // The number of frames in the page animation

impl Game {
    /// This function loads the page data from a datafile...
    pub fn page_setup(&mut self) {
        // Try to find the datafile...
        log!("INFO:   Loading the page animation");
        let mut page_anim = self.sdf_find_filetype("PAGEANIM", SDF_FILE_IS_DAT);
        if page_anim != NULL {
            // Read in the page data...
            page_anim = self.sdf_index_get_data(page_anim);
            for j in 0..PAGE_FRAME {
                for i in 0..PAGE_COL {
                    // Data is stored as signed chars for portability...
                    self.mem.set_f32(
                        PAGE_XY + j as u32 * 216 + ((i as u32) << 1) * 4,
                        self.mem.i8(page_anim) as f32 / 127.0,
                    );
                    page_anim += 1;
                    self.mem.set_f32(
                        PAGE_XY + j as u32 * 216 + ((i as u32) << 1) * 4 + 4,
                        self.mem.i8(page_anim) as f32 / 127.0,
                    );
                    page_anim += 1;
                }
            }
            log!("INFO:   Page animation loaded");
        } else {
            // Default to a simple book...
            for j in 0..PAGE_FRAME {
                for i in 0..PAGE_COL {
                    self.mem.set_f32(
                        PAGE_XY + j as u32 * 216 + ((i as u32) << 1) * 4 + 4,
                        (-f64::cos((i as f32 * 3.1415 * 1.5 / PAGE_COL as f32) as f64) * 0.25) as f32,
                    );
                    self.mem.set_f32(
                        PAGE_XY + j as u32 * 216 + ((i as u32) << 1) * 4,
                        sqrt(
                            1.0 - self.mem.f32(PAGE_XY + ((i as u32) << 1) * 4 + 4)
                                * self.mem.f32(PAGE_XY + ((i as u32) << 1) * 4 + 4),
                        ),
                    );
                }
            }
            let j = PAGE_FRAME - 1;
            for i in 0..PAGE_COL {
                self.mem.set_f32(
                    PAGE_XY + j as u32 * 216 + ((i as u32) << 1) * 4,
                    -self.mem.f32(PAGE_XY + j as u32 * 216 + ((i as u32) << 1) * 4),
                );
            }
            log!("INFO:   Page animation regenerated");
        }
    }
}
