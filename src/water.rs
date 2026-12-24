// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const MAX_WATER_FRAME: u32 = 32;

pub struct WaterState {
    pub texture_water: [u32; 32],
    pub texture_shimmer: [u32; 32],
    pub texture_sand: u32,
    pub water_layers_active: u8,
    pub drown_delay: [u8; 256],
}

impl Default for WaterState {
    fn default() -> Self {
        Self {
            texture_water: [0; 32],
            texture_shimmer: [0; 32],
            texture_sand: 0,
            water_layers_active: 1,
            drown_delay: [0; 256],
        }
    }
}

impl Game {
    /// This function clears out the water texture list...
    pub fn water_setup(&mut self) {
        for i in 0..MAX_WATER_FRAME as u16 {
            self.water.texture_water[i as usize] = 0;
            self.water.texture_shimmer[i as usize] = 0;
        }
        self.water.texture_sand = 0;
    }

    /// This function draws the water triangles of an uncompressed room...  Water triangles
    /// are texture layers 30 & 31...
    pub fn water_draw_room(&mut self, data: Ptr) {
        let stack = self.mem.enter();
        let vertex_xyz = self.mem.alloca(12); // [f32; 3]
        let tex_vertex_xy = self.mem.alloca(8); // [f32; 2]

        // Error check...
        if self.room.room_water_type > WATER_TYPE_SAND {
            self.mem.leave(stack);
            return;
        }

        // Read the header...
        let mut vertex_data = data + self.mem.u32(data + SRF_VERTEX_OFFSET);
        let mut num_vertex;
        vertex_data += 2;
        let mut triangle_data = data + self.mem.u32(data + SRF_TRIANGLE_OFFSET);
        let mut tex_vertex_data = data + self.mem.u32(data + SRF_TEX_VERTEX_OFFSET);
        tex_vertex_data += 2;

        // Setup some basic display stuff...
        display_texture_on();
        let mut alpha: u8 = 0;
        let mut offy: f32 = 0.0;
        let mut offx: f32 = 0.0;
        if self.room.room_water_type == WATER_TYPE_WATER {
            // Water is partially transparent...
            display_zbuffer_write_off();

            // If any local player is below the water level, we need to make it more transparent...
            alpha = 170;

            let mut i: u16 = 0;
            while i < MAX_LOCAL_PLAYER as u16 {
                if self.input.player_device_type[i as usize] != 0
                    && self.mem.u16(LOCAL_PLAYER_CHARACTER + i as u32 * 2) < MAX_CHARACTER
                {
                    let character_xyz = character_ptr(self.mem.u16(LOCAL_PLAYER_CHARACTER + i as u32 * 2) as u32);
                    if self.mem.f32(character_xyz + 8) < self.room.room_water_level - 4.0 {
                        let z = self.room.room_water_level - 4.0 - self.mem.f32(character_xyz + 8);
                        if z > 5.0 {
                            alpha = 70;
                            i = MAX_LOCAL_PLAYER as u16;
                        } else {
                            let temp = 170 - (z * 20.0) as i32 as u8;
                            alpha = if temp < alpha { temp } else { alpha };
                        }
                    }
                }
                i += 1;
            }
        } else {
            // Sand and lava are solid...
            display_zbuffer_write_on();
            display_blend_off();
            if self.room.room_water_type == WATER_TYPE_SAND {
                display_pick_texture(self.water.texture_sand);
                self.display_color(WHITE);
                offx = 0.0;
                offy = 0.0;
            }
        }

        // Skip the room triangle strips (for walls and stuff)...
        for _texture in 0..MAX_ROOM_TEXTURE as u8 - 2 {
            let num_strip = self.mem.u16(triangle_data);
            triangle_data += 2;
            for _i in 0..num_strip {
                num_vertex = self.mem.u16(triangle_data);
                triangle_data += 2;
                triangle_data += num_vertex as u32 * 4;
            }
        }
        let mut water_triangle_data_start: Ptr = NULL;

        if self.water.water_layers_active != 0 {
            // Draw the triangle strips for the water side walls...
            water_triangle_data_start = triangle_data;
            let num_strip = self.mem.u16(triangle_data);
            triangle_data += 2;

            let mut tex_scale: f32 = 0.07;
            if self.room.room_water_type == WATER_TYPE_WATER {
                display_pick_texture(
                    self.water.texture_water
                        [(((self.engine.main_game_frame + 30) / 3) & (MAX_WATER_FRAME - 1)) as usize],
                );
                display_blend_trans();
                self.mem[COLOR_TEMP] = 0;
                self.mem[COLOR_TEMP + 1] = 0;
                self.mem[COLOR_TEMP + 2] = 200;
                self.mem[COLOR_TEMP + 3] = alpha;
                self.display_color_alpha(COLOR_TEMP);
                let angle = (self.engine.main_game_frame & 1023) as f32 * 6.2832 / 1024.0;
                offx = sin(angle) * 3.0 * tex_scale;
                offy = cos(angle) * 3.0;
            } else if self.room.room_water_type == WATER_TYPE_LAVA {
                display_pick_texture(
                    self.water.texture_water
                        [(((self.engine.main_game_frame + 30) / 3) & (MAX_WATER_FRAME - 1)) as usize],
                );
                self.mem[COLOR_TEMP] = 255;
                self.mem[COLOR_TEMP + 1] = 50;
                self.mem[COLOR_TEMP + 2] = 0;
                self.display_color(COLOR_TEMP);
                let angle = (self.engine.main_game_frame & 1023) as f32 * 6.2832 / 1024.0;
                offx = sin(angle) * 3.0 * tex_scale;
                offy = cos(angle) * 3.0;
            } else {
                tex_scale = 0.11;
            }

            for _i in 0..num_strip {
                num_vertex = self.mem.u16(triangle_data);
                triangle_data += 2;
                display_start_strip();
                for _j in 0..num_vertex {
                    // Read the vertex and tex vertex
                    let mut vertex = self.mem.u16(triangle_data);
                    triangle_data += 2;
                    let current_vertex_data = vertex_data + vertex as u32 * 26;
                    vertex = self.mem.u16(triangle_data);
                    triangle_data += 2;
                    let current_tex_vertex_data = tex_vertex_data + vertex as u32 * 22;
                    self.mem.set_f32(vertex_xyz, self.mem.f32(current_vertex_data));
                    self.mem.set_f32(vertex_xyz + 4, self.mem.f32(current_vertex_data + 4));
                    self.mem.set_f32(
                        vertex_xyz + 8,
                        if self.mem.f32(current_vertex_data + 8) > -0.25 {
                            self.room.room_water_level
                        } else {
                            self.mem.f32(current_vertex_data + 8)
                        },
                    );
                    self.mem.set_f32(tex_vertex_xy, self.mem.f32(current_tex_vertex_data) + offx);
                    self.mem.set_f32(tex_vertex_xy + 4, (self.mem.f32(vertex_xyz + 8) + offy) * tex_scale);

                    // Add to draw list...
                    self.display_texpos(tex_vertex_xy);
                    self.display_vertex(vertex_xyz);
                }
                display_end();
            }
        } else {
            // Skip over water side walls...
            let num_strip = self.mem.u16(triangle_data);
            triangle_data += 2;
            for _i in 0..num_strip {
                num_vertex = self.mem.u16(triangle_data);
                triangle_data += 2;
                triangle_data += num_vertex as u32 * 4;
            }
        }

        // Draw the triangle strips for the water top surface...
        if !self.input.key_down[SCANCODE_F5] {
            water_triangle_data_start = triangle_data;
            let num_strip = self.mem.u16(triangle_data);
            triangle_data += 2;

            let mut tex_scale: f32 = 0.07;
            self.mem.set_f32(vertex_xyz + 8, self.room.room_water_level);
            if self.room.room_water_type == WATER_TYPE_WATER {
                display_pick_texture(
                    self.water.texture_water[((self.engine.main_game_frame >> 2) & (MAX_WATER_FRAME - 1)) as usize],
                );
                display_blend_trans();
                self.mem[COLOR_TEMP] = 0;
                self.mem[COLOR_TEMP + 1] = 0;
                self.mem[COLOR_TEMP + 2] = 250;
                self.mem[COLOR_TEMP + 3] = alpha;
                self.display_color_alpha(COLOR_TEMP);
                let angle = (self.engine.main_game_frame & 1023) as f32 * 6.2832 / 1024.0;
                offx = sin(angle) * 3.0;
                offy = cos(angle) * 3.0;
            } else if self.room.room_water_type == WATER_TYPE_LAVA {
                display_pick_texture(
                    self.water.texture_water[((self.engine.main_game_frame >> 2) & (MAX_WATER_FRAME - 1)) as usize],
                );
                self.mem[COLOR_TEMP] = 255;
                self.mem[COLOR_TEMP + 1] = 50;
                self.mem[COLOR_TEMP + 2] = 0;
                self.display_color(COLOR_TEMP);
                let angle = (self.engine.main_game_frame & 1023) as f32 * 6.2832 / 1024.0;
                offx = sin(angle) * 3.0;
                offy = cos(angle) * 3.0;
            } else {
                tex_scale = 0.11;
            }

            for _i in 0..num_strip {
                num_vertex = self.mem.u16(triangle_data);
                triangle_data += 2;
                display_start_strip();
                for _j in 0..num_vertex {
                    // Read the vertex and tex vertex
                    let vertex = self.mem.u16(triangle_data);
                    triangle_data += 4;
                    let current_vertex_data = vertex_data + vertex as u32 * 26;
                    self.mem.set_f32(vertex_xyz, self.mem.f32(current_vertex_data));
                    self.mem.set_f32(vertex_xyz + 4, self.mem.f32(current_vertex_data + 4));
                    self.mem.set_f32(tex_vertex_xy, (self.mem.f32(vertex_xyz) + offx) * tex_scale);
                    self.mem.set_f32(tex_vertex_xy + 4, (self.mem.f32(vertex_xyz + 4) + offy) * tex_scale);

                    // Add to draw list...
                    self.display_texpos(tex_vertex_xy);
                    self.display_vertex(vertex_xyz);
                }
                display_end();
            }
        }

        if !self.input.key_down[SCANCODE_F6] {
            // Draw upper layer of the water (shimmer)...
            if self.water.water_layers_active != 0 && self.room.room_water_type != WATER_TYPE_SAND {
                triangle_data = water_triangle_data_start;
                let num_strip = self.mem.u16(triangle_data);
                triangle_data += 2;

                let tex_scale: f32 = 0.10;
                let angle = ((self.engine.main_game_frame & 32767) % 1638) as f32 * -6.2832 / 1638.0;
                offx = sin(angle) * 4.0;
                offy = cos(angle) * 4.0;
                offx += self.mem.f32(CAMERA_FORE_XYZ) * 0.5;
                offy += self.mem.f32(CAMERA_FORE_XYZ + 4) * 0.5;
                self.mem.set_f32(vertex_xyz + 8, self.room.room_water_level);
                if self.room.room_water_type == WATER_TYPE_WATER {
                    display_pick_texture(
                        self.water.texture_shimmer
                            [(((self.engine.main_game_frame + 30) / 3) & (MAX_WATER_FRAME - 1)) as usize],
                    );
                    display_blend_light();
                    self.mem[COLOR_TEMP] = 255;
                    self.mem[COLOR_TEMP + 1] = 255;
                    self.mem[COLOR_TEMP + 2] = 255;
                    self.mem[COLOR_TEMP + 3] = ((alpha as i32 * 3) >> 2) as u8;
                    self.display_color_alpha(COLOR_TEMP);
                } else {
                    display_pick_texture(
                        self.water.texture_shimmer
                            [(((self.engine.main_game_frame + 30) / 3) & (MAX_WATER_FRAME - 1)) as usize],
                    );
                    display_zbuffer_write_off();
                    display_blend_light();

                    self.mem[COLOR_TEMP] = 255;
                    self.mem[COLOR_TEMP + 1] = 210;
                    self.mem[COLOR_TEMP + 2] = 0;
                    self.mem[COLOR_TEMP + 3] = 255;
                    self.display_color_alpha(COLOR_TEMP);
                }

                for _i in 0..num_strip {
                    num_vertex = self.mem.u16(triangle_data);
                    triangle_data += 2;
                    display_start_strip();
                    for _j in 0..num_vertex {
                        // Read the vertex and tex vertex
                        let vertex = self.mem.u16(triangle_data);
                        triangle_data += 4;
                        let current_vertex_data = vertex_data + vertex as u32 * 26;
                        self.mem.set_f32(vertex_xyz, self.mem.f32(current_vertex_data));
                        self.mem.set_f32(vertex_xyz + 4, self.mem.f32(current_vertex_data + 4));
                        self.mem.set_f32(tex_vertex_xy, (self.mem.f32(vertex_xyz + 4) + offx) * tex_scale);
                        self.mem.set_f32(tex_vertex_xy + 4, (self.mem.f32(vertex_xyz) + offy) * tex_scale);

                        // Add to draw list...
                        self.display_texpos(tex_vertex_xy);
                        self.display_vertex(vertex_xyz);
                    }
                    display_end();
                }
            }
        }

        display_zbuffer_write_on();
        self.mem.leave(stack);
    }

    /// Sets up an array that tells us how long to delay between hurting character when
    /// stepping in lava, based on DefFire, or drowning...  Should be called whenever a
    /// new room is enter'd...
    pub fn water_drown_delay_setup(&mut self) {
        if self.room.room_water_type == WATER_TYPE_LAVA {
            let mut deffire: i8 = 0;
            for _i in 0..256u16 {
                if deffire < -2 {
                    self.water.drown_delay[deffire as u8 as usize] = 3;
                }
                if deffire == -2 {
                    self.water.drown_delay[deffire as u8 as usize] = 7;
                }
                if deffire == -1 {
                    self.water.drown_delay[deffire as u8 as usize] = 15;
                }
                if deffire == 0 {
                    self.water.drown_delay[deffire as u8 as usize] = 30;
                }
                if deffire == 1 {
                    self.water.drown_delay[deffire as u8 as usize] = 60;
                }
                if deffire == 2 {
                    self.water.drown_delay[deffire as u8 as usize] = 120;
                }
                if deffire > 2 {
                    self.water.drown_delay[deffire as u8 as usize] = 240;
                }
                deffire += 1;
            }
        } else {
            for i in 0..256u16 {
                self.water.drown_delay[i as usize] = 255;
            }
        }
    }
}
