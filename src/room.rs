// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const EXTERIOR_VERTEX: u8 = 0;
pub const EXTERIOR_TEX_VERTEX: u8 = 1;
pub const EXTERIOR_TRIANGLE: u8 = 2;
pub const ROOM_CEILING_Z: f32 = 20.0;
pub const ROOM_CEILING_BUMP_Z: f32 = 18.0;
pub const ROOM_HEIGHTMAP_Z: f32 = 40.0;
pub const ROOM_HEIGHTMAP_SCALE: f32 = 0.00244140625; // ROOM_HEIGHTMAP_Z / 16384...  for the heightmap return function...
pub const ROOM_HEIGHTMAP_SIZE: i32 = 1024; // Heightmap is 2048x2048, 16 values per square foot
pub const ROOM_HEIGHTMAP_PRECISION: f32 = 4.0; // Each foot of room is sampled this many times (square for a square foot)
pub const ROOM_HEIGHTMAP_BIAS: f32 = 0.125; // Should be 0.5/precision...  Used to help out with rounding...
pub const ROOM_HEIGHTMAP_BORDER: i16 = 64; // Size of border on any side...
pub const ROOM_PIT_HIGH_LEVEL: f32 = -14.0;
pub const ROOM_PIT_HURT_LEVEL: f32 = -28.0;
pub const ROOM_PIT_LOW_LEVEL: f32 = -30.0;
pub const ONE_OVER_512: f32 = 0.001953125;
pub const ONE_OVER_256: f32 = 0.00390625;
pub const MAX_ROOM_TEXTURE: u16 = 32;
pub const WALL_TEXTURE_SCALE: f32 = 0.050; // Wall texture repeats every 20ft...
pub const MINIMUM_WALL_LENGTH: f32 = 0.2500; // Don't allow short walls...
pub const ROOM_WALL_FLAG_LOW_NORMAL_WALL: u8 = 0;
pub const ROOM_WALL_FLAG_LOW_NO_TRIM_WALL: u8 = 1;
pub const ROOM_WALL_FLAG_LOW_NO_WALL: u8 = 2;
pub const ROOM_WALL_FLAG_LOW_DOOR: u8 = 3;
pub const ROOM_WALL_FLAG_LOW_SHUTTER: u8 = 4;
pub const ROOM_WALL_FLAG_LOW_PASSAGE: u8 = 5;
pub const ROOM_WALL_FLAG_LOW_BOSS_DOOR: u8 = 6;
pub const ROOM_WALL_FLAG_LOW_CRACKED_DOOR: u8 = 7;
pub const ROOM_WALL_FLAG_LOW_SECRET_DOOR: u8 = 8;
pub const ROOM_TEXTURE_FLAG_NOLINE: u8 = 1;
pub const ROOM_TEXTURE_FLAG_NOHEIGHT: u8 = 2;
pub const ROOM_TEXTURE_FLAG_FLOORTEX: u8 = 4;
pub const ROOM_TEXTURE_FLAG_NODRAW: u8 = 8;
pub const ROOM_TEXTURE_FLAG_ALPHATRANS: u8 = 16;
pub const ROOM_TEXTURE_FLAG_NOSHADOW: u8 = 32;
pub const ROOM_TEXTURE_FLAG_PAPERDOLL: u8 = 64;
pub const ROOM_TEXTURE_FLAG_SMOOTH: u8 = 128;
pub const MAX_ROOM_WELDABLE_VERTEX: u16 = 128;
pub const ROOM_WELDABLE_DISTANCE_TOLERANCE: f32 = 100.0; // Square of actual distance tolerance...
pub const MAX_DDD_WELDABLE_VERTEX: u16 = 128;
pub const MAX_ROOM_SELECT: u16 = 8192;
pub const MAX_ROOM_WAYPOINT: u8 = 128;
pub const WAYPOINT_NOT_TRAVERSED: u8 = 0;
pub const WAYPOINT_BECOME_ACTIVE: u8 = 1;
pub const WAYPOINT_ACTIVE: u8 = 2;
pub const WAYPOINT_TRAVERSED: u8 = 3;
pub const SCREEN_FORE_SCALE: f32 = -ZNEAR;
pub const HARDPLOPPER_FENCE: u8 = 0;
pub const HARDPLOPPER_STAIRS: u8 = 1;
pub const HARDPLOPPER_LEDGE: u8 = 2;
pub const HARDPLOPPER_LEDGE_LOOP: u8 = 3;
pub const HARDPLOPPER_DECAL: u8 = 4;
pub const HARDPLOPPER_PAVEMENT: u8 = 5;
pub const HARDPLOPPER_BORDER: u8 = 6;
pub const HARDPLOPPER_MINE: u8 = 7;
pub const MAX_ROOM_COPY_VERTEX: u16 = 5000;
pub const MAX_ROOM_COPY_TRIANGLE: u32 = 5000;
pub const ROOM_WORKMODE_VERTEX: u8 = 0;
pub const ROOM_WORKMODE_WAYPOINT: u8 = 1;
pub const ROOM_WORKMODE_BRIDGE: u8 = 2;
pub const ROOM_WORKMODE_OBJECT: u8 = 3;

pub struct RoomState {
    pub global_room_changed: bool,
    pub global_num_vertex: u16,
    pub global_num_tex_vertex: u16,
    pub global_num_triangle: u16,
    pub global_room_active_group: u16,
    pub room_weldable_vertex_list: [u16; 128],
    pub room_weldable_vertex_segment: [u16; 128],
    pub room_weldable_intersection_info: [[f32; 7]; 128],
    pub num_room_weldable_vertex: u16,
    pub ddd_vertex_translation: [u16; 128],
    pub ddd_vertex_percent: [f32; 128],
    pub plopping_bridge: bool,
    pub room_select_num: u16,
    pub room_select_list: [u16; 8192],
    pub room_select_index: u16,
    pub room_select_flag: [u16; 8192],
    pub room_select_axes: [u8; 8192],
    pub room_autotrim_select_count: [u16; 3],
    pub room_waypoint_traversed: [u8; 128],
    pub room_waypoint_initial: [u8; 128],
    pub room_waypoint_distance: [f32; 128],
    pub global_new_tex_vertex: u16,
    pub autotrim_length: f32,
    pub autotrim_offset: f32,
    pub autotrim_scaling: f32,
    pub global_room_active_object: u16,
    pub global_room_active_object_data: Ptr,
    pub num_room_copy_vertex: u32,
    pub num_room_copy_triangle: u32,
    pub room_copy_vertex_original: [u16; 5000],
    pub room_copy_triangle_texture: [u16; 5000],
    pub room_editor_texture: [u32; 32],
    /// = WATER_TYPE_WATER;
    pub room_water_type: u8,
    /// = 0;
    pub room_metal_box_item: u8,
    /// = -2.0f;
    pub room_water_level: f32,
}

impl Default for RoomState {
    fn default() -> Self {
        Self {
            global_room_changed: false,
            global_num_vertex: 0,
            global_num_tex_vertex: 0,
            global_num_triangle: 0,
            global_room_active_group: 0,
            room_weldable_vertex_list: [0; 128],
            room_weldable_vertex_segment: [0; 128],
            room_weldable_intersection_info: [[0.0; 7]; 128],
            num_room_weldable_vertex: 0,
            ddd_vertex_translation: [0; 128],
            ddd_vertex_percent: [0.0; 128],
            plopping_bridge: false,
            room_select_num: 0,
            room_select_list: [0; 8192],
            room_select_index: 0,
            room_select_flag: [0; 8192],
            room_select_axes: [0; 8192],
            room_autotrim_select_count: [0; 3],
            room_waypoint_traversed: [0; 128],
            room_waypoint_initial: [0; 128],
            room_waypoint_distance: [0.0; 128],
            global_new_tex_vertex: 0,
            autotrim_length: 0.0,
            autotrim_offset: 0.0,
            autotrim_scaling: WALL_TEXTURE_SCALE,
            global_room_active_object: 0,
            global_room_active_object_data: NULL,
            num_room_copy_vertex: 0,
            num_room_copy_triangle: 0,
            room_copy_vertex_original: [0; 5000],
            room_copy_triangle_texture: [0; 5000],
            room_editor_texture: [0; 32],
            room_water_type: WATER_TYPE_WATER,
            room_metal_box_item: 0,
            room_water_level: -2.0,
        }
    }
}

impl Game {
    /// Adds an item to the selection list...
    pub fn room_select_add(&mut self, item: u16, item_xyz: Ptr, axes: u8) {
        if self.room.room_select_num < MAX_ROOM_SELECT {
            self.room.room_select_list[self.room.room_select_num as usize] = item;
            if axes > 0 {
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + self.room.room_select_num as u32 * 12,
                    self.sdf_read_unsigned_short(item_xyz) as i16 as f32 * ONE_OVER_256,
                );
            }
            if axes > 1 {
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + self.room.room_select_num as u32 * 12 + 4,
                    self.sdf_read_unsigned_short(item_xyz + 2) as i16 as f32 * ONE_OVER_256,
                );
            }
            if axes > 2 {
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + self.room.room_select_num as u32 * 12 + 8,
                    self.sdf_read_unsigned_short(item_xyz + 4) as i16 as f32 * ONE_OVER_256,
                );
            }
            self.mem.set_u32(ROOM_SELECT_DATA + self.room.room_select_num as u32 * 4, item_xyz);
            self.room.room_select_axes[self.room.room_select_num as usize] = axes;
            self.room.room_select_flag[self.room.room_select_num as usize] = 0;
            self.room.room_select_num += 1;
        }
    }

    /// Returns TRUE if the given item has already been added to the selection list.
    /// Also sets room_select_index to the index of that item.
    pub fn room_select_inlist(&mut self, item: u16) -> bool {
        for i in 0..self.room.room_select_num {
            if self.room.room_select_list[i as usize] == item {
                self.room.room_select_index = i;
                return true;
            }
        }
        self.room.room_select_index = 0;
        false
    }

    /// Removes an item from the selection list
    pub fn room_select_remove(&mut self, mut item: u16) {
        if item < self.room.room_select_num {
            while (item as i32) < self.room.room_select_num as i32 - 1 {
                self.room.room_select_list[item as usize] = self.room.room_select_list[item as usize + 1];
                self.mem
                    .set_f32(ROOM_SELECT_XYZ + item as u32 * 12, self.mem.f32(ROOM_SELECT_XYZ + item as u32 * 12 + 12));
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + item as u32 * 12 + 4,
                    self.mem.f32(ROOM_SELECT_XYZ + item as u32 * 12 + 12 + 4),
                );
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + item as u32 * 12 + 8,
                    self.mem.f32(ROOM_SELECT_XYZ + item as u32 * 12 + 12 + 8),
                );
                self.mem
                    .set_u32(ROOM_SELECT_DATA + item as u32 * 4, self.mem.u32(ROOM_SELECT_DATA + item as u32 * 4 + 4));
                self.room.room_select_axes[item as usize] = self.room.room_select_axes[item as usize + 1];
                self.room.room_select_flag[item as usize] = self.room.room_select_flag[item as usize + 1];
                item += 1;
            }
            self.room.room_select_num -= 1;
        }
    }

    /// Reloads xyz values from actual data
    pub fn room_select_update_xyz(&mut self) {
        for i in 0..self.room.room_select_num {
            let axes = self.room.room_select_axes[i as usize];
            if axes > 0 {
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + i as u32 * 12,
                    self.sdf_read_unsigned_short(self.mem.u32(ROOM_SELECT_DATA + i as u32 * 4)) as i16 as f32
                        * ONE_OVER_256,
                );
            }
            if axes > 1 {
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + i as u32 * 12 + 4,
                    self.sdf_read_unsigned_short(self.mem.u32(ROOM_SELECT_DATA + i as u32 * 4) + 2) as i16 as f32
                        * ONE_OVER_256,
                );
            }
            if axes > 2 {
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + i as u32 * 12 + 8,
                    self.sdf_read_unsigned_short(self.mem.u32(ROOM_SELECT_DATA + i as u32 * 4) + 4) as i16 as f32
                        * ONE_OVER_256,
                );
            }
        }
    }

    /// This function clears the list of yet-to-be-welded vertices in the room...
    /// log_message("INFO:   Cleared room weldable list");
    pub fn room_weldable_vertex_clear(&mut self) {
        self.room.num_room_weldable_vertex = 0;
    }

    /// This function adds a vertex to the list of yet-to-be-welded vertices in the room...
    /// Segment tells us which wall segment it's in...
    pub fn room_weldable_vertex_add(&mut self, vertex: u16, segment: u16, intersection_info: Ptr) {
        if self.room.num_room_weldable_vertex < MAX_ROOM_WELDABLE_VERTEX {
            self.room.room_weldable_vertex_list[self.room.num_room_weldable_vertex as usize] = vertex;
            self.room.room_weldable_vertex_segment[self.room.num_room_weldable_vertex as usize] = segment;
            self.room.room_weldable_intersection_info[self.room.num_room_weldable_vertex as usize][0] =
                self.mem.f32(intersection_info); // Start x
            self.room.room_weldable_intersection_info[self.room.num_room_weldable_vertex as usize][1] =
                self.mem.f32(intersection_info + 4); // Start y
            self.room.room_weldable_intersection_info[self.room.num_room_weldable_vertex as usize][2] =
                self.mem.f32(intersection_info + 8); // Vector x
            self.room.room_weldable_intersection_info[self.room.num_room_weldable_vertex as usize][3] =
                self.mem.f32(intersection_info + 12); // Vector y
            self.room.room_weldable_intersection_info[self.room.num_room_weldable_vertex as usize][4] =
                self.mem.f32(intersection_info + 16); // Vertex x in model
            self.room.room_weldable_intersection_info[self.room.num_room_weldable_vertex as usize][5] =
                self.mem.f32(intersection_info + 20); // Vertex y in model
            self.room.room_weldable_intersection_info[self.room.num_room_weldable_vertex as usize][6] =
                self.mem.f32(intersection_info + 24); // Vertex z in model
            self.room.num_room_weldable_vertex += 1;
        }
    }

    /// This function removes a vertex from the list of yet-to-be-welded vertices in the room...
    pub fn room_weldable_vertex_remove(&mut self, vertex: u16) {
        let mut i: u16 = 0;
        while i < self.room.num_room_weldable_vertex {
            if self.room.room_weldable_vertex_list[i as usize] == vertex {
                // We found the one we're lookin' for...
                self.room.num_room_weldable_vertex -= 1;
                while i < self.room.num_room_weldable_vertex {
                    self.room.room_weldable_vertex_list[i as usize] =
                        self.room.room_weldable_vertex_list[i as usize + 1];
                    self.room.room_weldable_vertex_segment[i as usize] =
                        self.room.room_weldable_vertex_segment[i as usize + 1];
                    self.room.room_weldable_intersection_info[i as usize][0] =
                        self.room.room_weldable_intersection_info[i as usize + 1][0];
                    self.room.room_weldable_intersection_info[i as usize][1] =
                        self.room.room_weldable_intersection_info[i as usize + 1][1];
                    self.room.room_weldable_intersection_info[i as usize][2] =
                        self.room.room_weldable_intersection_info[i as usize + 1][2];
                    self.room.room_weldable_intersection_info[i as usize][3] =
                        self.room.room_weldable_intersection_info[i as usize + 1][3];
                    self.room.room_weldable_intersection_info[i as usize][4] =
                        self.room.room_weldable_intersection_info[i as usize + 1][4];
                    self.room.room_weldable_intersection_info[i as usize][5] =
                        self.room.room_weldable_intersection_info[i as usize + 1][5];
                    self.room.room_weldable_intersection_info[i as usize][6] =
                        self.room.room_weldable_intersection_info[i as usize + 1][6];
                    i += 1;
                }
            }
            i += 1;
        }
    }

    /// This function is a helper that handles a ddd plop into the room geometry...
    /// For pillars and stuff like that...
    /// Can add vertices, tex vertices, or triangles...
    /// Texture_list is a 4 value array telling which room texture to use for each model texture...
    /// Fore_xy is used to rotate the object...
    /// Function returns the next position for data to be written...
    pub fn room_ddd_plop_function(
        &mut self,
        function: u8,
        mut write: Ptr,
        ddd_file_start: Ptr,
        base_model: u8,
        texture_list: Ptr,
        position_xyz: Ptr,
        fore_xy: Ptr,
        pillar_stretch: bool,
    ) -> Ptr {
        // Read the DDD file to find our pointers and stuff...
        let mut ddd_file_data = ddd_file_start;
        let scale = self.sdf_read_unsigned_short(ddd_file_data) as f32 / DDD_SCALE_WEIGHT;
        ddd_file_data += 2;
        let flags = self.sdf_read_unsigned_short(ddd_file_data);
        ddd_file_data += 3;
        let num_base_model = self.mem[ddd_file_data];
        ddd_file_data += 7;
        if base_model >= num_base_model {
            return write;
        }
        if flags & DDD_EXTERNAL_BONE_FRAMES != 0 {
            // Skip weird stuff...
            ddd_file_data += 8;
        }
        let mut num_vertex: u16;
        let mut num_tex_vertex: u16;
        // Skip over base models that we're not using...
        for _i in 0..base_model as u16 {
            num_vertex = self.sdf_read_unsigned_short(ddd_file_data);
            ddd_file_data += 2;
            num_tex_vertex = self.sdf_read_unsigned_short(ddd_file_data);
            ddd_file_data += 2;
            let num_joint = self.sdf_read_unsigned_short(ddd_file_data);
            ddd_file_data += 2;
            let num_bone = self.sdf_read_unsigned_short(ddd_file_data);
            ddd_file_data += 2;
            ddd_file_data += 9 * num_vertex as u32;
            ddd_file_data += 4 * num_tex_vertex as u32;
            // Skip over the triangle lists...
            for _j in 0..MAX_DDD_TEXTURE {
                let mode = self.mem[ddd_file_data];
                ddd_file_data += 1;
                if mode != 0 {
                    ddd_file_data += 2;
                    let num_primitive = self.sdf_read_unsigned_short(ddd_file_data);
                    ddd_file_data += 2;
                    ddd_file_data += num_primitive as u32 * 12;
                }
            }
            ddd_file_data += num_joint as u32;
            ddd_file_data += 5 * num_bone as u32;
        }
        num_vertex = self.sdf_read_unsigned_short(ddd_file_data);
        ddd_file_data += 2;
        num_tex_vertex = self.sdf_read_unsigned_short(ddd_file_data);
        ddd_file_data += 6;
        // Important stuff should now be ready (ddd_file_data, num_vertex, num_tex_vertex)...
        // Handle the vertex add function...
        if function == EXTERIOR_VERTEX {
            // For each vertex of base model...
            for _i in 0..num_vertex {
                // Find location of vertex in room (translation & scaling and rotation & stuff)
                let mut x = self.sdf_read_unsigned_short(ddd_file_data) as i16 as f32 * scale;
                ddd_file_data += 2;
                let mut y = self.sdf_read_unsigned_short(ddd_file_data) as i16 as f32 * scale;
                ddd_file_data += 2;
                let mut z = self.sdf_read_unsigned_short(ddd_file_data) as i16 as f32 * scale;
                ddd_file_data += 5;
                let lighting_multiplier: u8 = 255;

                // Then do the rotation...
                {
                    let temp = self.mem.f32(fore_xy + 4) * x - -self.mem.f32(fore_xy) * y;
                    y = -self.mem.f32(fore_xy) * x + self.mem.f32(fore_xy + 4) * y;
                    x = temp;
                }

                // Offset translation...
                x += self.mem.f32(position_xyz);
                y += self.mem.f32(position_xyz + 4);
                if pillar_stretch && z > 8.0 {
                    // Do thing for pillars to make 'em reach ceiling...
                    z = z + ROOM_CEILING_Z - 16.0;
                } else {
                    // Normal z offset...
                    z += self.mem.f32(position_xyz + 8);
                }

                // Add the new vertex
                self.mem.set_f32(write, x);
                write += 4;
                self.mem.set_f32(write, y);
                write += 4;
                self.mem.set_f32(write, z);
                write += 4;
                self.mem.set_f32(write, 0.0);
                write += 4;
                self.mem.set_f32(write, 0.0);
                write += 4;
                self.mem.set_f32(write, 0.0);
                write += 4;
                self.mem[write] = lighting_multiplier;
                write += 1; // Lighting multiplier (for pits and random variety)
                self.mem[write] = lighting_multiplier;
                write += 1; // Final lighting value (generated every draw cycle)
                self.room.global_num_vertex += 1;
            }
        } else {
            // Skip the vertices of the DDD file...
            ddd_file_data += 9 * num_vertex as u32;
        }

        // Handle the tex vertex add function...
        if function == EXTERIOR_TEX_VERTEX {
            // For each tex vertex of base model
            for _i in 0..num_tex_vertex {
                // Figger the tex vertex position...  Position may be modified later by triangle adds...
                let x = self.sdf_read_unsigned_short(ddd_file_data) as i16 as f32 * ONE_OVER_256;
                ddd_file_data += 2;
                let y = self.sdf_read_unsigned_short(ddd_file_data) as i16 as f32 * ONE_OVER_256;
                ddd_file_data += 2;
                // Add a new tex vertex...
                self.mem.set_f32(write, x);
                write += 4;
                self.mem.set_f32(write, y);
                write += 4;
                self.mem.set_f32(write, 0.0);
                write += 4;
                self.mem.set_f32(write, 0.0);
                write += 4;
                self.mem.set_f32(write, 0.0);
                write += 4;
                self.mem[write] = 255;
                write += 1; // Lighting multiplier (for pits and random variety)
                self.mem[write] = 0;
                write += 1; // Final lighting value (generated every draw cycle)
                self.room.global_num_tex_vertex += 1;
            }
        } else {
            // Skip over the tex vertices in the DDD file...
            ddd_file_data += 4 * num_tex_vertex as u32;
        }

        // Handle the triangle add function...
        if function == EXTERIOR_TRIANGLE {
            // For each texture of base model
            for i in 0..MAX_DDD_TEXTURE {
                // Is texture on?
                let mode = self.mem[ddd_file_data];
                ddd_file_data += 1;
                if mode != 0 {
                    // Skip flags, skip alpha...
                    ddd_file_data += 2;

                    // For each triangle of texture...
                    let num_primitive = self.sdf_read_unsigned_short(ddd_file_data);
                    ddd_file_data += 2;
                    for _j in 0..num_primitive {
                        // Setup some of the room triangle data (old DDD stripper format)
                        self.mem.set_u16(write, 0);
                        write += 2; // 0  Number of neighboring triangles (never more than 8)
                        self.mem.set_u16(write, 65535);
                        write += 2; // 2  Neighbor 0
                        self.mem.set_u16(write, 65535);
                        write += 2; // 4  Neighbor 1
                        self.mem.set_u16(write, 65535);
                        write += 2; // 6  Neighbor 2
                        self.mem.set_u16(write, 65535);
                        write += 2; // 8  Neighbor 3
                        self.mem.set_u16(write, 65535);
                        write += 2; // 10  Neighbor 4
                        self.mem.set_u16(write, 65535);
                        write += 2; // 12  Neighbor 5
                        self.mem.set_u16(write, 65535);
                        write += 2; // 14  Neighbor 6
                        self.mem.set_u16(write, 65535);
                        write += 2; // 16  Neighbor 7

                        // For each point in triangle...
                        for _k in 0..3u16 {
                            // Read the vertex and the tex vertex from the ddd file...
                            let new_vertex = self.sdf_read_unsigned_short(ddd_file_data) + self.room.global_num_vertex;
                            ddd_file_data += 2;
                            let new_tex_vertex =
                                self.sdf_read_unsigned_short(ddd_file_data) + self.room.global_num_tex_vertex;
                            ddd_file_data += 2;
                            // Add info to room triangle data (not in strips at this point)
                            self.mem.set_u16(write, new_vertex); // 18, 20, 22  Vertex 0, 1, 2
                            self.mem.set_u16(write + 6, new_tex_vertex); // 24, 26, 28  Tex Vertex 0, 1, 2
                            write += 2;
                        }

                        // Finish writing this triangle...
                        write += 6;
                        self.mem[write] = self.mem[texture_list + i as u32];
                        write += 1; // 30  Texture to use for triangle
                        self.mem[write] = 0;
                        write += 1; // 31  Triangle used somewhere
                        self.room.global_num_triangle += 1;
                    }
                }
            }
            // Accumulate our number of vertices/tex vertices (triangle adds need to simulate vertex/tex vertex adds too...)
            self.room.global_num_vertex += num_vertex;
            self.room.global_num_tex_vertex += num_tex_vertex;
        }
        write
    }

    /// This is a wrapper for plopping all of the room's DDD models into it's geometry...
    /// Handles pillars at wall intersection points and DDD's in the object group info...
    /// Data is the start of the uncompressed room data...
    pub fn room_plop_all_function(
        &mut self,
        function: u8,
        mut write: Ptr,
        _data: Ptr,
        srf_file: Ptr,
        _ddd_wall_door_file: Ptr,
        mut object_group: u16,
        rotation: u16,
    ) -> Ptr {
        let stack = self.mem.enter();
        let vertex_xyz = self.mem.alloca(12); // [f32; 3]
        let distance_xyz = self.mem.alloca(12); // [f32; 3]
        let texture_list = self.mem.alloca(4); // [u8; 4]

        // Find our pointers...

        //    // Build the texture list...
        //    // Do all the wall pillars...
        // Now plop all of the DDD objects in the object group...
        // Find the rotation info...
        let x: f32 = 0.0;
        let y: f32 = 0.0;
        let z: f32 = 0.0;
        let mut angle = rotation as f32 * (2.0 * PI / 65536.0);
        let sine = sin(angle);
        let cosine = cos(angle);

        // Read the object group data...
        let mut object_group_data = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_OBJECT_GROUP_OFFSET);
        let num_group = self.sdf_read_unsigned_short(object_group_data);
        object_group_data += 2;
        let mut num_object: u16;
        let mut temp_xyz: [f32; 3] = [0.0; 3];
        if num_group > 0 {
            // Make sure the object group is valid...
            object_group %= num_group;

            // Skip through data to get to the current group...
            for _i in 0..object_group {
                num_object = self.sdf_read_unsigned_short(object_group_data);
                object_group_data += 2;
                object_group_data += 22 * num_object as u32;
            }

            // Go through each object lookin' for .DDD's...
            num_object = self.sdf_read_unsigned_short(object_group_data);
            object_group_data += 2;
            for _i in 0..num_object {
                // Make sure we've got a null terminated string for the filename...
                self.mem[object_group_data + 12] = 0;
                let length = self.mem.strlen(object_group_data) as u16;
                if length > 4 {
                    // Is it a .DDD file?
                    if self.mem[object_group_data + (length as u32 - 1)] == b'D'
                        && self.mem[object_group_data + (length as u32 - 2)] == b'D'
                        && self.mem[object_group_data + (length as u32 - 3)] == b'D'
                        && self.mem[object_group_data + (length as u32 - 4)] == b'.'
                    {
                        // Find the spawn coordinates...
                        {
                            temp_xyz[X] =
                                self.sdf_read_unsigned_short(object_group_data + 16) as i16 as f32 * ONE_OVER_256;
                            temp_xyz[Y] =
                                self.sdf_read_unsigned_short(object_group_data + 18) as i16 as f32 * ONE_OVER_256;
                            temp_xyz[Z] =
                                self.sdf_read_unsigned_short(object_group_data + 20) as i16 as f32 * ONE_OVER_256;
                            self.mem.set_f32(vertex_xyz, cosine * temp_xyz[X] - sine * temp_xyz[Y] + x);
                            self.mem.set_f32(vertex_xyz + 4, sine * temp_xyz[X] + cosine * temp_xyz[Y] + y);
                            self.mem.set_f32(vertex_xyz + 8, temp_xyz[Z] + z);
                        }

                        // Find the file...
                        self.mem[object_group_data + (length as u32 - 4)] = 0;
                        let mut model_data = self.sdf_find_filetype(object_group_data, SDF_FILE_IS_DDD);
                        self.mem[object_group_data + (length as u32 - 4)] = b'.';
                        if model_data != NULL {
                            model_data = self.sdf_index_get_data(model_data);
                            // Build the texture list...
                            self.mem[texture_list] = 16 + (self.mem[object_group_data + 13] >> 4);
                            self.mem[texture_list + 1] = 16 + (self.mem[object_group_data + 13] & 15);
                            self.mem[texture_list + 2] = 16 + (self.mem[object_group_data + 14] >> 4);
                            self.mem[texture_list + 3] = 16 + (self.mem[object_group_data + 14] & 15);
                            angle = (rotation + ((self.mem[object_group_data + 15] as u16) << 8)) as f32
                                * (2.0 * PI / 65536.0);
                            self.mem.set_f32(distance_xyz, -sin(angle));
                            self.mem.set_f32(distance_xyz + 4, cos(angle));
                            write = self.room_ddd_plop_function(
                                function,
                                write,
                                model_data,
                                0,
                                texture_list,
                                vertex_xyz,
                                distance_xyz,
                                false,
                            );
                        }
                    }
                }
                object_group_data += 22;
            }
        }

        // Get back to the main decompression stuff...
        self.mem.leave(stack);
        write
    }

    /// This function is a helper that handles a wall segment between two specific vertices...
    /// Can add vertices, tex vertices, or triangles...  Must have setup weldable data
    /// (read through DDD file) before calling...
    /// Function returns the next position for data to be written...
    pub fn room_wall_segment_function(
        &mut self,
        function: u8,
        srf_file: Ptr,
        mut write: Ptr,
        vertex_data: Ptr,
        tex_vertex_data: Ptr,
        segment: u16,
        num_segment: u16,
        vertex: u16,
        last_vertex: u16,
        ddd_wall_door_file: Ptr,
        base_model: u8,
        wall_texture_offset: f32,
        wall_texture_scale: f32,
        rotation: u16,
    ) -> Ptr {
        let stack = self.mem.enter();
        let vector_xyz = self.mem.alloca(12); // [f32; 3]
        let normal_xyz = self.mem.alloca(12); // [f32; 3]
        let distance_xyz = self.mem.alloca(12); // [f32; 3]
        let intersection_info = self.mem.alloca(28); // [f32; 7]

        let angle = rotation as f32 * (-2.0 * PI / 65536.0);
        let sine = sin(angle);
        let cosine = cos(angle);

        // Do some error checks...
        let read = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_VERTEX_OFFSET);
        let mut num_vertex = self.sdf_read_unsigned_short(read);
        if vertex >= num_vertex || last_vertex >= num_vertex {
            log!(
                "ERROR:    Room_wall_segment_function():  Invalid vertex or last vertex ({} or {}) (num vertex is {})",
                vertex,
                last_vertex,
                num_vertex
            );
            self.mem.leave(stack);
            return write;
        }
        let mut vertex_xyz: [f32; 3] = [0.0; 3];

        // Find the positions of the two vertices that the segment lies between...
        vertex_xyz[X] = self.mem.f32(vertex_data + 26 * vertex as u32);
        vertex_xyz[Y] = self.mem.f32(vertex_data + 26 * vertex as u32 + 4);
        vertex_xyz[Z] = self.mem.f32(vertex_data + 26 * vertex as u32 + 8);
        let mut last_vertex_xyz: [f32; 3] = [0.0; 3];
        last_vertex_xyz[X] = self.mem.f32(vertex_data + 26 * last_vertex as u32);
        last_vertex_xyz[Y] = self.mem.f32(vertex_data + 26 * last_vertex as u32 + 4);
        last_vertex_xyz[Z] = self.mem.f32(vertex_data + 26 * last_vertex as u32 + 8);
        // Find the vector from the last vertex to the current one...
        self.mem.set_f32(vector_xyz, vertex_xyz[X] - last_vertex_xyz[X]);
        self.mem.set_f32(vector_xyz + 4, vertex_xyz[Y] - last_vertex_xyz[Y]);
        self.mem.set_f32(vector_xyz + 8, 0.0);
        let segment_length = self.vector_length(vector_xyz);
        if segment_length < MINIMUM_WALL_LENGTH {
            self.mem.leave(stack);
            return write;
        }
        self.mem.set_f32(vector_xyz + 8, vertex_xyz[Z] - last_vertex_xyz[Z]);
        // Find the normal to that vector (wall segment)...
        self.mem.set_f32(distance_xyz, 0.0);
        self.mem.set_f32(distance_xyz + 4, 0.0);
        self.mem.set_f32(distance_xyz + 8, 1.0);
        self.cross_product(vector_xyz, distance_xyz, normal_xyz);
        let mut distance = self.vector_length(normal_xyz);
        if distance > 0.0001 {
            self.mem.set_f32(normal_xyz, self.mem.f32(normal_xyz) / distance);
            self.mem.set_f32(normal_xyz + 4, self.mem.f32(normal_xyz + 4) / distance);
        }

        // And scale the vector by 1/32...  (because wall DDD's are 32ft long...)
        self.mem.set_f32(vector_xyz, self.mem.f32(vector_xyz) * 0.03125); // 0.0625f;
        self.mem.set_f32(vector_xyz + 4, self.mem.f32(vector_xyz + 4) * 0.03125); // 0.0625f;
        self.mem.set_f32(vector_xyz + 8, self.mem.f32(vector_xyz + 8) * 0.03125); // 0.0625f;
                                                                                  // LOLO
                                                                                  // Read the DDD File header, looking for the desired base model...
        let mut ddd_file_data = ddd_wall_door_file;
        let scale = self.sdf_read_unsigned_short(ddd_file_data) as f32 / DDD_SCALE_WEIGHT;
        ddd_file_data += 2;
        let mut flags = self.sdf_read_unsigned_short(ddd_file_data);
        ddd_file_data += 3;
        let num_base_model = self.mem[ddd_file_data];
        ddd_file_data += 7;
        if base_model >= num_base_model {
            log!("ERROR:    Room_wall_segment_function():  Invalid base model ({})", base_model);
            self.mem.leave(stack);
            return write;
        }
        if flags & DDD_EXTERNAL_BONE_FRAMES != 0 {
            // Skip weird stuff...
            ddd_file_data += 8;
        }
        let mut num_tex_vertex: u16;
        // Skip over all the base models we don't care about...
        for _i in 0..base_model as u16 {
            num_vertex = self.sdf_read_unsigned_short(ddd_file_data);
            ddd_file_data += 2;
            num_tex_vertex = self.sdf_read_unsigned_short(ddd_file_data);
            ddd_file_data += 2;
            let num_joint = self.sdf_read_unsigned_short(ddd_file_data);
            ddd_file_data += 2;
            let num_bone = self.sdf_read_unsigned_short(ddd_file_data);
            ddd_file_data += 2;
            // Skip over the vertices
            ddd_file_data += num_vertex as u32 * 9;
            // Skip over the tex vertices...
            ddd_file_data += 4 * num_tex_vertex as u32;
            // Skip over the triangle lists...
            for _j in 0..MAX_DDD_TEXTURE {
                let texture_mode = self.mem[ddd_file_data];
                ddd_file_data += 1;
                if texture_mode != 0 {
                    ddd_file_data += 2;
                    let num_primitive = self.sdf_read_unsigned_short(ddd_file_data);
                    ddd_file_data += 2;
                    ddd_file_data += num_primitive as u32 * 12;
                }
            }
            // Skip over the joints...
            ddd_file_data += num_joint as u32;
            // Skip over the bones...
            ddd_file_data += 5 * num_bone as u32;
        }
        // Figger the pointers & counts for our desired base model...
        // ddd_file_data should be at the start of our desired base model...
        num_vertex = self.sdf_read_unsigned_short(ddd_file_data);
        ddd_file_data += 2;
        num_tex_vertex = self.sdf_read_unsigned_short(ddd_file_data);
        ddd_file_data += 6;
        // ddd_file_data should now be at the start of the ddd vertices...
        if num_vertex >= MAX_DDD_WELDABLE_VERTEX {
            log!(
                "ERROR:    Room_wall_segment_function():  Too many vertices ({}) in base model {}",
                num_vertex,
                base_model
            );
            self.mem.leave(stack);
            return write;
        }

        // Handle the vertex add function...  (Also do for triangle add, to generate correct vertex translation lists...  For DDD vertex # to room vertex #...)
        if function == EXTERIOR_VERTEX || function == EXTERIOR_TRIANGLE {
            // For each vertex of base model...
            for i in 0..num_vertex {
                // Find location of vertex in room (translation & scaling and rotation & stuff)
                let mut x = self.sdf_read_unsigned_short(ddd_file_data) as i16 as f32 * scale;
                ddd_file_data += 2;
                let mut y = self.sdf_read_unsigned_short(ddd_file_data) as i16 as f32 * scale;
                ddd_file_data += 2;
                let mut z = self.sdf_read_unsigned_short(ddd_file_data) as i16 as f32 * scale;
                ddd_file_data += 5;
                if x < -15.90 {
                    x = -16.0;
                }
                if x > 15.90 {
                    x = 16.0;
                }
                self.mem.set_f32(intersection_info + 16, x);
                self.mem.set_f32(intersection_info + 20, y);
                self.mem.set_f32(intersection_info + 24, z);
                let mut lighting_multiplier: u8 = 255;
                // Fade out room exits...
                if y < -3.0 {
                    let temp = 255.0 + (y + 3.0) * 32.0;
                    if temp > 0.0 {
                        lighting_multiplier = temp as i32 as u8;
                    } else {
                        lighting_multiplier = 0;
                    }
                }

                // Do special thing to keep the door size consistant despite length of wall segment...
                // Is the vertex in the middle area of the model (area used for door)?
                // LOLO
                if x > -8.10 && x < 8.10 {
                    // Yup it is...  Scale it so that it remains same size when scaled later on...
                    x *= 32.0 / segment_length; // 16.0f/segment_length;
                }

                // LOLO
                x += 16.0; // Should range from 0.0 to 32.0...     x+=8.0f;  // Should range from 0.0 to 16.0...
                           // LOLO
                let percent = x * 0.03125; // 0.0625f;  // Should range from 0.0 to 1.0...
                let inverse = 1.0 - percent;

                // Then do z skew and ceiling...
                if z > 15.90 {
                    // High vertices in wall become our ceiling vertices...
                    z = ROOM_CEILING_Z;
                } else {
                    // Other vertices are skewed according to the start and stop
                    // positions of the wall segment...
                    z += vertex_xyz[Z] * percent + last_vertex_xyz[Z] * inverse;
                }

                // Then use vector_xyz and normal_xyz to do the rotation & scaling...
                self.mem.set_f32(distance_xyz, x * self.mem.f32(vector_xyz) - y * self.mem.f32(normal_xyz));
                self.mem.set_f32(distance_xyz + 4, x * self.mem.f32(vector_xyz + 4) - y * self.mem.f32(normal_xyz + 4));
                x = self.mem.f32(distance_xyz) + last_vertex_xyz[X];
                y = self.mem.f32(distance_xyz + 4) + last_vertex_xyz[Y];

                // Write our intersection info while we're at it...  (Better than welding...  I hope...)
                self.mem.set_f32(intersection_info, x);
                self.mem.set_f32(intersection_info + 4, y);
                self.mem.set_f32(intersection_info + 8, self.mem.f32(vector_xyz));
                self.mem.set_f32(intersection_info + 12, self.mem.f32(vector_xyz + 4));
                // Save the percent for this vertex...
                let mut welded_vertex = false;
                if i < MAX_DDD_WELDABLE_VERTEX {
                    self.room.ddd_vertex_percent[i as usize] = percent;
                    // If DDD vertex is weldable
                    // LOLO
                    if self.mem.f32(intersection_info + 16) < -15.90 || self.mem.f32(intersection_info + 16) > 15.90 {
                        // Check every distance to every vertex in room weldable list for smallest distance
                        let mut best_distance = ROOM_WELDABLE_DISTANCE_TOLERANCE;
                        let mut best_vertex: u16 = 65535;
                        for j in 0..self.room.num_room_weldable_vertex {
                            // Match adjacent wall segments...
                            if self.room.room_weldable_vertex_segment[j as usize] as i32
                                == (segment as i32 + 1) % num_segment as i32
                                || (self.room.room_weldable_vertex_segment[j as usize] as i32 + 1) % num_segment as i32
                                    == segment as i32
                            {
                                // Check model tolerance distance...
                                self.mem.set_f32(
                                    distance_xyz,
                                    self.mem.f32(intersection_info + 16)
                                        + self.room.room_weldable_intersection_info[j as usize][4],
                                );
                                self.mem.set_f32(
                                    distance_xyz + 4,
                                    self.mem.f32(intersection_info + 20)
                                        - self.room.room_weldable_intersection_info[j as usize][5],
                                );
                                self.mem.set_f32(
                                    distance_xyz + 8,
                                    self.mem.f32(intersection_info + 24)
                                        - self.room.room_weldable_intersection_info[j as usize][6],
                                );
                                distance = self.mem.f32(distance_xyz) * self.mem.f32(distance_xyz)
                                    + self.mem.f32(distance_xyz + 4) * self.mem.f32(distance_xyz + 4)
                                    + self.mem.f32(distance_xyz + 8) * self.mem.f32(distance_xyz + 8);
                                if distance < 0.01 {
                                    // Check actual in-world distance...
                                    let weld_xyz =
                                        vertex_data + self.room.room_weldable_vertex_list[j as usize] as u32 * 26;
                                    self.mem.set_f32(distance_xyz, x - self.mem.f32(weld_xyz));
                                    self.mem.set_f32(distance_xyz + 4, y - self.mem.f32(weld_xyz + 4));
                                    self.mem.set_f32(distance_xyz + 8, z - self.mem.f32(weld_xyz + 8));
                                    distance = self.mem.f32(distance_xyz) * self.mem.f32(distance_xyz)
                                        + self.mem.f32(distance_xyz + 4) * self.mem.f32(distance_xyz + 4)
                                        + self.mem.f32(distance_xyz + 8) * self.mem.f32(distance_xyz + 8);
                                    if distance < best_distance {
                                        best_distance = distance;
                                        best_vertex = self.room.room_weldable_vertex_list[j as usize];
                                    }
                                }
                            }
                        }
                        // If we found a match...
                        if best_vertex < 65535 {
                            // Weld the vertex to the vertex we found
                            welded_vertex = true;

                            // Modify the position of the old vertex...
                            if function == EXTERIOR_VERTEX {
                                // Only if we're actually addin' vertices...
                                let weld_xyz = vertex_data + best_vertex as u32 * 26;
                                self.mem.set_f32(weld_xyz, (self.mem.f32(weld_xyz) + x) * 0.5);
                                self.mem.set_f32(weld_xyz + 4, (self.mem.f32(weld_xyz + 4) + y) * 0.5);
                                self.mem.set_f32(weld_xyz + 8, (self.mem.f32(weld_xyz + 8) + z) * 0.5);
                                // Weld_xyz[X] and Weld_xyz[Y] are only used if intersection routine fails...
                                // !!!BAD!!!
                                // !!!BAD!!! This only kinda worked...  Seems like it gets outta whack when room is rotated though, so I got rid of it...
                                // !!!BAD!!!
                                // !!!BAD!!!
                                // !!!BAD!!!
                                // !!!BAD!!!
                            }

                            // Remove room vertex from weldable list
                            self.room_weldable_vertex_remove(best_vertex);

                            // Vertex Translation Number is number of vertex we welded to...
                            // So triangles can say, "Oh, DDD vertex 0 is room vertex 23"...
                            self.room.ddd_vertex_translation[i as usize] = best_vertex;
                        }
                    }
                }
                // If we didn't weld vertex...
                if !welded_vertex {
                    // Remember the vertex translation number...
                    // So triangles can say, "Oh, DDD vertex 0 is room vertex 23"...
                    let new_vertex = self.room.global_num_vertex;
                    self.room.ddd_vertex_translation[i as usize] = new_vertex;

                    // Add the new vertex
                    if function == EXTERIOR_VERTEX {
                        // Only if we're actually addin' vertices...
                        // Position...
                        self.mem.set_f32(write, x);
                        write += 4;
                        self.mem.set_f32(write, y);
                        write += 4;
                        self.mem.set_f32(write, z);
                        write += 4;

                        // Normal...
                        self.mem.set_f32(write, 0.0);
                        write += 4;
                        self.mem.set_f32(write, 0.0);
                        write += 4;
                        self.mem.set_f32(write, 0.0);
                        write += 4;

                        // Lighting info...
                        self.mem[write] = lighting_multiplier;
                        write += 1; // Lighting multiplier (for pits and random variety)
                        self.mem[write] = lighting_multiplier;
                        write += 1; // Final lighting value (generated every draw cycle)
                    }
                    self.room.global_num_vertex += 1;

                    // If DDD vertex is weldable
                    // LOLO
                    if self.mem.f32(intersection_info + 16) < -15.90 || self.mem.f32(intersection_info + 16) > 15.90 {
                        // Add the new vertex to the room weldable list
                        self.room_weldable_vertex_add(new_vertex, segment, intersection_info);
                    }
                }
            }
        } else {
            // Skip the vertices of the DDD file...
            ddd_file_data += 9 * num_vertex as u32;
        }

        // Handle the tex vertex add function...
        if function == EXTERIOR_TEX_VERTEX {
            // For each tex vertex of base model
            for _i in 0..num_tex_vertex {
                // Figger the tex vertex position...  Position may be modified later by triangle adds...
                let x = self.sdf_read_unsigned_short(ddd_file_data) as i16 as f32 * ONE_OVER_256;
                ddd_file_data += 2;
                let y = self.sdf_read_unsigned_short(ddd_file_data) as i16 as f32 * ONE_OVER_256;
                ddd_file_data += 2;
                // Add a new tex vertex...
                // Position...
                self.mem.set_f32(write, x);
                write += 4;
                self.mem.set_f32(write, y);
                write += 4;

                // Normal...
                self.mem.set_f32(write, 0.0);
                write += 4;
                self.mem.set_f32(write, 0.0);
                write += 4;
                self.mem.set_f32(write, 0.0);
                write += 4;

                // Lighting info...
                self.mem[write] = 255;
                write += 1; // Lighting multiplier (for pits and random variety)
                self.mem[write] = 0;
                write += 1; // Final lighting value (generated every draw cycle)

                self.room.global_num_tex_vertex += 1;
            }
        } else {
            // Skip over the tex vertices in the DDD file...
            ddd_file_data += 4 * num_tex_vertex as u32;
        }

        // Handle the triangle add function...  Also assigns tex vertex locations based on DDD texture flags...
        if function == EXTERIOR_TRIANGLE {
            // For each texture of base model
            for i in 0..MAX_DDD_TEXTURE {
                // Is texture on?
                let mode = self.mem[ddd_file_data];
                ddd_file_data += 1;
                if mode != 0 {
                    // Read flags, skip alpha...
                    flags = self.mem[ddd_file_data] as u16;
                    ddd_file_data += 2;

                    // For each triangle of texture...
                    let num_primitive = self.sdf_read_unsigned_short(ddd_file_data);
                    ddd_file_data += 2;
                    for _j in 0..num_primitive {
                        // Setup some of the room triangle data (old DDD stripper format)
                        self.mem.set_u16(write, 0);
                        write += 2; // 0  Number of neighboring triangles (never more than 8)
                        self.mem.set_u16(write, 65535);
                        write += 2; // 2  Neighbor 0
                        self.mem.set_u16(write, 65535);
                        write += 2; // 4  Neighbor 1
                        self.mem.set_u16(write, 65535);
                        write += 2; // 6  Neighbor 2
                        self.mem.set_u16(write, 65535);
                        write += 2; // 8  Neighbor 3
                        self.mem.set_u16(write, 65535);
                        write += 2; // 10  Neighbor 4
                        self.mem.set_u16(write, 65535);
                        write += 2; // 12  Neighbor 5
                        self.mem.set_u16(write, 65535);
                        write += 2; // 14  Neighbor 6
                        self.mem.set_u16(write, 65535);
                        write += 2; // 16  Neighbor 7

                        // For each point in triangle...
                        for _k in 0..3u16 {
                            // Read the vertex and the tex vertex from the ddd file...
                            let old_vertex = self.sdf_read_unsigned_short(ddd_file_data);
                            ddd_file_data += 2;
                            let new_vertex = self.room.ddd_vertex_translation[old_vertex as usize];
                            let new_tex_vertex =
                                self.sdf_read_unsigned_short(ddd_file_data) + self.room.global_num_tex_vertex;
                            ddd_file_data += 2;
                            // Add info to room triangle data (not in strips at this point)
                            self.mem.set_u16(write, new_vertex); // 18, 20, 22  Vertex 0, 1, 2
                            self.mem.set_u16(write + 6, new_tex_vertex); // 24, 26, 28  Tex Vertex 0, 1, 2
                            write += 2;

                            // Set tex vertex position from actual in-room vertex position...
                            if flags & RENDER_LIGHT_FLAG as u16 != 0 {
                                // X tex vertex location should come from vertex's distance along wall...
                                self.mem.set_f32(
                                    tex_vertex_data + 22 * new_tex_vertex as u32,
                                    segment_length
                                        * self.room.ddd_vertex_percent
                                            [(old_vertex & (MAX_DDD_WELDABLE_VERTEX - 1)) as usize]
                                        * wall_texture_scale
                                        + wall_texture_offset,
                                );
                            }
                            if flags & RENDER_COLOR_FLAG as u16 != 0 {
                                // Y tex vertex location should come from z height of vertex...
                                self.mem.set_f32(
                                    tex_vertex_data + 22 * new_tex_vertex as u32 + 4,
                                    self.mem.f32(vertex_data + 26 * new_vertex as u32 + 8) * -WALL_TEXTURE_SCALE,
                                );
                            }
                            if flags & RENDER_NOCULL_FLAG as u16 != 0 {
                                // X and Y tex vertex location should come from xy location of vertex...  Like floor...
                                // X and Y tex vertex location should come from xy location of vertex...  Like floor...
                                let tx = self.mem.f32(vertex_data + 26 * new_vertex as u32) * WALL_TEXTURE_SCALE;
                                let ty = self.mem.f32(vertex_data + 26 * new_vertex as u32 + 4) * WALL_TEXTURE_SCALE;
                                self.mem.set_f32(tex_vertex_data + 22 * new_tex_vertex as u32, cosine * tx - sine * ty);
                                self.mem
                                    .set_f32(tex_vertex_data + 22 * new_tex_vertex as u32 + 4, sine * tx + cosine * ty);
                            }
                        }

                        // Finish writing this triangle...
                        write += 6;
                        let mut texture_to_use = i as u8;
                        // Funky thing for making lower level doors use Floor2...
                        if texture_to_use == 0 && vertex_xyz[Z] < -3.0 && last_vertex_xyz[Z] < -3.0 {
                            texture_to_use = 7;
                        }
                        if flags & RENDER_PAPER_FLAG as u16 != 0 {
                            texture_to_use = 28;
                        }
                        self.mem[write] = texture_to_use;
                        write += 1; // 30  Texture to use for triangle
                        self.mem[write] = 0;
                        write += 1; // 31  Triangle used somewhere
                        self.room.global_num_triangle += 1;
                    }
                }
            }
            // Accumulate our number of tex vertices (triangle adds need to simulate tex vertex adds too...)
            self.room.global_num_tex_vertex += num_tex_vertex;
        }
        self.mem.leave(stack);
        write
    }

    /// This function goes around all of the exterior walls of a room, doing a specific
    /// operation as it goes.  Adds vertices, tex_vertices, or triangles at the given
    /// write position, and also increments the global numbers accordingly...
    /// vertex_data is the start of the uncompressed vertex locations (not num)
    /// Door_wall_list should be 5 bytes telling us which walls are used by doors (or
    /// 255 if not used)...  If door_wall_list is NULL, all doors are made active...
    /// Function returns the next position for data to be written...
    pub fn room_exterior_wall_function(
        &mut self,
        function: u8,
        srf_file: Ptr,
        mut write: Ptr,
        vertex_data: Ptr,
        tex_vertex_data: Ptr,
        ddd_wall_door_file: Ptr,
        door_wall_list: Ptr,
        rotation: u16,
    ) -> Ptr {
        let stack = self.mem.enter();
        let distance_xyz = self.mem.alloca(12); // [f32; 3]

        // Clear the list of weldable vertices...
        self.room_weldable_vertex_clear();

        // Find the total perimeter length of the room...
        let mut perimeter: f32 = 0.1;
        let mut read = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_EXTERIOR_WALL_OFFSET);
        let mut num_exterior_wall = self.sdf_read_unsigned_short(read);
        read += 2;
        let mut vertex = self.sdf_read_unsigned_short(read + 3 * num_exterior_wall as u32 - 3);
        let mut distance: f32;
        for _i in 0..num_exterior_wall {
            let last_vertex = vertex;
            vertex = self.sdf_read_unsigned_short(read);
            read += 3;
            self.mem.set_f32(distance_xyz, self.mem.f32(vertex_data + 26 * vertex as u32));
            self.mem.set_f32(distance_xyz + 4, self.mem.f32(vertex_data + 26 * vertex as u32 + 4));
            self.mem.set_f32(
                distance_xyz,
                self.mem.f32(distance_xyz) - self.mem.f32(vertex_data + 26 * last_vertex as u32),
            );
            self.mem.set_f32(
                distance_xyz + 4,
                self.mem.f32(distance_xyz + 4) - self.mem.f32(vertex_data + 26 * last_vertex as u32 + 4),
            );
            self.mem.set_f32(distance_xyz + 8, 0.0);
            distance = self.vector_length(distance_xyz);
            perimeter += distance;
        }
        let mut walls_we_can_fit = (perimeter * WALL_TEXTURE_SCALE) as i32 as u16;
        walls_we_can_fit += 1;
        let wall_texture_scale = walls_we_can_fit as f32 / perimeter;

        // Go around each exterior wall segment, doing whatever we were told to do...
        distance = 0.0;
        read = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_EXTERIOR_WALL_OFFSET);
        num_exterior_wall = self.sdf_read_unsigned_short(read);
        read += 2;
        vertex = self.sdf_read_unsigned_short(read + 3 * num_exterior_wall as u32 - 3);
        let mut found_door: bool;
        for i in 0..num_exterior_wall {
            let last_vertex = vertex;
            vertex = self.sdf_read_unsigned_short(read);
            read += 2;
            let door_flags = self.mem[read];
            read += 1;

            let mut wall_texture_offset = walls_we_can_fit as f32 * (distance / perimeter);
            wall_texture_offset = wall_texture_offset - wall_texture_offset as i32 as u16 as f32;
            self.mem.set_f32(distance_xyz, self.mem.f32(vertex_data + 26 * vertex as u32));
            self.mem.set_f32(distance_xyz + 4, self.mem.f32(vertex_data + 26 * vertex as u32 + 4));
            self.mem.set_f32(
                distance_xyz,
                self.mem.f32(distance_xyz) - self.mem.f32(vertex_data + 26 * last_vertex as u32),
            );
            self.mem.set_f32(
                distance_xyz + 4,
                self.mem.f32(distance_xyz + 4) - self.mem.f32(vertex_data + 26 * last_vertex as u32 + 4),
            );
            self.mem.set_f32(distance_xyz + 8, 0.0);
            distance += self.vector_length(distance_xyz);

            // Check if this segment might be a door...
            if door_wall_list != NULL {
                found_door = false;
                for j in 0..5u16 {
                    if self.mem[door_wall_list + j as u32] as u16 == i {
                        found_door = true;
                    }
                }
            } else {
                found_door = true;
            }

            // Do the function for each segment...
            if door_flags & 15 > ROOM_WALL_FLAG_LOW_NO_WALL && found_door {
                // Make a door hole...
                if door_flags & 15 == ROOM_WALL_FLAG_LOW_SECRET_DOOR {
                    // Secret door wallset type...  Model 4...
                    write = self.room_wall_segment_function(
                        function,
                        srf_file,
                        write,
                        vertex_data,
                        tex_vertex_data,
                        i,
                        num_exterior_wall,
                        vertex,
                        last_vertex,
                        ddd_wall_door_file,
                        4,
                        wall_texture_offset,
                        wall_texture_scale,
                        rotation,
                    );
                } else {
                    // Normal door wallset type...  Model 3...
                    write = self.room_wall_segment_function(
                        function,
                        srf_file,
                        write,
                        vertex_data,
                        tex_vertex_data,
                        i,
                        num_exterior_wall,
                        vertex,
                        last_vertex,
                        ddd_wall_door_file,
                        3,
                        wall_texture_offset,
                        wall_texture_scale,
                        rotation,
                    );
                }
            } else {
                if door_flags & 15 == ROOM_WALL_FLAG_LOW_NO_WALL {
                    // No wall wallset type...  Model 2...
                    write = self.room_wall_segment_function(
                        function,
                        srf_file,
                        write,
                        vertex_data,
                        tex_vertex_data,
                        i,
                        num_exterior_wall,
                        vertex,
                        last_vertex,
                        ddd_wall_door_file,
                        2,
                        wall_texture_offset,
                        wall_texture_scale,
                        rotation,
                    );
                } else {
                    if door_flags & 15 == ROOM_WALL_FLAG_LOW_NO_TRIM_WALL {
                        // No trim wall wallset type...  Model 1...
                        write = self.room_wall_segment_function(
                            function,
                            srf_file,
                            write,
                            vertex_data,
                            tex_vertex_data,
                            i,
                            num_exterior_wall,
                            vertex,
                            last_vertex,
                            ddd_wall_door_file,
                            1,
                            wall_texture_offset,
                            wall_texture_scale,
                            rotation,
                        );
                    } else {
                        // Normal wall wallset type...  Model 0...
                        write = self.room_wall_segment_function(
                            function,
                            srf_file,
                            write,
                            vertex_data,
                            tex_vertex_data,
                            i,
                            num_exterior_wall,
                            vertex,
                            last_vertex,
                            ddd_wall_door_file,
                            0,
                            wall_texture_offset,
                            wall_texture_scale,
                            rotation,
                        );
                    }
                }
            }
        }
        self.mem.leave(stack);
        write
    }

    /// float room_heightmap_height(unsigned char* data, float fx, float fy)
    /// {
    /// //  This function returns the height of the room at the desired xy position...
    /// //      data is the start of the uncompressed room data...
    /// signed short x, y, z;
    /// signed short* heightmap_data;
    /// // Read the room header to find where our heightmap data is...
    /// heightmap_data = ((signed short*) (data + (*((unsigned int*) (data+SRF_HEIGHTMAP_OFFSET)))));
    /// // Offset into the heightmap...
    /// x = (((signed short) ((fx*ROOM_HEIGHTMAP_PRECISION) + (ROOM_HEIGHTMAP_SIZE>>1))) & (ROOM_HEIGHTMAP_SIZE-1));
    /// y = (((signed short) ((fy*ROOM_HEIGHTMAP_PRECISION) + (ROOM_HEIGHTMAP_SIZE>>1))) & (ROOM_HEIGHTMAP_SIZE-1));
    /// // Read the value...
    /// z = (*(heightmap_data+(y*ROOM_HEIGHTMAP_SIZE)+x));
    /// // Convert the value (signed short) into our final height value (float)
    /// return (z*ROOM_HEIGHTMAP_SCALE);
    /// }
    /// Wrapper for macro above...  So I can call in weird places...
    pub fn room_heightmap_height_slow(&self, data: Ptr, x: f32, y: f32) -> f32 {
        self.room_heightmap_height(data, x, y)
    }

    /// This function clears out the heightmap to all 32767 (very high)...
    pub fn room_heightmap_clear(&mut self, mut heightmap_data: Ptr) {
        for _y in 0..ROOM_HEIGHTMAP_SIZE as u16 {
            for _x in 0..ROOM_HEIGHTMAP_SIZE as u16 {
                self.mem.set_i16(heightmap_data, 32767);
                heightmap_data += 2;
            }
        }
    }

    /// This function draws a triangle into the heightmap, given three in-room vertex coordinates...
    /// Coordinates are converted into heightmap coordinates, then drawn with a z-buffer type
    /// thing (so only the highest value is in the final heightmap)...
    pub fn room_heightmap_triangle(&mut self, heightmap_data: Ptr, fa_xyz: Ptr, fb_xyz: Ptr, fc_xyz: Ptr) {
        // Sort the vertices by increasing y value...
        let mut a_order: u8 = 0;
        let mut b_order: u8 = 0;
        let mut c_order: u8 = 0;
        if self.mem.f32(fb_xyz + 4) < self.mem.f32(fa_xyz + 4) {
            a_order += 1;
        } else {
            b_order += 1;
        }
        if self.mem.f32(fc_xyz + 4) < self.mem.f32(fa_xyz + 4) {
            a_order += 1;
        } else {
            c_order += 1;
        }
        if self.mem.f32(fc_xyz + 4) < self.mem.f32(fb_xyz + 4) {
            b_order += 1;
        } else {
            c_order += 1;
        }
        let mut vertex_xyz: [[i16; 3]; 3] = [[0; 3]; 3];

        // Convert room coordinates into heightmap coordinates...
        vertex_xyz[a_order as usize][X] =
            (self.mem.f32(fa_xyz) * ROOM_HEIGHTMAP_PRECISION + (ROOM_HEIGHTMAP_SIZE >> 1) as f32) as i32 as i16;
        vertex_xyz[a_order as usize][Y] =
            (self.mem.f32(fa_xyz + 4) * ROOM_HEIGHTMAP_PRECISION + (ROOM_HEIGHTMAP_SIZE >> 1) as f32) as i32 as i16;
        vertex_xyz[a_order as usize][Z] = (self.mem.f32(fa_xyz + 8) * 16384.0 / ROOM_HEIGHTMAP_Z) as i32 as i16;
        vertex_xyz[b_order as usize][X] =
            (self.mem.f32(fb_xyz) * ROOM_HEIGHTMAP_PRECISION + (ROOM_HEIGHTMAP_SIZE >> 1) as f32) as i32 as i16;
        vertex_xyz[b_order as usize][Y] =
            (self.mem.f32(fb_xyz + 4) * ROOM_HEIGHTMAP_PRECISION + (ROOM_HEIGHTMAP_SIZE >> 1) as f32) as i32 as i16;
        vertex_xyz[b_order as usize][Z] = (self.mem.f32(fb_xyz + 8) * 16384.0 / ROOM_HEIGHTMAP_Z) as i32 as i16;
        vertex_xyz[c_order as usize][X] =
            (self.mem.f32(fc_xyz) * ROOM_HEIGHTMAP_PRECISION + (ROOM_HEIGHTMAP_SIZE >> 1) as f32) as i32 as i16;
        vertex_xyz[c_order as usize][Y] =
            (self.mem.f32(fc_xyz + 4) * ROOM_HEIGHTMAP_PRECISION + (ROOM_HEIGHTMAP_SIZE >> 1) as f32) as i32 as i16;
        vertex_xyz[c_order as usize][Z] = (self.mem.f32(fc_xyz + 8) * 16384.0 / ROOM_HEIGHTMAP_Z) as i32 as i16;

        // Draw the triangle in two sections...
        let mut y = vertex_xyz[0][Y];
        let full_size = vertex_xyz[2][Y] - vertex_xyz[0][Y];

        // First section...
        let mut section_size = vertex_xyz[1][Y] - vertex_xyz[0][Y];
        let mut x: i16;
        while y < vertex_xyz[1][Y] {
            if y > ROOM_HEIGHTMAP_BORDER && y < ROOM_HEIGHTMAP_SIZE as i16 - ROOM_HEIGHTMAP_BORDER - 1 {
                let mut left_x = ((y as i32 - vertex_xyz[0][Y] as i32)
                    * (vertex_xyz[1][X] as i32 - vertex_xyz[0][X] as i32)
                    / section_size as i32) as i16
                    + vertex_xyz[0][X];
                let mut right_x = ((y as i32 - vertex_xyz[0][Y] as i32)
                    * (vertex_xyz[2][X] as i32 - vertex_xyz[0][X] as i32)
                    / full_size as i32) as i16
                    + vertex_xyz[0][X];
                let mut left_z = ((y as i32 - vertex_xyz[0][Y] as i32)
                    * (vertex_xyz[1][Z] as i32 - vertex_xyz[0][Z] as i32)
                    / section_size as i32) as i16
                    + vertex_xyz[0][Z];
                let mut right_z = ((y as i32 - vertex_xyz[0][Y] as i32)
                    * (vertex_xyz[2][Z] as i32 - vertex_xyz[0][Z] as i32)
                    / full_size as i32) as i16
                    + vertex_xyz[0][Z];
                if right_x < left_x {
                    x = left_x;
                    left_x = right_x;
                    right_x = x;
                    std::mem::swap(&mut left_z, &mut right_z);
                }
                x = left_x;
                let x_size = right_x - left_x;
                let mut x_count: i16 = 0;
                let z_size = right_z - left_z;
                let mut read = heightmap_data + y as u32 * ROOM_HEIGHTMAP_SIZE as u32 * 2 + x as u32 * 2;
                while x < right_x {
                    if x > ROOM_HEIGHTMAP_BORDER && x < ROOM_HEIGHTMAP_SIZE as i16 - ROOM_HEIGHTMAP_BORDER - 1 {
                        let z = (x_count as i32 * z_size as i32 / x_size as i32) as i16 + left_z;
                        self.mem.set_i16(
                            read,
                            if z > self.mem.i16(read) || self.mem.i16(read) == 32767 { z } else { self.mem.i16(read) },
                        );
                    }
                    read += 2;
                    x += 1;
                    x_count += 1;
                }
                // Draw one extra to help fill in gaps...
                self.mem.set_i16(
                    read,
                    if right_z > self.mem.i16(read) || self.mem.i16(read) == 32767 {
                        right_z
                    } else {
                        self.mem.i16(read)
                    },
                );
            }
            y += 1;
        }

        // Second section...
        section_size = vertex_xyz[2][Y] - vertex_xyz[1][Y];
        while y < vertex_xyz[2][Y] {
            if y > ROOM_HEIGHTMAP_BORDER && y < ROOM_HEIGHTMAP_SIZE as i16 - ROOM_HEIGHTMAP_BORDER - 1 {
                let mut left_x = ((y as i32 - vertex_xyz[1][Y] as i32)
                    * (vertex_xyz[2][X] as i32 - vertex_xyz[1][X] as i32)
                    / section_size as i32) as i16
                    + vertex_xyz[1][X];
                let mut right_x = ((y as i32 - vertex_xyz[0][Y] as i32)
                    * (vertex_xyz[2][X] as i32 - vertex_xyz[0][X] as i32)
                    / full_size as i32) as i16
                    + vertex_xyz[0][X];
                let mut left_z = ((y as i32 - vertex_xyz[1][Y] as i32)
                    * (vertex_xyz[2][Z] as i32 - vertex_xyz[1][Z] as i32)
                    / section_size as i32) as i16
                    + vertex_xyz[1][Z];
                let mut right_z = ((y as i32 - vertex_xyz[0][Y] as i32)
                    * (vertex_xyz[2][Z] as i32 - vertex_xyz[0][Z] as i32)
                    / full_size as i32) as i16
                    + vertex_xyz[0][Z];
                if right_x < left_x {
                    x = left_x;
                    left_x = right_x;
                    right_x = x;
                    std::mem::swap(&mut left_z, &mut right_z);
                }
                x = left_x;
                let x_size = right_x - left_x;
                let mut x_count: i16 = 0;
                let z_size = right_z - left_z;
                let mut read = heightmap_data + y as u32 * ROOM_HEIGHTMAP_SIZE as u32 * 2 + x as u32 * 2;
                while x < right_x {
                    if x > ROOM_HEIGHTMAP_BORDER && x < ROOM_HEIGHTMAP_SIZE as i16 - ROOM_HEIGHTMAP_BORDER - 1 {
                        let z = (x_count as i32 * z_size as i32 / x_size as i32) as i16 + left_z;
                        self.mem.set_i16(
                            read,
                            if z > self.mem.i16(read) || self.mem.i16(read) == 32767 { z } else { self.mem.i16(read) },
                        );
                    }
                    read += 2;
                    x += 1;
                    x_count += 1;
                }
                // Draw one extra to help fill in gaps...
                self.mem.set_i16(
                    read,
                    if right_z > self.mem.i16(read) || self.mem.i16(read) == 32767 {
                        right_z
                    } else {
                        self.mem.i16(read)
                    },
                );
            }
            y += 1;
        }
    }

    /// This function returns the distance from one waypoint to another (straight line)...
    /// Waypoint_data is a pointer to the start of the COMPRESSED waypoint data...
    pub fn room_srf_waypoint_distance(&self, mut waypoint_data: Ptr, from_waypoint: u8, to_waypoint: u8) -> f32 {
        let num_waypoint = self.mem[waypoint_data];
        waypoint_data += 2;
        if from_waypoint < num_waypoint && to_waypoint < num_waypoint {
            let mut x =
                self.sdf_read_unsigned_short(waypoint_data + from_waypoint as u32 * 4) as i16 as f32 * ONE_OVER_256;
            let mut y =
                self.sdf_read_unsigned_short(waypoint_data + from_waypoint as u32 * 4 + 2) as i16 as f32 * ONE_OVER_256;
            x -= self.sdf_read_unsigned_short(waypoint_data + to_waypoint as u32 * 4) as i16 as f32 * ONE_OVER_256;
            y -= self.sdf_read_unsigned_short(waypoint_data + to_waypoint as u32 * 4 + 2) as i16 as f32 * ONE_OVER_256;
            return sqrt(x * x + y * y);
        }
        99999.0
    }

    /// This function builds a slice of the waypoint lookup table (number of entries filled is equal to
    /// number of waypoints).  The waypoint lookup table is located after the waypoint_data, but before
    /// the waypoint_line_data (this is all COMPRESSED waypoint data, by the way)...  Initial_waypoint is
    /// the waypoint we're going from, and for every waypoint in the room we find the waypoint which should
    /// be visited next...  If room has 9 waypoints, then our table should be 81 entries long...
    pub fn room_srf_find_goto_waypoint(&mut self, waypoint_data: Ptr, waypoint_line_data: Ptr, initial_waypoint: u8) {
        // How many waypoints and how many lines do we have?
        let num_waypoint = self.mem[waypoint_data];
        let num_waypoint_line = self.sdf_read_unsigned_short(waypoint_line_data);
        if num_waypoint > MAX_ROOM_WAYPOINT {
            // Shouldn't happen...
            log!("ERROR:  Waypoint table not built...  Too many waypoints...");
            return;
        }
        if initial_waypoint >= num_waypoint {
            // Shouldn't happen...
            log!("ERROR:  Invalid initial waypoint");
            return;
        }

        // Clear out our traversal array...  This function works sorta like a flood fill,
        // walking out from our initial waypoint until we've found all there is to find...
        for i in 0..num_waypoint {
            self.room.room_waypoint_traversed[i as usize] = WAYPOINT_NOT_TRAVERSED;
            self.room.room_waypoint_initial[i as usize] = initial_waypoint;
            self.room.room_waypoint_distance[i as usize] = 99999.0;
        }

        // Set our initial waypoint...
        self.room.room_waypoint_traversed[initial_waypoint as usize] = WAYPOINT_ACTIVE;
        self.room.room_waypoint_distance[initial_waypoint as usize] = 0.0;

        // Start traversing the waypoints...  Keep going until nothing changes...
        let mut number_of_changes: u16 = 1;
        while number_of_changes > 0 {
            number_of_changes = 0;

            // Handle each active waypoint...
            for i in 0..num_waypoint {
                if self.room.room_waypoint_traversed[i as usize] == WAYPOINT_ACTIVE {
                    // Search waypoint line listing for any neighbors to the active waypoint...
                    let mut read = waypoint_line_data + 2;
                    for _line in 0..num_waypoint_line {
                        // Is our active waypoint in this line?
                        if self.mem[read] == i || self.mem[read + 1] == i {
                            // Yup, but which one is the neighbor...
                            let j = if self.mem[read] == i { self.mem[read + 1] } else { self.mem[read] };

                            // Error check...
                            if j < num_waypoint {
                                // Now find the distance from our active waypoint to it's neighbor...
                                let mut distance = self.room_srf_waypoint_distance(waypoint_data, i, j);
                                distance += self.room.room_waypoint_distance[i as usize];

                                // Is our total distance better than the neighbor's total distance?
                                if distance < self.room.room_waypoint_distance[j as usize] {
                                    // Oooooh....  It is....  That means we should walk to our neighbor next...
                                    self.room.room_waypoint_traversed[j as usize] = WAYPOINT_BECOME_ACTIVE;
                                    self.room.room_waypoint_distance[j as usize] = distance;
                                    self.room.room_waypoint_initial[j as usize] = if i == initial_waypoint {
                                        j
                                    } else {
                                        self.room.room_waypoint_initial[i as usize]
                                    }; // Remember which chain we're on...
                                    number_of_changes += 1;
                                }
                            }
                        }
                        read += 2;
                    }

                    // Active waypoints become traversed (inactive) for next time...
                    self.room.room_waypoint_traversed[i as usize] = WAYPOINT_TRAVERSED;
                }
            }

            // Waypoints flagged to become active should now do so...
            for i in 0..num_waypoint {
                if self.room.room_waypoint_traversed[i as usize] == WAYPOINT_BECOME_ACTIVE {
                    self.room.room_waypoint_traversed[i as usize] = WAYPOINT_ACTIVE;
                }
            }
        }

        // Write our output data...
        let mut write = waypoint_data + 2 + (4 + initial_waypoint as u32) * num_waypoint as u32;
        for i in 0..num_waypoint {
            self.mem[write] = self.room.room_waypoint_initial[i as usize];
            write += 1;
        }
    }

    /// This function figgers out the final lighting values for an uncompressed room...
    pub fn room_setup_lighting(&mut self, data: Ptr, light_xyz: Ptr, mut ambient: f32) {
        // Read the header...
        let mut vertex_data = data + self.mem.u32(data + SRF_VERTEX_OFFSET);
        let num_vertex = self.mem.u16(vertex_data);
        vertex_data += 2;
        let mut tex_vertex_data = data + self.mem.u32(data + SRF_TEX_VERTEX_OFFSET);
        let num_tex_vertex = self.mem.u16(tex_vertex_data);
        tex_vertex_data += 2;

        // Normalize the lighting vector...
        let mut temp = self.vector_length(light_xyz);
        if temp < 0.01 {
            temp = 0.01;
        }
        ambient *= 255.0;
        let mut final_light_xyz: [f32; 3] = [0.0; 3];
        final_light_xyz[X] = self.mem.f32(light_xyz) * (255.0 - ambient) / -temp;
        final_light_xyz[Y] = self.mem.f32(light_xyz + 4) * (255.0 - ambient) / -temp;
        final_light_xyz[Z] = self.mem.f32(light_xyz + 8) * (255.0 - ambient) / -temp;

        // Figger out the vertex & tex vertex lighting based on normals...
        for _i in 0..num_vertex {
            let normal_xyz = vertex_data + 12;
            temp = (255.0 - ambient
                + (final_light_xyz[X] * self.mem.f32(normal_xyz)
                    + final_light_xyz[Y] * self.mem.f32(normal_xyz + 4)
                    + final_light_xyz[Z] * self.mem.f32(normal_xyz + 8)))
                * 0.5
                + ambient;
            temp = temp.max(0.0).min(255.0);
            self.mem[vertex_data + 25] = ((temp + 255.0) * 0.5) as i32 as u8;
            self.mem[vertex_data + 25] =
                ((self.mem[vertex_data + 25] as i32 * self.mem[vertex_data + 24] as i32) >> 8) as u8;
            vertex_data += 26;
        }
        for _i in 0..num_tex_vertex {
            let normal_xyz = tex_vertex_data + 8;
            temp = (255.0 - ambient
                + (final_light_xyz[X] * self.mem.f32(normal_xyz)
                    + final_light_xyz[Y] * self.mem.f32(normal_xyz + 4)
                    + final_light_xyz[Z] * self.mem.f32(normal_xyz + 8)))
                * 0.5
                + ambient;
            temp = temp.max(0.0).min(255.0);
            self.mem[tex_vertex_data + 21] = temp as i32 as u8;
            self.mem[tex_vertex_data + 21] =
                ((self.mem[tex_vertex_data + 21] as i32 * self.mem[tex_vertex_data + 20] as i32) >> 8) as u8;
            self.mem[tex_vertex_data + 21] = ((self.mem[tex_vertex_data + 21] as i32 + 255) >> 1) as u8;
            tex_vertex_data += 22;
        }
    }

    /// This function spawns all of the characters & particles in the room...
    /// Doors too...
    pub fn room_spawn_all(
        &mut self,
        srf_file: Ptr,
        rotation: u16,
        door_wall_list: Ptr,
        object_defeated_list: Ptr,
        _difficulty: u8,
        seed: u16,
        mut object_group: u16,
    ) {
        // Make sure we don't break things...
        let old_object_data = self.script.current_object_data;
        let old_object_item = self.script.current_object_item;

        // Find the rotation info...
        let x: f32 = 0.0;
        let y: f32 = 0.0;
        let z: f32 = 0.0;
        let angle = rotation as f32 * (2.0 * PI / 65536.0);
        let sine = sin(angle);
        let cosine = cos(angle);

        // Read the object group data...
        let mut object_group_data = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_OBJECT_GROUP_OFFSET);
        let num_group = self.sdf_read_unsigned_short(object_group_data);
        object_group_data += 2;
        let mut num_object: u16;
        let mut script: Ptr;
        let mut temp_xyz: [f32; 3] = [0.0; 3];
        let mut vertex_xyz: [f32; 3] = [0.0; 3];
        if num_group > 0 {
            // Make sure the object group is valid...
            object_group %= num_group;

            // Skip through data to get to the current group...
            for _i in 0..object_group {
                num_object = self.sdf_read_unsigned_short(object_group_data);
                object_group_data += 2;
                object_group_data += 22 * num_object as u32;
            }

            // Spawn each object...
            let mut object_number: u8 = 0;
            num_object = self.sdf_read_unsigned_short(object_group_data);
            object_group_data += 2;
            for i in 0..num_object {
                // Seed the random number generator...
                self.random.next_random = seed + i;

                // Check the object's percent chance of spawning...
                let chance = self.random_number();
                if chance <= ((self.mem[object_group_data + 13] & 240) as i32 * 255 / 240) as u8 {
                    // Check this object's name, and make sure it's null terminated...
                    self.mem[object_group_data + 12] = 0;
                    let length = self.mem.strlen(object_group_data) as u16;
                    if length > 4 {
                        // Is it a .RUN or .SRC file?
                        if ((self.mem[object_group_data + (length as u32 - 1)] == b'N'
                            && self.mem[object_group_data + (length as u32 - 2)] == b'U'
                            && self.mem[object_group_data + (length as u32 - 3)] == b'R')
                            || (self.mem[object_group_data + (length as u32 - 1)] == b'C'
                                && self.mem[object_group_data + (length as u32 - 2)] == b'R'
                                && self.mem[object_group_data + (length as u32 - 3)] == b'S'))
                            && self.mem[object_group_data + (length as u32 - 4)] == b'.'
                        {
                            // Yup, but is it a particle or a character?  Check prefix...
                            let mut type_ = CHARACTER;
                            if self.mem[object_group_data] == b'P' {
                                type_ = PARTICLE;
                            }

                            // Find the spawn coordinates...
                            {
                                temp_xyz[X] =
                                    self.sdf_read_unsigned_short(object_group_data + 16) as i16 as f32 * ONE_OVER_256;
                                temp_xyz[Y] =
                                    self.sdf_read_unsigned_short(object_group_data + 18) as i16 as f32 * ONE_OVER_256;
                                temp_xyz[Z] =
                                    self.sdf_read_unsigned_short(object_group_data + 20) as i16 as f32 * ONE_OVER_256;
                                vertex_xyz[X] = cosine * temp_xyz[X] - sine * temp_xyz[Y] + x;
                                vertex_xyz[Y] = sine * temp_xyz[X] + cosine * temp_xyz[Y] + y;
                                vertex_xyz[Z] = temp_xyz[Z] + z;
                            }

                            // Find the file...
                            self.mem[object_group_data + (length as u32 - 4)] = 0;
                            script = self.sdf_find_filetype(object_group_data, SDF_FILE_IS_RUN);
                            self.mem[object_group_data + (length as u32 - 4)] = b'.';
                            if script != NULL {
                                script = self.sdf_index_get_data(script);
                                self.object.global_spawn_team = self.mem[object_group_data + 14];

                                if type_ == CHARACTER {
                                    // Determine subtype of character (particles don't have subtypes...  but misc7 is set after spawning for 'em...)
                                    self.object.global_spawn_subtype = self.mem[object_group_data + 13] & 15;
                                    match self.object.global_spawn_subtype {
                                        0 => {
                                            // Default...
                                            self.object.global_spawn_subtype = self.random_number();
                                            self.object.global_spawn_subtype &= 63;
                                        }
                                        1 => {
                                            // Captain...
                                            self.object.global_spawn_subtype = self.random_number();
                                            self.object.global_spawn_subtype =
                                                self.object.global_spawn_subtype & 63 | 64;
                                        }
                                        2 => {
                                            // Super Captain...
                                            self.object.global_spawn_subtype = self.random_number();
                                            self.object.global_spawn_subtype =
                                                self.object.global_spawn_subtype & 63 | 128;
                                        }
                                        3 => {
                                            // Random...
                                            self.object.global_spawn_subtype = self.random_number();
                                        }
                                        4 => {
                                            // Subtype 0...
                                            self.object.global_spawn_subtype = 0;
                                        }
                                        5 => {
                                            // Subtype 1...
                                            self.object.global_spawn_subtype = 64;
                                        }
                                        6 => {
                                            // Subtype 2...
                                            self.object.global_spawn_subtype = 128;
                                        }
                                        7 => {
                                            // Subtype 3...
                                            self.object.global_spawn_subtype = 192;
                                        }
                                        _ => {
                                            // Cases 8-15...  For specifying eqcol01 more precisely...
                                            self.object.global_spawn_subtype =
                                                (self.object.global_spawn_subtype - 8) << 5;
                                        }
                                    }
                                }

                                // Stuff for remembering which objects to spawn on room re-entry...
                                let mut do_spawn: u8 = 1;
                                if object_defeated_list != NULL && type_ == CHARACTER && object_number < 64 {
                                    do_spawn = self.mem[object_defeated_list + (object_number >> 3) as u32];
                                    do_spawn = ((do_spawn >> (object_number & 7)) + 1) & 1;
                                }

                                if do_spawn != 0 {
                                    let child_data = self.obj_spawn(
                                        type_,
                                        vertex_xyz[X],
                                        vertex_xyz[Y],
                                        vertex_xyz[Z],
                                        script,
                                        65535,
                                    );
                                    if child_data != NULL {
                                        // Set the current frame to be the first frame of the stand action...
                                        if type_ == CHARACTER {
                                            let mut model_data = self.model_slot_get_ptr(child_data + 256);
                                            if model_data != NULL {
                                                model_data += 8;
                                                self.mem.set_u16(child_data + 178, self.mem.u16(model_data));
                                            }
                                            // Set the aitimer
                                            self.mem.set_u16(child_data + 176, 1);

                                            // Set the object number...
                                            self.mem[child_data + 249] = object_number;
                                        } else {
                                            // Set misc7 for particles...
                                            self.mem[child_data + 75] = self.mem[object_group_data + 13] & 15;
                                        }

                                        // Set the facing too...
                                        self.mem.set_u16(
                                            child_data + 56,
                                            ((self.mem[object_group_data + 15] as u16) << 8) + rotation + 16384,
                                        );
                                    }
                                }
                                object_number += 1;
                            }
                        }
                    }
                }
                object_group_data += 22;
            }
        }

        // Spawn all of the doors...
        let mut read = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_EXTERIOR_WALL_OFFSET);
        let num_exterior_wall = self.sdf_read_unsigned_short(read);
        read += 2;
        let mut vertex = self.sdf_read_unsigned_short(read + 3 * num_exterior_wall as u32 - 3);
        let mut vertex_data = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_VERTEX_OFFSET);
        let num_vertex = self.sdf_read_unsigned_short(vertex_data);
        vertex_data += 2;
        script = self.sdf_find_filetype("CDOOR", SDF_FILE_IS_RUN);
        let mut found_door: bool;
        let mut last_vertex_xyz: [f32; 3] = [0.0; 3];
        let mut center_xyz: [f32; 3] = [0.0; 3];
        let mut perp_xyz: [f32; 3] = [0.0; 3];
        if script != NULL {
            script = self.sdf_index_get_data(script);
            for i in 0..num_exterior_wall {
                // Seed the random number generator...
                self.random.next_random = seed + i;

                let last_vertex = vertex;
                vertex = self.sdf_read_unsigned_short(read);
                read += 2;
                let door_flags = self.mem[read] & 15;
                read += 1;

                // Check the wall list to see if there's a door in this segment...
                let mut door_wall: u8 = 15;
                if door_wall_list != NULL {
                    found_door = false;
                    for j in 0..5u16 {
                        if self.mem[door_wall_list + j as u32] as u16 == i {
                            found_door = true;
                            door_wall = j as u8;
                        }
                    }
                } else {
                    found_door = true;
                }

                // Does this wall segment have a door hole cut in it?
                if door_flags >= ROOM_WALL_FLAG_LOW_DOOR && found_door {
                    // Yup, so find the midpoint of the wall segment...
                    if vertex < num_vertex && last_vertex < num_vertex {
                        {
                            temp_xyz[X] = self.sdf_read_unsigned_short(vertex_data + last_vertex as u32 * 6) as i16
                                as f32
                                * ONE_OVER_256;
                            temp_xyz[Y] = self.sdf_read_unsigned_short(vertex_data + last_vertex as u32 * 6 + 2) as i16
                                as f32
                                * ONE_OVER_256;
                            temp_xyz[Z] = self.sdf_read_unsigned_short(vertex_data + last_vertex as u32 * 6 + 4) as i16
                                as f32
                                * ONE_OVER_256;
                            vertex_xyz[X] = cosine * temp_xyz[X] - sine * temp_xyz[Y] + x;
                            vertex_xyz[Y] = sine * temp_xyz[X] + cosine * temp_xyz[Y] + y;
                            vertex_xyz[Z] = temp_xyz[Z] + z;
                        }
                        last_vertex_xyz[X] = vertex_xyz[X];
                        last_vertex_xyz[Y] = vertex_xyz[Y];
                        last_vertex_xyz[Z] = vertex_xyz[Z];
                        {
                            temp_xyz[X] = self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6) as i16 as f32
                                * ONE_OVER_256;
                            temp_xyz[Y] = self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6 + 2) as i16
                                as f32
                                * ONE_OVER_256;
                            temp_xyz[Z] = self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6 + 4) as i16
                                as f32
                                * ONE_OVER_256;
                            vertex_xyz[X] = cosine * temp_xyz[X] - sine * temp_xyz[Y] + x;
                            vertex_xyz[Y] = sine * temp_xyz[X] + cosine * temp_xyz[Y] + y;
                            vertex_xyz[Z] = temp_xyz[Z] + z;
                        }
                        center_xyz[X] = (last_vertex_xyz[X] + vertex_xyz[X]) * 0.5;
                        center_xyz[Y] = (last_vertex_xyz[Y] + vertex_xyz[Y]) * 0.5;
                        center_xyz[Z] = (last_vertex_xyz[Z] + vertex_xyz[Z]) * 0.5;
                        temp_xyz[X] = vertex_xyz[X] - last_vertex_xyz[X];
                        temp_xyz[Y] = vertex_xyz[Y] - last_vertex_xyz[Y];
                        perp_xyz[X] = -temp_xyz[Y];
                        perp_xyz[Y] = temp_xyz[X];
                        let perp_distance = sqrt(perp_xyz[X] * perp_xyz[X] + perp_xyz[Y] * perp_xyz[Y]) + 0.00000001;
                        perp_xyz[X] /= perp_distance;
                        perp_xyz[Y] /= perp_distance;
                        perp_xyz[X] *= -0.9;
                        perp_xyz[Y] *= -0.9;
                        center_xyz[X] += perp_xyz[X];
                        center_xyz[Y] += perp_xyz[Y];

                        self.object.global_spawn_team = TEAM_NEUTRAL;
                        self.object.global_spawn_subtype = 0;
                        if door_flags == ROOM_WALL_FLAG_LOW_DOOR {
                            self.object.global_spawn_subtype = 64;
                        }
                        if door_flags == ROOM_WALL_FLAG_LOW_SHUTTER {
                            self.object.global_spawn_subtype = 128;
                        }
                        self.object.global_spawn_subtype |= door_wall;
                        let child_data =
                            self.obj_spawn(CHARACTER, center_xyz[X], center_xyz[Y], center_xyz[Z], script, 65535);
                        if child_data != NULL {
                            // Set the current frame to be the first frame of the stand action...
                            let mut model_data = self.model_slot_get_ptr(child_data + 256);
                            if model_data != NULL {
                                model_data += 8;
                                self.mem.set_u16(child_data + 178, self.mem.u16(model_data));
                            }
                            // Set the aitimer
                            self.mem.set_u16(child_data + 176, 1);

                            // Set the facing too...
                            self.mem.set_u16(
                                child_data + 56,
                                (f64::atan2(temp_xyz[Y] as f64, temp_xyz[X] as f64) * 10430.37835047) as i32 as i16
                                    as u16
                                    + 16384,
                            );
                        }
                    }
                }
            }
        }

        // Make sure we don't break things...
        self.script.current_object_data = old_object_data;
        self.script.current_object_item = old_object_item;
    }

    /// This function is a helper for figgering edge lines for volumetric room shadows...
    /// Should be called twice for each line in the room geometry - but triangle edges
    /// without neighbors should only be called once...
    pub fn room_edge_line_add(&mut self, edge_line_data: Ptr, vertex_a: u16, vertex_b: u16, check_vertex: u16) {
        let mut write = edge_line_data;
        let mut num_line = self.mem.u16(write);
        write += 2;
        for _i in 0..num_line {
            let a = self.mem.u16(write);
            let b = self.mem.u16(write + 2);
            if (vertex_a == a && vertex_b == b) || (vertex_a == b && vertex_b == a) {
                // This is the second add for this line...
                self.mem.set_u16(write + 6, check_vertex);
                return;
            }
            write += 8;
        }
        // We didn't find the line we're trying to add, so let's add it already...
        self.mem.set_u16(write, vertex_a);
        self.mem.set_u16(write + 2, vertex_b);
        self.mem.set_u16(write + 4, check_vertex);
        self.mem.set_u16(write + 6, check_vertex);
        num_line += 1;
        self.mem.set_u16(edge_line_data, num_line);
    }

    /// This function modifies the object defeated list to randomly restock one fourth of
    /// the monsters in the room...  Does not restock neutral and good characters...
    pub fn room_restock_monsters(
        &mut self,
        srf_file: Ptr,
        object_defeated_list: Ptr,
        _difficulty: u8,
        seed: u16,
        mut object_group: u16,
    ) {
        let old_random = self.random.next_random;

        // Read the object group data...
        let mut object_group_data = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_OBJECT_GROUP_OFFSET);
        let num_group = self.sdf_read_unsigned_short(object_group_data);
        object_group_data += 2;
        let mut num_object: u16;
        if num_group > 0 {
            // Make sure the object group is valid...
            object_group %= num_group;

            // Skip through data to get to the current group...
            for _i in 0..object_group {
                num_object = self.sdf_read_unsigned_short(object_group_data);
                object_group_data += 2;
                object_group_data += 22 * num_object as u32;
            }

            // Search for the object to restock...
            let mut object_number: u8 = 0;
            num_object = self.sdf_read_unsigned_short(object_group_data);
            object_group_data += 2;
            for i in 0..num_object {
                // Seed the random number generator...
                // Check the object's percent chance of spawning...
                self.random.next_random = old_random + i;
                let restock_chance = self.random_number();
                self.random.next_random = seed + i;
                let chance = self.random_number();
                if chance <= ((self.mem[object_group_data + 13] & 240) as i32 * 255 / 240) as u8 {
                    // Check this object's name, and make sure it's null terminated...
                    self.mem[object_group_data + 12] = 0;
                    let length = self.mem.strlen(object_group_data) as u16;
                    if length > 4 {
                        // Is it a .RUN or .SRC file?
                        if ((self.mem[object_group_data + (length as u32 - 1)] == b'N'
                            && self.mem[object_group_data + (length as u32 - 2)] == b'U'
                            && self.mem[object_group_data + (length as u32 - 3)] == b'R')
                            || (self.mem[object_group_data + (length as u32 - 1)] == b'C'
                                && self.mem[object_group_data + (length as u32 - 2)] == b'R'
                                && self.mem[object_group_data + (length as u32 - 3)] == b'S'))
                            && self.mem[object_group_data + (length as u32 - 4)] == b'.'
                        {
                            // Yup, but is it a particle or a character?  Check prefix...
                            let mut type_ = CHARACTER;
                            if self.mem[object_group_data] == b'P' {
                                type_ = PARTICLE;
                            }

                            // Find the file...
                            self.mem[object_group_data + (length as u32 - 4)] = 0;
                            let mut script = self.sdf_find_filetype(object_group_data, SDF_FILE_IS_RUN);
                            self.mem[object_group_data + (length as u32 - 4)] = b'.';
                            if script != NULL {
                                script = self.sdf_index_get_data(script);
                                if type_ == CHARACTER
                                    && self.mem[object_group_data + 14] != TEAM_NEUTRAL
                                    && self.mem[object_group_data + 14] != TEAM_GOOD
                                    && object_defeated_list != NULL
                                    && object_number < 64
                                    && restock_chance < 64
                                {
                                    // Clear out the object defeated bit for this character...
                                    let temp = !((1 << (object_number & 7)) as u8);
                                    self.mem[object_defeated_list + (object_number >> 3) as u32] &= temp;
                                }
                                object_number += 1;
                            }
                        }
                    }
                }
                object_group_data += 22;
            }
        }

        self.random.next_random = old_random + 1;
    }

    /// This function converts a .SRF room file into something useable in the game...  Converts units
    /// to system endian format & floats...  Puts in the walls and doors (which can be of different types
    /// or in different locations even if the srf file is the same)...  Strips up the triangle lists...
    /// Initializes all of the Bridges...  Optimizes the waypoint search web...  Creates the heightmap...
    /// And figures out all of the vertex normals...
    /// Returns TRUE if it all worked...  FALSE if it all broked...
    pub fn room_uncompress(
        &mut self,
        srf_file: Ptr,
        destination_buffer: Ptr,
        ddd_wall_door_file: Ptr,
        rotation: u16,
        door_wall_list: Ptr,
        object_defeated_list: Ptr,
        difficulty: u8,
        seed: u16,
        object_group: u16,
    ) -> bool {
        let stack = self.mem.enter();
        let ab_xyz = self.mem.alloca(12); // [f32; 3]
        let bc_xyz = self.mem.alloca(12); // [f32; 3]
        let normal_xyz = self.mem.alloca(12); // [f32; 3]

        // Remember the random number seed...
        let old_seed = self.random.next_random;

        // First copy the name...
        self.mem.copy(destination_buffer, srf_file, 32);
        self.mem[destination_buffer + 31] = 0; // Force null termination...
                                               // Then some flags, flags, and water level...
        self.mem[destination_buffer + 32] = self.mem[srf_file + 32]; // Room Flags
        self.mem[destination_buffer + 33] = self.mem[srf_file + 33]; // Water Type
        self.mem[destination_buffer + 34] = self.mem[srf_file + 34]; // Water Level
        self.mem[destination_buffer + 35] = self.mem[srf_file + 35]; // Metal Box Item
        self.room.room_water_level = self.mem[srf_file + 34] as f32 * 100.0 / 255.0 - 50.0;
        self.room.room_water_type = self.mem[srf_file + 33];
        self.room.room_metal_box_item = self.mem[srf_file + 35];
        self.water_drown_delay_setup();

        // Then CPORTAL/CRANDOM monster types...  0 means Default which is a per room random monster...
        self.mem[destination_buffer + 36] = self.mem[srf_file + 36]; // Monster for CPORTAL subtype 0
        self.mem[destination_buffer + 37] = self.mem[srf_file + 37]; // Monster for CPORTAL subtype 1
        self.mem[destination_buffer + 38] = self.mem[srf_file + 38]; // Monster for CPORTAL subtype 2
        self.mem[destination_buffer + 39] = self.mem[srf_file + 39]; // Monster for CPORTAL subtype 3
        if self.mem[destination_buffer + 36] == 0 {
            self.mem[destination_buffer + 36] = self.random_number();
            if self.mem[destination_buffer + 36] < 1 {
                self.mem[destination_buffer + 36] = 1;
            }
        } else {
            self.mem[destination_buffer + 36] -= 1;
        }
        if self.mem[destination_buffer + 37] == 0 {
            self.mem[destination_buffer + 37] = self.random_number();
            if self.mem[destination_buffer + 37] < 1 {
                self.mem[destination_buffer + 37] = 1;
            }
        } else {
            self.mem[destination_buffer + 37] -= 1;
        }
        if self.mem[destination_buffer + 38] == 0 {
            self.mem[destination_buffer + 38] = self.random_number();
            if self.mem[destination_buffer + 38] < 1 {
                self.mem[destination_buffer + 38] = 1;
            }
        } else {
            self.mem[destination_buffer + 38] -= 1;
        }
        if self.mem[destination_buffer + 39] == 0 {
            self.mem[destination_buffer + 39] = self.random_number();
            if self.mem[destination_buffer + 39] < 1 {
                self.mem[destination_buffer + 39] = 1;
            }
        } else {
            self.mem[destination_buffer + 39] -= 1;
        }

        // Figger some rotation stuff...
        let mut angle = rotation as f32 * (2.0 * PI / 65536.0);
        let sine = sin(angle);
        let cosine = cos(angle);

        // Get number of vertices in .SRF
        let mut read = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_VERTEX_OFFSET);
        let mut num_vertex = self.sdf_read_unsigned_short(read);

        // Get number of tex vertices in .SRF
        read = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_TEX_VERTEX_OFFSET);
        let num_tex_vertex = self.sdf_read_unsigned_short(read);

        // Copy all of the vertices that are in the .SRF file...
        let mut write = destination_buffer + 96;
        self.mem.set_u32(destination_buffer + SRF_VERTEX_OFFSET, write - destination_buffer);
        read = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_VERTEX_OFFSET);
        read += 2; // Already know how many...
        let mut num_write = write;
        write += 2; // Need to come back and write final number of vertices
        let vertex_data = write;
        for _i in 0..num_vertex {
            let x = self.sdf_read_unsigned_short(read) as i16;
            read += 2;
            let y = self.sdf_read_unsigned_short(read) as i16;
            read += 2;
            let z = self.sdf_read_unsigned_short(read) as i16;
            read += 2;
            let mut fx = x as f32 * ONE_OVER_256;
            let mut fy = y as f32 * ONE_OVER_256;
            let fz = z as f32 * ONE_OVER_256;
            {
                angle = cosine * fx - sine * fy;
                fy = sine * fx + cosine * fy;
                fx = angle;
            }

            // Position xyz
            self.mem.set_f32(write, fx);
            write += 4;
            self.mem.set_f32(write, fy);
            write += 4;
            self.mem.set_f32(write, fz);
            write += 4;
            // Normal xyz
            self.mem.set_f32(write, 0.0);
            write += 4;
            self.mem.set_f32(write, 0.0);
            write += 4;
            self.mem.set_f32(write, 0.0);
            write += 4;

            // Lighting info
            self.mem[write] = 255;
            write += 1;
            self.mem[write] = 255;
            write += 1;
        }
        // Now add in all the new vertices using our magic little function...
        self.room.global_num_vertex = num_vertex;
        write = self.room_exterior_wall_function(
            EXTERIOR_VERTEX,
            srf_file,
            write,
            vertex_data,
            NULL,
            ddd_wall_door_file,
            door_wall_list,
            rotation,
        );
        write = self.room_plop_all_function(
            EXTERIOR_VERTEX,
            write,
            destination_buffer,
            srf_file,
            ddd_wall_door_file,
            object_group,
            rotation,
        );
        self.mem.set_u16(num_write, self.room.global_num_vertex);

        // Copy all of the tex vertices that are in the .SRF file...
        self.mem.set_u32(destination_buffer + SRF_TEX_VERTEX_OFFSET, write - destination_buffer);
        read = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_TEX_VERTEX_OFFSET);
        read += 2; // Already know how many...
        num_write = write;
        write += 2; // Need to come back and write final number of tex vertices
        let tex_vertex_data = write;
        for _i in 0..num_tex_vertex {
            let x = self.sdf_read_unsigned_short(read) as i16;
            read += 2;
            let y = self.sdf_read_unsigned_short(read) as i16;
            read += 2;
            let fx = x as f32 * ONE_OVER_256;
            let fy = y as f32 * ONE_OVER_256;

            // Position...
            self.mem.set_f32(write, fx);
            write += 4;
            self.mem.set_f32(write, fy);
            write += 4;
            // Normal...
            self.mem.set_f32(write, 0.0);
            write += 4;
            self.mem.set_f32(write, 0.0);
            write += 4;
            self.mem.set_f32(write, 0.0);
            write += 4;

            // Lighting info...
            self.mem[write] = 255;
            write += 1; // Lighting multiplier (for pits and random variety)
            self.mem[write] = 0;
            write += 1; // Final lighting value (generated every draw cycle)
        }
        // Now add in all the new tex vertices using our magic little function...
        self.room.global_num_tex_vertex = num_tex_vertex;
        write = self.room_exterior_wall_function(
            EXTERIOR_TEX_VERTEX,
            srf_file,
            write,
            vertex_data,
            tex_vertex_data,
            ddd_wall_door_file,
            door_wall_list,
            rotation,
        );
        write = self.room_plop_all_function(
            EXTERIOR_TEX_VERTEX,
            write,
            destination_buffer,
            srf_file,
            ddd_wall_door_file,
            object_group,
            rotation,
        );
        self.mem.set_u16(num_write, self.room.global_num_tex_vertex);

        // Copy all of the triangles from the .SRF file...  32 bytes per triangle (so we can use same stripper from old DDD code)
        // THIS IS NOT FINAL TRIANGLE STRIP DATA, AND DOESN'T MATCH FORMAT!!!
        self.mem.set_u32(destination_buffer + SRF_TRIANGLE_OFFSET, write - destination_buffer);
        read = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_TRIANGLE_OFFSET);
        num_write = write;
        write += 2; // Need to come back and write final number of triangles
        let mut triangle_data = write;
        self.room.global_num_triangle = 0;
        let mut tex_vertex: [u16; 3] = [0; 3];
        let mut vertex: [u16; 3] = [0; 3];
        for texture in 0..MAX_ROOM_TEXTURE {
            let num_triangle = self.sdf_read_unsigned_short(read);
            read += 2;
            for _i in 0..num_triangle {
                for j in 0..3u16 {
                    vertex[j as usize] = self.sdf_read_unsigned_short(read);
                    read += 2;
                    tex_vertex[j as usize] = self.sdf_read_unsigned_short(read);
                    read += 2;
                }

                // The new triangle data is written in the format that the old DDD stripper uses...
                self.mem.set_u16(write, 0);
                write += 2; // 0  Number of neighboring triangles (never more than 8)
                self.mem.set_u16(write, 65535);
                write += 2; // 2  Neighbor 0
                self.mem.set_u16(write, 65535);
                write += 2; // 4  Neighbor 1
                self.mem.set_u16(write, 65535);
                write += 2; // 6  Neighbor 2
                self.mem.set_u16(write, 65535);
                write += 2; // 8  Neighbor 3
                self.mem.set_u16(write, 65535);
                write += 2; // 10  Neighbor 4
                self.mem.set_u16(write, 65535);
                write += 2; // 12  Neighbor 5
                self.mem.set_u16(write, 65535);
                write += 2; // 14  Neighbor 6
                self.mem.set_u16(write, 65535);
                write += 2; // 16  Neighbor 7
                self.mem.set_u16(write, vertex[0]);
                write += 2; // 18  Vertex 0
                self.mem.set_u16(write, vertex[1]);
                write += 2; // 20  Vertex 1
                self.mem.set_u16(write, vertex[2]);
                write += 2; // 22  Vertex 2
                self.mem.set_u16(write, tex_vertex[0]);
                write += 2; // 24  Tex Vertex 0
                self.mem.set_u16(write, tex_vertex[1]);
                write += 2; // 26  Tex Vertex 1
                self.mem.set_u16(write, tex_vertex[2]);
                write += 2; // 28  Tex Vertex 2
                self.mem[write] = texture as u8;
                write += 1; // 30  Texture to use for triangle
                self.mem[write] = 0;
                write += 1; // 31  Triangle used somewhere
                self.room.global_num_triangle += 1;
            }
        }
        // Now add in all the new triangles using our magic little function...
        self.room.global_num_vertex = num_vertex; // Need this because we simulate vertex adds...
        self.room.global_num_tex_vertex = num_tex_vertex; // Need this because we need to know where tex vertices were first added...
        write = self.room_exterior_wall_function(
            EXTERIOR_TRIANGLE,
            srf_file,
            write,
            vertex_data,
            tex_vertex_data,
            ddd_wall_door_file,
            door_wall_list,
            rotation,
        );
        self.room_plop_all_function(
            EXTERIOR_TRIANGLE,
            write,
            destination_buffer,
            srf_file,
            ddd_wall_door_file,
            object_group,
            rotation,
        );
        self.mem.set_u16(num_write, self.room.global_num_triangle);

        // Fill in the neighbor information for each triangle...
        read = triangle_data;
        for i in 0..self.room.global_num_triangle {
            vertex[0] = self.mem.u16(read + 18);
            vertex[1] = self.mem.u16(read + 20);
            vertex[2] = self.mem.u16(read + 22);
            for j in 0..i {
                let mut match_: u16 = 0;
                for m in 0..3u16 {
                    if self.mem.u16(triangle_data + ((j as u32) << 5) + 18 + ((m as u32) << 1)) == vertex[0]
                        || self.mem.u16(triangle_data + ((j as u32) << 5) + 18 + ((m as u32) << 1)) == vertex[1]
                        || self.mem.u16(triangle_data + ((j as u32) << 5) + 18 + ((m as u32) << 1)) == vertex[2]
                    {
                        match_ += 1;
                    }
                }
                if match_ > 1 {
                    // Triangles are neighbors...
                    // Record in the lower indexed, if possible...
                    if self.mem.u16(triangle_data + ((j as u32) << 5)) < 8 {
                        let m = self.mem.u16(triangle_data + ((j as u32) << 5));
                        self.mem.set_u16(triangle_data + ((j as u32) << 5) + 2 + ((m as u32) << 1), i);
                        self.mem.set_u16(
                            triangle_data + ((j as u32) << 5),
                            self.mem.u16(triangle_data + ((j as u32) << 5)) + 1,
                        );
                    }
                    // Record in the current, if possible...
                    if self.mem.u16(triangle_data + ((i as u32) << 5)) < 8 {
                        let m = self.mem.u16(triangle_data + ((i as u32) << 5));
                        self.mem.set_u16(triangle_data + ((i as u32) << 5) + 2 + ((m as u32) << 1), j);
                        self.mem.set_u16(
                            triangle_data + ((i as u32) << 5),
                            self.mem.u16(triangle_data + ((i as u32) << 5)) + 1,
                        );
                    }
                }
            }
            read += 32;
        }

        // Now let's find all of the vertex (and tex vertex) normals, by accumulating the normals
        // of their triangles...
        read = triangle_data;
        let mut vertex_xyz: [Ptr; 3] = [NULL; 3];
        for _i in 0..self.room.global_num_triangle {
            // Find the points of this triangle...
            vertex[0] = self.mem.u16(read + 18);
            vertex[1] = self.mem.u16(read + 20);
            vertex[2] = self.mem.u16(read + 22);
            tex_vertex[0] = self.mem.u16(read + 24);
            tex_vertex[1] = self.mem.u16(read + 26);
            tex_vertex[2] = self.mem.u16(read + 28);

            // Find the normal of the triangle by crossing two of its sidelines...
            vertex_xyz[0] = vertex_data + vertex[0] as u32 * 26;
            vertex_xyz[1] = vertex_data + vertex[1] as u32 * 26;
            vertex_xyz[2] = vertex_data + vertex[2] as u32 * 26;
            self.mem.set_f32(ab_xyz, self.mem.f32(vertex_xyz[1]) - self.mem.f32(vertex_xyz[0]));
            self.mem.set_f32(ab_xyz + 4, self.mem.f32(vertex_xyz[1] + 4) - self.mem.f32(vertex_xyz[0] + 4));
            self.mem.set_f32(ab_xyz + 8, self.mem.f32(vertex_xyz[1] + 8) - self.mem.f32(vertex_xyz[0] + 8));
            self.mem.set_f32(bc_xyz, self.mem.f32(vertex_xyz[2]) - self.mem.f32(vertex_xyz[1]));
            self.mem.set_f32(bc_xyz + 4, self.mem.f32(vertex_xyz[2] + 4) - self.mem.f32(vertex_xyz[1] + 4));
            self.mem.set_f32(bc_xyz + 8, self.mem.f32(vertex_xyz[2] + 8) - self.mem.f32(vertex_xyz[1] + 8));
            self.cross_product(ab_xyz, bc_xyz, normal_xyz);
            let length = self.vector_length(normal_xyz);
            if length > 0.0001 {
                self.mem.set_f32(normal_xyz, self.mem.f32(normal_xyz) / length);
                self.mem.set_f32(normal_xyz + 4, self.mem.f32(normal_xyz + 4) / length);
                self.mem.set_f32(normal_xyz + 8, self.mem.f32(normal_xyz + 8) / length);
            }

            // Set tex vertex lighting multiplier (lowest value of any vertex values)...
            if self.mem[vertex_data + vertex[0] as u32 * 26 + 24]
                < self.mem[tex_vertex_data + tex_vertex[0] as u32 * 22 + 20]
            {
                self.mem[tex_vertex_data + tex_vertex[0] as u32 * 22 + 20] =
                    self.mem[vertex_data + vertex[0] as u32 * 26 + 24];
            }
            if self.mem[vertex_data + vertex[1] as u32 * 26 + 24]
                < self.mem[tex_vertex_data + tex_vertex[1] as u32 * 22 + 20]
            {
                self.mem[tex_vertex_data + tex_vertex[1] as u32 * 22 + 20] =
                    self.mem[vertex_data + vertex[1] as u32 * 26 + 24];
            }
            if self.mem[vertex_data + vertex[2] as u32 * 26 + 24]
                < self.mem[tex_vertex_data + tex_vertex[2] as u32 * 22 + 20]
            {
                self.mem[tex_vertex_data + tex_vertex[2] as u32 * 22 + 20] =
                    self.mem[vertex_data + vertex[2] as u32 * 26 + 24];
            }

            // Accumulate the normal into the vertices and tex vertices...
            vertex_xyz[0] += 12;
            vertex_xyz[1] += 12;
            vertex_xyz[2] += 12; // Skip over position info
            self.mem.set_f32(vertex_xyz[0], self.mem.f32(vertex_xyz[0]) + self.mem.f32(normal_xyz));
            self.mem.set_f32(vertex_xyz[0] + 4, self.mem.f32(vertex_xyz[0] + 4) + self.mem.f32(normal_xyz + 4));
            self.mem.set_f32(vertex_xyz[0] + 8, self.mem.f32(vertex_xyz[0] + 8) + self.mem.f32(normal_xyz + 8));
            self.mem.set_f32(vertex_xyz[1], self.mem.f32(vertex_xyz[1]) + self.mem.f32(normal_xyz));
            self.mem.set_f32(vertex_xyz[1] + 4, self.mem.f32(vertex_xyz[1] + 4) + self.mem.f32(normal_xyz + 4));
            self.mem.set_f32(vertex_xyz[1] + 8, self.mem.f32(vertex_xyz[1] + 8) + self.mem.f32(normal_xyz + 8));
            self.mem.set_f32(vertex_xyz[2], self.mem.f32(vertex_xyz[2]) + self.mem.f32(normal_xyz));
            self.mem.set_f32(vertex_xyz[2] + 4, self.mem.f32(vertex_xyz[2] + 4) + self.mem.f32(normal_xyz + 4));
            self.mem.set_f32(vertex_xyz[2] + 8, self.mem.f32(vertex_xyz[2] + 8) + self.mem.f32(normal_xyz + 8));
            vertex_xyz[0] = tex_vertex_data + tex_vertex[0] as u32 * 22 + 8;
            vertex_xyz[1] = tex_vertex_data + tex_vertex[1] as u32 * 22 + 8;
            vertex_xyz[2] = tex_vertex_data + tex_vertex[2] as u32 * 22 + 8;
            self.mem.set_f32(vertex_xyz[0], self.mem.f32(vertex_xyz[0]) + self.mem.f32(normal_xyz));
            self.mem.set_f32(vertex_xyz[0] + 4, self.mem.f32(vertex_xyz[0] + 4) + self.mem.f32(normal_xyz + 4));
            self.mem.set_f32(vertex_xyz[0] + 8, self.mem.f32(vertex_xyz[0] + 8) + self.mem.f32(normal_xyz + 8));
            self.mem.set_f32(vertex_xyz[1], self.mem.f32(vertex_xyz[1]) + self.mem.f32(normal_xyz));
            self.mem.set_f32(vertex_xyz[1] + 4, self.mem.f32(vertex_xyz[1] + 4) + self.mem.f32(normal_xyz + 4));
            self.mem.set_f32(vertex_xyz[1] + 8, self.mem.f32(vertex_xyz[1] + 8) + self.mem.f32(normal_xyz + 8));
            self.mem.set_f32(vertex_xyz[2], self.mem.f32(vertex_xyz[2]) + self.mem.f32(normal_xyz));
            self.mem.set_f32(vertex_xyz[2] + 4, self.mem.f32(vertex_xyz[2] + 4) + self.mem.f32(normal_xyz + 4));
            self.mem.set_f32(vertex_xyz[2] + 8, self.mem.f32(vertex_xyz[2] + 8) + self.mem.f32(normal_xyz + 8));
            read += 32;
        }
        // Now go through all vertices, normalizing normals...
        write = vertex_data;
        for _i in 0..self.room.global_num_vertex {
            self.mem.set_f32(normal_xyz, self.mem.f32(write + 12));
            self.mem.set_f32(normal_xyz + 4, self.mem.f32(write + 16));
            self.mem.set_f32(normal_xyz + 8, self.mem.f32(write + 20));
            let length = self.vector_length(normal_xyz);
            if length > 0.0001 {
                self.mem.set_f32(normal_xyz, self.mem.f32(normal_xyz) / length);
                self.mem.set_f32(normal_xyz + 4, self.mem.f32(normal_xyz + 4) / length);
                self.mem.set_f32(normal_xyz + 8, self.mem.f32(normal_xyz + 8) / length);
            }
            self.mem.set_f32(write + 12, self.mem.f32(normal_xyz));
            self.mem.set_f32(write + 16, self.mem.f32(normal_xyz + 4));
            self.mem.set_f32(write + 20, self.mem.f32(normal_xyz + 8));

            // If vertex is below pit level, paint it black...
            if self.mem.f32(write + 8) < ROOM_PIT_HIGH_LEVEL {
                if self.mem.f32(write + 8) < ROOM_PIT_LOW_LEVEL {
                    self.mem[write + 24] = 0;
                } else {
                    self.mem[write + 24] -= (0.0625
                        * (ROOM_PIT_HIGH_LEVEL - self.mem.f32(write + 8))
                        * self.mem[write + 24] as f32) as i32 as u8;
                }
            }
            write += 26;
        }
        // Now go through all tex vertices, normalizing normals...
        write = tex_vertex_data;
        for _i in 0..self.room.global_num_tex_vertex {
            self.mem.set_f32(normal_xyz, self.mem.f32(write + 8));
            self.mem.set_f32(normal_xyz + 4, self.mem.f32(write + 12));
            self.mem.set_f32(normal_xyz + 8, self.mem.f32(write + 16));
            let length = self.vector_length(normal_xyz);
            if length > 0.0001 {
                self.mem.set_f32(normal_xyz, self.mem.f32(normal_xyz) / length);
                self.mem.set_f32(normal_xyz + 4, self.mem.f32(normal_xyz + 4) / length);
                self.mem.set_f32(normal_xyz + 8, self.mem.f32(normal_xyz + 8) / length);
            }
            self.mem.set_f32(write + 8, self.mem.f32(normal_xyz));
            self.mem.set_f32(write + 12, self.mem.f32(normal_xyz + 4));
            self.mem.set_f32(write + 16, self.mem.f32(normal_xyz + 8));
            write += 22;
        }

        // Do the lighting...
        self.mem.set_f32(normal_xyz, 1.0); // Light direction
        self.mem.set_f32(normal_xyz + 4, 0.5);
        self.mem.set_f32(normal_xyz + 8, -1.0);
        self.room_setup_lighting(destination_buffer, normal_xyz, 0.25);

        // Strip up the triangles using the old DDD stripper...  Strip info written into a
        // temporary buffer...
        read = triangle_data;
        write = self.common.thirdbuffer;
        for i in 0..self.room.global_num_triangle {
            while self.mem[read + 31] & USED_PERMANENT == 0 {
                write = self.ddd_create_strip(triangle_data, write, i, self.room.global_num_triangle);
            }
            read += 32;
        }

        // The thirdbuffer *should* look something like this now...
        // 'F'      (unsigned char)     // Start of primitive (F for Fan, S for Strip) (Fans no longer supported)
        // 0        (unsigned char)     // Texture
        // 6        (unsigned short)    // Number of vertices in primitive
        //   15       (unsigned short)    // Vertex
        //   0        (unsigned short)    // Tex vertex
        //   16       (unsigned short)    // Vertex
        //   1        (unsigned short)    // Tex vertex
        //   17       (unsigned short)    // Vertex
        //   2        (unsigned short)    // Tex vertex
        //   18       (unsigned short)    // Vertex
        //   3        (unsigned short)    // Tex vertex
        //   19       (unsigned short)    // Vertex
        //   4        (unsigned short)    // Tex vertex
        //   20       (unsigned short)    // Vertex
        //   5        (unsigned short)    // Tex vertex
        // 'S'      (unsigned char)     // Start of primitive...
        // 0        (unsigned char)     // Texture...
        // 5    ...
        // ...
        // ...
        // ...
        // 0        (unsigned char)     // Start of primitive (Null terminator)
        //    // How many vertices are in the strip?
        // Read through the temporary strip information, and write the final strip data into the
        // triangle data block...
        // For each texture...
        triangle_data -= 2; // No longer need count...
        write = triangle_data;
        for texture in 0..MAX_ROOM_TEXTURE {
            // Reset the counter for how many triangles are in this texture, and leave a spot
            // to come back and write it later...
            let mut num_triangle: u16 = 0;
            num_write = write;
            write += 2;
            // For each triangle strip (in temporary data)
            read = self.common.thirdbuffer;
            while self.mem[read] == b'S' {
                // How many vertices are in the strip?
                num_vertex = self.mem.u16(read + 2);

                // If triangle strip uses current texture...
                if self.mem[read + 1] as u16 == texture {
                    // Copy this strip and remember that we found one...
                    read += 4;
                    num_triangle += 1;

                    self.mem.set_u16(write, num_vertex);
                    write += 2;
                    for _i in 0..num_vertex {
                        let j = self.mem.u16(read);
                        read += 2; // Vertex
                        let m = self.mem.u16(read);
                        read += 2; // Tex Vertex
                        self.mem.set_u16(write, j);
                        write += 2; // Vertex
                        self.mem.set_u16(write, m);
                        write += 2; // Tex Vertex
                    }
                } else {
                    // Skip over this strip...
                    read += 4;
                    read += num_vertex as u32 * 4;
                }
            }

            // Go back and write the final num_triangle for this texture...
            self.mem.set_u16(num_write, num_triangle);
        }

        // Fill in the texture data...
        self.mem.set_u32(destination_buffer + SRF_TEXTURE_OFFSET, write - destination_buffer);
        read = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_TEXTURE_OFFSET);
        let texture_data = write;
        for _i in 0..MAX_ROOM_TEXTURE {
            // Clear it out...
            self.mem.set_u32(write, 0);
            self.mem.set_u32(write + 4, 0);
            self.mem[write + 4] = self.mem[read]; // Texture flags...
            read += 1;
            write += 8;
        }

        // Now write the heightmap data...
        let heightmap_data = write;
        self.mem.set_u32(destination_buffer + SRF_HEIGHTMAP_OFFSET, write - destination_buffer);
        self.room_heightmap_clear(heightmap_data);
        write += 2097152;

        // Go through each of the textures in the room...  Last two textures are reserved for water, and are never written into heightmap...
        read = triangle_data;
        for texture in 0..MAX_ROOM_TEXTURE - 2 {
            // Go through each triangle strip...
            let num_triangle = self.mem.u16(read);
            read += 2;
            for _i in 0..num_triangle {
                // Go through each vertex in strip...
                num_vertex = self.mem.u16(read);
                read += 2;
                for j in 0..num_vertex {
                    // Find coordinates for each vertex in the strip...
                    let m = self.mem.u16(read);
                    read += 4;
                    vertex_xyz[(j % 3) as usize] = vertex_data + m as u32 * 26;
                    // After 3 vertices are found, start adding to the heightmap...
                    if j > 1 {
                        // Does this texture get added to the heightmap?
                        if self.mem[texture_data + ((texture as u32) << 3) + 4] & ROOM_TEXTURE_FLAG_NOHEIGHT == 0 {
                            self.room_heightmap_triangle(heightmap_data, vertex_xyz[0], vertex_xyz[1], vertex_xyz[2]);
                        }
                    }
                }
            }
        }

        // !!!BAD!!!
        // !!!BAD!!!  Dump the heightmap...
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // Copy waypoint information...
        self.mem.set_u32(destination_buffer + SRF_WAYPOINT_OFFSET, write - destination_buffer);
        read = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_WAYPOINT_OFFSET);
        let num_waypoint = self.mem[read];
        read += 2;
        self.mem[write] = num_waypoint;
        write += 1;
        self.mem[write] = 0;
        write += 1; // Padding
        for _i in 0..num_waypoint as u16 {
            let x = self.sdf_read_unsigned_short(read) as i16;
            read += 2;
            let y = self.sdf_read_unsigned_short(read) as i16;
            read += 2;
            let mut fx = x as f32 * ONE_OVER_256;
            let mut fy = y as f32 * ONE_OVER_256;
            {
                angle = cosine * fx - sine * fy;
                fy = sine * fx + cosine * fy;
                fx = angle;
            }

            // Position xyz
            self.mem.set_f32(write, fx);
            write += 4;
            self.mem.set_f32(write, fy);
            write += 4;
        }
        for _i in 0..num_waypoint as u16 {
            for _j in 0..num_waypoint as u16 {
                self.mem[write] = self.mem[read];
                read += 1;
                write += 1;
            }
        }
        // Now spawn all of the objects...
        self.room_spawn_all(srf_file, rotation, door_wall_list, object_defeated_list, difficulty, seed, object_group);

        // Now generate all the volumetric edge line stuff (if we're doing pretty shadows)
        self.mem.set_u32(destination_buffer + SRF_EDGE_LINE_OFFSET, write - destination_buffer);
        self.mem.set_u16(write, 0);
        if self.display.volumetric_shadows_on {
            read = triangle_data;
            for texture in 0..MAX_ROOM_TEXTURE - 2 {
                // Go through each triangle strip...
                let num_triangle = self.mem.u16(read);
                read += 2;
                for _i in 0..num_triangle {
                    // Go through each vertex in strip...
                    num_vertex = self.mem.u16(read);
                    read += 2;
                    for j in 0..num_vertex {
                        // Make list of vertices in each strip...
                        vertex[(j % 3) as usize] = self.mem.u16(read);
                        read += 4;

                        // After 3 vertices are found, start adding to the heightmap...
                        if j > 1 {
                            // Does this texture get volumetric shadows?
                            if self.mem[texture_data + ((texture as u32) << 3) + 4]
                                & (ROOM_TEXTURE_FLAG_NODRAW | ROOM_TEXTURE_FLAG_NOSHADOW)
                                == 0
                            {
                                self.room_edge_line_add(write, vertex[0], vertex[1], vertex[2]);
                                self.room_edge_line_add(write, vertex[1], vertex[2], vertex[0]);
                                self.room_edge_line_add(write, vertex[2], vertex[0], vertex[1]);
                            }
                        }
                    }
                }
            }
        }

        // Figger the lowest z value in the room...
        if self.display.volumetric_shadows_on {
            read = vertex_data;
            self.mem.set_f32(GLOBAL_VOLUMETRIC_SHADOW_VECTOR_XYZZ + 12, 0.0);
            for _i in 0..self.room.global_num_vertex {
                let fz = self.mem.f32(read + 8);
                self.mem.set_f32(
                    GLOBAL_VOLUMETRIC_SHADOW_VECTOR_XYZZ + 12,
                    if fz < self.mem.f32(GLOBAL_VOLUMETRIC_SHADOW_VECTOR_XYZZ + 12) {
                        fz
                    } else {
                        self.mem.f32(GLOBAL_VOLUMETRIC_SHADOW_VECTOR_XYZZ + 12)
                    },
                );
                read += 26;
            }
            self.mem.set_f32(
                GLOBAL_VOLUMETRIC_SHADOW_VECTOR_XYZZ + 12,
                self.mem.f32(GLOBAL_VOLUMETRIC_SHADOW_VECTOR_XYZZ + 12) - 0.1,
            );
        }

        // Unseed the random number generator...
        self.random.next_random = old_seed;

        self.mem.leave(stack);
        true
    }

    /// This function projects an xy screen point onto the 0 z plane of the room editor,
    /// and returns that position...
    pub fn room_get_point_xyz(
        &mut self,
        percent_x: f32,
        percent_y: f32,
        final_x: Ptr,
        final_y: Ptr,
        final_z: Ptr,
        scale: f32,
        z_finder_mode: bool,
        snap_mode: bool,
    ) {
        let stack = self.mem.enter();
        let normal_xyz = self.mem.alloca(12); // [f32; 3]

        // Scooch the camera back a bit, so I can find the corners by goin' forward...
        self.mem.set_f32(
            WINDOW3D_CAMERA_XYZ,
            self.mem.f32(WINDOW3D_CAMERA_XYZ) - (self.mem.f32(ROTATE_CAMERA_MATRIX + 4) * SCREEN_FORE_SCALE),
        );
        self.mem.set_f32(
            WINDOW3D_CAMERA_XYZ + 4,
            self.mem.f32(WINDOW3D_CAMERA_XYZ + 4) - (self.mem.f32(ROTATE_CAMERA_MATRIX + 20) * SCREEN_FORE_SCALE),
        );
        self.mem.set_f32(
            WINDOW3D_CAMERA_XYZ + 8,
            self.mem.f32(WINDOW3D_CAMERA_XYZ + 8) - (self.mem.f32(ROTATE_CAMERA_MATRIX + 36) * SCREEN_FORE_SCALE),
        );

        // Find the screen corners
        // Top corners...
        let mut corner: u16 = 0;
        let mut screen_corner_xyz: [[f32; 3]; 4] = [[0.0; 3]; 4];
        for i in 0..2u16 {
            screen_corner_xyz[corner as usize][X] = self.mem.f32(WINDOW3D_CAMERA_XYZ)
                + self.mem.f32(ROTATE_CAMERA_MATRIX) * self.display.screen_frustum_x * (((i as i32) << 1) - 1) as f32
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 4) * SCREEN_FORE_SCALE
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 8) * self.display.screen_frustum_y;
            screen_corner_xyz[corner as usize][Y] = self.mem.f32(WINDOW3D_CAMERA_XYZ + 4)
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 16)
                    * self.display.screen_frustum_x
                    * (((i as i32) << 1) - 1) as f32
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 20) * SCREEN_FORE_SCALE
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 24) * self.display.screen_frustum_y;
            screen_corner_xyz[corner as usize][Z] = self.mem.f32(WINDOW3D_CAMERA_XYZ + 8)
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 32)
                    * self.display.screen_frustum_x
                    * (((i as i32) << 1) - 1) as f32
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 36) * SCREEN_FORE_SCALE
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 40) * self.display.screen_frustum_y;
            corner += 1;
        }
        // Bottom corners...
        corner = 3;
        for i in 0..2u16 {
            screen_corner_xyz[corner as usize][X] = self.mem.f32(WINDOW3D_CAMERA_XYZ)
                + self.mem.f32(ROTATE_CAMERA_MATRIX) * self.display.screen_frustum_x * (((i as i32) << 1) - 1) as f32
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 4) * SCREEN_FORE_SCALE
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 8) * -self.display.screen_frustum_y;
            screen_corner_xyz[corner as usize][Y] = self.mem.f32(WINDOW3D_CAMERA_XYZ + 4)
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 16)
                    * self.display.screen_frustum_x
                    * (((i as i32) << 1) - 1) as f32
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 20) * SCREEN_FORE_SCALE
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 24) * -self.display.screen_frustum_y;
            screen_corner_xyz[corner as usize][Z] = self.mem.f32(WINDOW3D_CAMERA_XYZ + 8)
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 32)
                    * self.display.screen_frustum_x
                    * (((i as i32) << 1) - 1) as f32
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 36) * SCREEN_FORE_SCALE
                + self.mem.f32(ROTATE_CAMERA_MATRIX + 40) * -self.display.screen_frustum_y;
            corner -= 1;
        }
        let mut screen_point_xyz: [f32; 3] = [0.0; 3];

        // Use the screen corner positions to find where our screen point is between 'em...
        screen_point_xyz[X] = screen_corner_xyz[2][X] * percent_x + screen_corner_xyz[3][X] * (1.0 - percent_x); // Point along bottom of screen...
        screen_point_xyz[Y] = screen_corner_xyz[2][Y] * percent_x + screen_corner_xyz[3][Y] * (1.0 - percent_x);
        screen_point_xyz[Z] = screen_corner_xyz[2][Z] * percent_x + screen_corner_xyz[3][Z] * (1.0 - percent_x);
        let mut vector_xyz: [f32; 3] = [0.0; 3];
        vector_xyz[X] = screen_corner_xyz[1][X] * percent_x + screen_corner_xyz[0][X] * (1.0 - percent_x); // Point along top of screen...
        vector_xyz[Y] = screen_corner_xyz[1][Y] * percent_x + screen_corner_xyz[0][Y] * (1.0 - percent_x);
        vector_xyz[Z] = screen_corner_xyz[1][Z] * percent_x + screen_corner_xyz[0][Z] * (1.0 - percent_x);
        screen_point_xyz[X] = screen_point_xyz[X] * percent_y + vector_xyz[X] * (1.0 - percent_y); // Final point projected between 3D onscreen corner locations
        screen_point_xyz[Y] = screen_point_xyz[Y] * percent_y + vector_xyz[Y] * (1.0 - percent_y);
        screen_point_xyz[Z] = screen_point_xyz[Z] * percent_y + vector_xyz[Z] * (1.0 - percent_y);

        // Use that screen point position to calculate the screen point ray...
        vector_xyz[X] = screen_point_xyz[X] - self.mem.f32(WINDOW3D_CAMERA_XYZ);
        vector_xyz[Y] = screen_point_xyz[Y] - self.mem.f32(WINDOW3D_CAMERA_XYZ + 4);
        vector_xyz[Z] = screen_point_xyz[Z] - self.mem.f32(WINDOW3D_CAMERA_XYZ + 8);

        // Two possible operation modes...
        if z_finder_mode {
            // We want to find the z at the given xy location (we're holding shift for a riser line)...
            // To do that, we collide our ray with the plane that runs through our xy location and
            // whose normal is opposite our camera fore xyz...  Find point where dot product is 0...
            self.mem.set_f32(normal_xyz, self.mem.f32(ROTATE_CAMERA_MATRIX + 4));
            self.mem.set_f32(normal_xyz + 4, self.mem.f32(ROTATE_CAMERA_MATRIX + 20));
            self.mem.set_f32(normal_xyz + 8, 0.0); // rotate_camera_matrix[9];
            let mut distance = self.vector_length(normal_xyz);
            if distance > 0.0 {
                self.mem.set_f32(normal_xyz, self.mem.f32(normal_xyz) / distance);
                self.mem.set_f32(normal_xyz + 4, self.mem.f32(normal_xyz + 4) / distance);
                distance = (self.mem.f32(normal_xyz) * self.mem.f32(final_x)
                    - self.mem.f32(normal_xyz) * screen_point_xyz[X]
                    + self.mem.f32(normal_xyz + 4) * self.mem.f32(final_y)
                    - self.mem.f32(normal_xyz + 4) * screen_point_xyz[Y])
                    / (self.mem.f32(normal_xyz + 4) * vector_xyz[Y] + self.mem.f32(normal_xyz) * vector_xyz[X]);
                self.mem.set_f32(final_z, screen_point_xyz[Z] + vector_xyz[Z] * distance);
            }
        } else {
            // Collide the screen point ray with our 0-z plane...
            // Collide with our current z position's plane...
            let distance = (self.mem.f32(WINDOW3D_CAMERA_XYZ + 8) - self.mem.f32(final_z)) / -vector_xyz[Z];
            self.mem.set_f32(final_x, self.mem.f32(WINDOW3D_CAMERA_XYZ) + distance * vector_xyz[X]);
            self.mem.set_f32(final_y, self.mem.f32(WINDOW3D_CAMERA_XYZ + 4) + distance * vector_xyz[Y]);
        }

        // Snap to nearest foot...
        if snap_mode {
            self.mem.set_f32(final_x, self.mem.f32(final_x) as i32 as f32);
            self.mem.set_f32(final_y, self.mem.f32(final_y) as i32 as f32);
            self.mem.set_f32(final_z, self.mem.f32(final_z) as i32 as f32);
        }

        // Limit x and y locations by scale...
        self.mem.set_f32(final_x, self.mem.f32(final_x).max(-scale).min(scale));
        self.mem.set_f32(final_y, self.mem.f32(final_y).max(-scale).min(scale));

        // Limit z by room pit level...
        self.mem.set_f32(final_z, self.mem.f32(final_z).max(ROOM_PIT_LOW_LEVEL).min(-ROOM_PIT_LOW_LEVEL));

        // Restore the camera to where it was...
        self.mem.set_f32(
            WINDOW3D_CAMERA_XYZ,
            self.mem.f32(WINDOW3D_CAMERA_XYZ) + (self.mem.f32(ROTATE_CAMERA_MATRIX + 4) * SCREEN_FORE_SCALE),
        );
        self.mem.set_f32(
            WINDOW3D_CAMERA_XYZ + 4,
            self.mem.f32(WINDOW3D_CAMERA_XYZ + 4) + (self.mem.f32(ROTATE_CAMERA_MATRIX + 20) * SCREEN_FORE_SCALE),
        );
        self.mem.set_f32(
            WINDOW3D_CAMERA_XYZ + 8,
            self.mem.f32(WINDOW3D_CAMERA_XYZ + 8) + (self.mem.f32(ROTATE_CAMERA_MATRIX + 36) * SCREEN_FORE_SCALE),
        );
        self.mem.leave(stack);
    }

    /// This function moves vertices and stuff around in an SRF file
    pub fn room_srf_move(&mut self) {
        let mut rotate_matrix: [f32; 9] = [0.0; 9];

        // Move, Rotate, or Scale selected vertices...
        if self.render.selection_move == MOVE_MODE_ROTATE {
            // Build the rotation matrix...
            let mut x = self.mem.f32(SELECT_OFFSET_XYZ) - self.mem.f32(SELECT_CENTER_XYZ);
            let mut y = self.mem.f32(SELECT_OFFSET_XYZ + 4) - self.mem.f32(SELECT_CENTER_XYZ + 4);
            let z: f32 = 0.0;
            let distance = sqrt(x * x + y * y + z * z);
            if distance > 0.20 {
                // Start from identity
                rotate_matrix[0] = 1.0;
                rotate_matrix[3] = 0.0;
                rotate_matrix[6] = 0.0;
                rotate_matrix[1] = 0.0;
                rotate_matrix[4] = 1.0;
                rotate_matrix[7] = 0.0;
                rotate_matrix[2] = 0.0;
                rotate_matrix[5] = 0.0;
                rotate_matrix[8] = 1.0;
                x /= distance;
                y /= distance;

                // Rotation in XY plane (top)
                rotate_matrix[0] = y;
                rotate_matrix[3] = x;
                rotate_matrix[1] = -x;
                rotate_matrix[4] = y;
            } else {
                return;
            }
        }

        for index in 0..self.room.room_select_num {
            let mut x: f32 = 0.0;
            let mut y: f32 = 0.0;
            let mut z: f32 = 0.0;
            if self.room.room_select_axes[index as usize] > 0 {
                x = self.mem.f32(ROOM_SELECT_XYZ + index as u32 * 12);
            }
            if self.room.room_select_axes[index as usize] > 1 {
                y = self.mem.f32(ROOM_SELECT_XYZ + index as u32 * 12 + 4);
            }
            if self.room.room_select_axes[index as usize] > 2 {
                z = self.mem.f32(ROOM_SELECT_XYZ + index as u32 * 12 + 8);
            }

            if self.render.selection_move == MOVE_MODE_MOVE {
                // Translation
                x += self.mem.f32(SELECT_OFFSET_XYZ) - self.mem.f32(SELECT_CENTER_XYZ);
                y += self.mem.f32(SELECT_OFFSET_XYZ + 4) - self.mem.f32(SELECT_CENTER_XYZ + 4);
                z += self.mem.f32(SELECT_OFFSET_XYZ + 8) - self.mem.f32(SELECT_CENTER_XYZ + 8);
            } else if self.render.selection_move == MOVE_MODE_SCALE {
                // Scaling
                x = (x - self.mem.f32(SELECT_CENTER_XYZ))
                    * (1.0 + 0.05 * (self.mem.f32(SELECT_OFFSET_XYZ) - self.mem.f32(SELECT_CENTER_XYZ)))
                    + self.mem.f32(SELECT_CENTER_XYZ);
                y = (y - self.mem.f32(SELECT_CENTER_XYZ + 4))
                    * (1.0 + 0.05 * (self.mem.f32(SELECT_OFFSET_XYZ + 4) - self.mem.f32(SELECT_CENTER_XYZ + 4)))
                    + self.mem.f32(SELECT_CENTER_XYZ + 4);
                z = (z - self.mem.f32(SELECT_CENTER_XYZ + 8))
                    * (1.0 + 0.05 * (self.mem.f32(SELECT_OFFSET_XYZ + 8) - self.mem.f32(SELECT_CENTER_XYZ + 8)))
                    + self.mem.f32(SELECT_CENTER_XYZ + 8);
            } else if self.render.selection_move == MOVE_MODE_ROTATE {
                // Rotation
                x -= self.mem.f32(SELECT_CENTER_XYZ);
                y -= self.mem.f32(SELECT_CENTER_XYZ + 4);
                z -= self.mem.f32(SELECT_CENTER_XYZ + 8);
                let tx = x * rotate_matrix[0] + y * rotate_matrix[3] + z * rotate_matrix[6];
                let ty = x * rotate_matrix[1] + y * rotate_matrix[4] + z * rotate_matrix[7];
                let tz = x * rotate_matrix[2] + y * rotate_matrix[5] + z * rotate_matrix[8];
                x = tx + self.mem.f32(SELECT_CENTER_XYZ);
                y = ty + self.mem.f32(SELECT_CENTER_XYZ + 4);
                z = tz + self.mem.f32(SELECT_CENTER_XYZ + 8);
            }

            // Bounds
            x = x.max(-100.0).min(100.0);
            y = y.max(-100.0).min(100.0);
            z = z.max(ROOM_PIT_LOW_LEVEL).min(-ROOM_PIT_LOW_LEVEL);

            // Save
            if self.room.room_select_axes[index as usize] > 0 {
                self.sdf_write_unsigned_short(
                    self.mem.u32(ROOM_SELECT_DATA + index as u32 * 4),
                    (x * 256.0) as i32 as i16 as u16,
                );
            }
            if self.room.room_select_axes[index as usize] > 1 {
                self.sdf_write_unsigned_short(
                    self.mem.u32(ROOM_SELECT_DATA + index as u32 * 4) + 2,
                    (y * 256.0) as i32 as i16 as u16,
                );
            }
            if self.room.room_select_axes[index as usize] > 2 {
                self.sdf_write_unsigned_short(
                    self.mem.u32(ROOM_SELECT_DATA + index as u32 * 4) + 4,
                    (z * 256.0) as i32 as i16 as u16,
                );
            }
        }
    }

    /// This function goes through all of the triangles in an SRF file, replacing any reference to the given vertex
    /// with another...  if vertex_was_deleted, then we need to shuffle back our references instead...
    pub fn room_srf_triangle_vertex_replace(
        &mut self,
        data: Ptr,
        vertex_to_replace: u16,
        vertex_to_use_instead: u16,
        vertex_was_deleted: bool,
    ) {
        let mut triangle_data = data + self.sdf_read_unsigned_int(data + SRF_TRIANGLE_OFFSET);
        for _texture in 0..MAX_ROOM_TEXTURE {
            let num_triangle = self.sdf_read_unsigned_short(triangle_data);
            triangle_data += 2;
            for _i in 0..num_triangle {
                // Make sure we don't get two of the same vertex...  Can't have a triangle from vertex 1->2->1...
                let mut skip_triangle = false;
                if !vertex_was_deleted {
                    for _j in 0..3u16 {
                        let vertex = self.sdf_read_unsigned_short(triangle_data);
                        if vertex == vertex_to_use_instead {
                            skip_triangle = true;
                        }
                        triangle_data += 4;
                    }
                    triangle_data -= 12;

                    if skip_triangle {
                        for _j in 0..3u16 {
                            triangle_data += 4;
                        }
                        triangle_data -= 12;
                    }
                }

                if skip_triangle {
                    // Should only happen if !vertex_was_deleted...
                    triangle_data += 12;
                } else {
                    for _j in 0..3u16 {
                        let vertex = self.sdf_read_unsigned_short(triangle_data);
                        if vertex_was_deleted {
                            // Shuffle back any higher value...
                            if vertex > vertex_to_replace {
                                self.sdf_write_unsigned_short(triangle_data, vertex - 1);
                            }
                        } else if vertex == vertex_to_replace {
                            // Exchange the old value for the new...
                            self.sdf_write_unsigned_short(triangle_data, vertex_to_use_instead);
                        }
                        triangle_data += 4;
                    }
                }
            }
        }
    }

    /// This function goes through all of the triangles in an SRF file, shufflin' back our
    /// references...
    pub fn room_srf_triangle_tex_vertex_replace(&mut self, data: Ptr, tex_vertex_to_replace: u16) {
        let mut triangle_data = data + self.sdf_read_unsigned_int(data + SRF_TRIANGLE_OFFSET);
        for _texture in 0..MAX_ROOM_TEXTURE {
            let num_triangle = self.sdf_read_unsigned_short(triangle_data);
            triangle_data += 2;
            for _i in 0..num_triangle {
                for _j in 0..3u16 {
                    triangle_data += 2;
                    let tex_vertex = self.sdf_read_unsigned_short(triangle_data);
                    // Shuffle back any higher value...
                    if tex_vertex > tex_vertex_to_replace {
                        self.sdf_write_unsigned_short(triangle_data, tex_vertex - 1);
                    }
                    triangle_data += 2;
                }
            }
        }
    }

    /// This function clears out the minimap...
    pub fn room_srf_minimap_clear(&mut self, data: Ptr) {
        let mut minimap_data = data + self.sdf_read_unsigned_int(data + SRF_MINIMAP_OFFSET);
        let num_minimap_triangle = self.sdf_read_unsigned_short(minimap_data);
        minimap_data += 2;
        if self.sdf_insert_data(minimap_data, NULL, -6 * num_minimap_triangle as i32) {
            // Deleted all minimap triangles...
            minimap_data -= 2;
            self.sdf_write_unsigned_short(minimap_data, 0);
        }
    }

    /// This function clears out the entire exterior wall list if vertex is present, or if
    /// force_clear is set...  If any vertex in the chain is > vertex, the chain's vertex numbers
    /// are decremented...
    pub fn room_srf_clear_exterior(&mut self, data: Ptr, vertex: u16, mut force_clear: bool) {
        // Check if the given vertex is in the exterior wall list...
        if force_clear {
        } else {
            let mut exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
            let num_exterior_wall = self.sdf_read_unsigned_short(exterior_wall_data);
            exterior_wall_data += 2;
            for _i in 0..num_exterior_wall {
                let mut chain_vertex = self.sdf_read_unsigned_short(exterior_wall_data);
                if chain_vertex == vertex {
                    // The vertex is present in the exterior wall chain...
                    force_clear = true;
                } else {
                    // Vertex is marked for deletion, so later references gotta get scooched back...
                    if chain_vertex > vertex {
                        chain_vertex -= 1;
                        self.sdf_write_unsigned_short(exterior_wall_data, chain_vertex);
                    }
                }
                exterior_wall_data += 3;
            }
        }

        // Clear out the exterior wall...
        if force_clear {
            // Clear the minimap too...
            self.room_srf_minimap_clear(data);

            let mut exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
            let num_exterior_wall = self.sdf_read_unsigned_short(exterior_wall_data);
            exterior_wall_data += 2;
            if self.sdf_insert_data(exterior_wall_data, NULL, -3 * num_exterior_wall as i32) {
                // Deleted all of the walls okay...
                exterior_wall_data -= 2;
                self.sdf_write_unsigned_short(exterior_wall_data, 0);
            }
        }
    }

    /// This function adds the next vertex in the exterior wall chain...  Returns TRUE if it worked...
    pub fn room_srf_add_next_exterior_wall(&mut self, data: Ptr, vertex: u16) -> bool {
        let mut exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
        let mut num_exterior_wall = self.sdf_read_unsigned_short(exterior_wall_data);
        exterior_wall_data += 2;

        exterior_wall_data += num_exterior_wall as u32 * 3;
        if self.sdf_insert_data(exterior_wall_data, NULL, 3) {
            // Add the next vertex, and flags for the next segment...
            self.sdf_write_unsigned_short(exterior_wall_data, vertex);
            self.mem[exterior_wall_data + 2] = 0;

            // Modify the number of vertices in the chain...
            exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
            num_exterior_wall += 1;
            self.sdf_write_unsigned_short(exterior_wall_data, num_exterior_wall);
            return true;
        }
        false
    }

    /// This function goes through all of the exterior walls in an SRF file, replacing any reference to the given vertex
    /// with another...
    pub fn room_srf_exterior_wall_vertex_replace(
        &mut self,
        data: Ptr,
        vertex_to_replace: u16,
        vertex_to_use_instead: u16,
    ) {
        // First check to see if both the vertex_to_replace and the vertex_to_use_instead are part of the
        // exterior wall chain...  If they are, we'd better just clear the chain (or it'll be complicated)
        // (and we don't want that)...
        let mut exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
        let mut num_exterior_wall = self.sdf_read_unsigned_short(exterior_wall_data);
        exterior_wall_data += 2;
        let mut found_to_replace = false;
        let mut found_to_use = false;
        for _i in 0..num_exterior_wall {
            let vertex = self.sdf_read_unsigned_short(exterior_wall_data);
            if vertex == vertex_to_replace {
                found_to_replace = true;
            }
            if vertex == vertex_to_use_instead {
                found_to_use = true;
            }
            exterior_wall_data += 3;
        }
        if found_to_use && found_to_replace {
            self.room_srf_clear_exterior(data, 0, true);
            return;
        }

        // Otherwise go through and do replacement...
        exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
        num_exterior_wall = self.sdf_read_unsigned_short(exterior_wall_data);
        exterior_wall_data += 2;
        for _i in 0..num_exterior_wall {
            let vertex = self.sdf_read_unsigned_short(exterior_wall_data);
            if vertex == vertex_to_replace {
                self.sdf_write_unsigned_short(exterior_wall_data, vertex_to_use_instead);
            }
            exterior_wall_data += 3;
        }
    }

    /// This function returns the exterior wall flags for a given segment of the exterior wall...
    /// Can also be used to overwrite the existing flags (if overwrite_flags is TRUE)...
    pub fn room_srf_exterior_wall_flags(
        &mut self,
        data: Ptr,
        vertex_a: u16,
        vertex_b: u16,
        overwrite_flags: bool,
        new_flags: u8,
    ) -> u8 {
        let mut exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
        let num_exterior_wall = self.sdf_read_unsigned_short(exterior_wall_data);
        exterior_wall_data += 2;

        let mut j: u16 = 0;
        for i in 0..num_exterior_wall + 1 {
            let k = j; // Last vertex
            j = self.sdf_read_unsigned_short(exterior_wall_data + 3 * (i % num_exterior_wall) as u32); // Current vertex
            let mut flags = self.mem[exterior_wall_data + 3 * (i % num_exterior_wall) as u32 + 2]; // Flags for current vertex

            if i > 0 && (j == vertex_a || j == vertex_b) && (k == vertex_a || k == vertex_b) {
                // We found our segment...
                if overwrite_flags {
                    self.mem[exterior_wall_data + 3 * (i % num_exterior_wall) as u32 + 2] = new_flags;
                    flags = new_flags;
                }
                return flags;
            }
        }
        255
    }

    /// This function deletes a given triangle...  If all of the vertices are the same number it
    /// deletes any triangle connected to that vertex...  Returns TRUE if it deleted anything...
    pub fn room_srf_delete_triangle(&mut self, data: Ptr, vertex_a: u16, vertex_b: u16, vertex_c: u16) -> bool {
        let mut delete_okay = false;
        let delete_connected = vertex_a == vertex_b && vertex_b == vertex_c;
        let mut triangle_data = data + self.sdf_read_unsigned_int(data + SRF_TRIANGLE_OFFSET);
        for _texture in 0..MAX_ROOM_TEXTURE {
            let num_write = triangle_data;
            let mut num_triangle = self.sdf_read_unsigned_short(triangle_data);
            triangle_data += 2;
            let mut i: u16 = 0;
            while i < num_triangle {
                // Look for matching vertices in this triangle...
                let mut match_count: u8 = 0;
                for _j in 0..3u16 {
                    let vertex = self.sdf_read_unsigned_short(triangle_data);
                    if vertex == vertex_a || vertex == vertex_b || vertex == vertex_c {
                        match_count += 1;
                    }
                    triangle_data += 4;
                }

                if match_count == 3 || (match_count > 0 && delete_connected) {
                    // This triangle should be deleted...
                    triangle_data -= 12;
                    if self.sdf_insert_data(triangle_data, NULL, -12) {
                        // We deleted the triangle okay...
                        num_triangle -= 1;
                        self.sdf_write_unsigned_short(num_write, num_triangle);
                        delete_okay = true;
                        i -= 1;
                    } else {
                        // Had trouble with the delete...
                        triangle_data += 12;
                    }
                }
                i += 1;
            }
        }
        delete_okay
    }

    /// This function adds a new waypoint to the srf file, returning TRUE if it worked...
    /// Also screws up the waypoint optimization table (to be rebuilt on save)...
    pub fn room_srf_add_waypoint(&mut self, data: Ptr, x: f32, y: f32) -> bool {
        let mut waypoint_data = data + self.sdf_read_unsigned_int(data + SRF_WAYPOINT_OFFSET);
        let mut num_waypoint = self.mem[waypoint_data];
        waypoint_data += 2;
        if num_waypoint < MAX_ROOM_WAYPOINT {
            waypoint_data += num_waypoint as u32 * 4;
            let table_entries_to_add =
                (num_waypoint as u16 + 1) * (num_waypoint as u16 + 1) - num_waypoint as u16 * num_waypoint as u16;
            if self.sdf_insert_data(waypoint_data, NULL, 4 + table_entries_to_add as i32) {
                // New waypoint added successfully...  Now set the positions...
                // Don't worry about the table data...
                let mut value = (x * 256.0) as i32 as i16;
                self.sdf_write_unsigned_short(waypoint_data, value as u16);
                value = (y * 256.0) as i32 as i16;
                self.sdf_write_unsigned_short(waypoint_data + 2, value as u16);
                num_waypoint += 1;
                waypoint_data = data + self.sdf_read_unsigned_int(data + SRF_WAYPOINT_OFFSET);
                self.mem[waypoint_data] = num_waypoint;
                return true;
            }
        }
        false
    }

    /// This function goes through all of the waypoint lines in an SRF file, scooching
    /// back all references after a given waypoint...
    pub fn room_srf_waypoint_replace(&mut self, data: Ptr, waypoint_to_replace: u8) {
        let mut waypoint_data = data + self.sdf_read_unsigned_int(data + SRF_WAYPOINT_OFFSET);
        let num_waypoint = self.mem[waypoint_data];
        waypoint_data += 2;
        waypoint_data += num_waypoint as u32 * 4 + num_waypoint as u32 * num_waypoint as u32;
        let mut num_waypoint_line = self.sdf_read_unsigned_short(waypoint_data);
        waypoint_data += 2;
        num_waypoint_line *= 2; // Two waypoints per line...
        for _i in 0..num_waypoint_line {
            let waypoint = self.mem[waypoint_data];
            if waypoint > waypoint_to_replace {
                self.mem[waypoint_data] = waypoint - 1;
            }
            waypoint_data += 1;
        }
    }

    /// This function links two waypoints in an SRF file, returning TRUE if it worked...
    pub fn room_srf_link_waypoint(&mut self, data: Ptr, first: u8, second: u8) -> bool {
        // Error check...
        if first == second {
            return false;
        }

        let mut waypoint_data = data + self.sdf_read_unsigned_int(data + SRF_WAYPOINT_OFFSET);
        let num_waypoint = self.mem[waypoint_data];
        waypoint_data += 2;
        waypoint_data += num_waypoint as u32 * 4 + num_waypoint as u32 * num_waypoint as u32;
        let mut num_waypoint_line = self.sdf_read_unsigned_short(waypoint_data);
        waypoint_data += 2;
        if num_waypoint_line < 65535 {
            // Check for existing link...
            for _i in 0..num_waypoint_line {
                let j = self.mem[waypoint_data];
                waypoint_data += 1;
                let k = self.mem[waypoint_data];
                waypoint_data += 1;
                if (j == first || j == second) && (k == first || k == second) {
                    // These two waypoints are already linked...
                    return false;
                }
            }

            // Should now be ready to add a new link...
            if self.sdf_insert_data(waypoint_data, NULL, 2) {
                num_waypoint_line += 1;
                self.mem[waypoint_data] = first;
                waypoint_data += 1;
                self.mem[waypoint_data] = second;
                waypoint_data += 1;
                waypoint_data -= num_waypoint_line as u32 * 2;
                waypoint_data -= 2;
                self.sdf_write_unsigned_short(waypoint_data, num_waypoint_line);
                return true;
            }
        }
        false
    }

    /// This function unlinks two waypoints in an SRF file, or unlinks all connected to a single waypoint
    /// (if first == second)...  Returns TRUE if any were unlinked...
    pub fn room_srf_unlink_waypoint(&mut self, data: Ptr, first: u8, second: u8) -> bool {
        let mut worked = false;
        let mut waypoint_data = data + self.sdf_read_unsigned_int(data + SRF_WAYPOINT_OFFSET);
        let num_waypoint = self.mem[waypoint_data];
        waypoint_data += 2;
        waypoint_data += num_waypoint as u32 * 4 + num_waypoint as u32 * num_waypoint as u32;
        let mut num_waypoint_line = self.sdf_read_unsigned_short(waypoint_data);
        waypoint_data += 2;

        // Check for existing link...
        let mut i: u16 = 0;
        while i < num_waypoint_line {
            let j = self.mem[waypoint_data];
            waypoint_data += 1;
            let k = self.mem[waypoint_data];
            waypoint_data += 1;
            if (j == first || k == first) && (j == second || k == second || first == second) {
                // Found a link...
                waypoint_data -= 2;
                if self.sdf_insert_data(waypoint_data, NULL, -2) {
                    num_waypoint_line -= 1;
                    waypoint_data -= i as u32 * 2;
                    waypoint_data -= 2;
                    self.sdf_write_unsigned_short(waypoint_data, num_waypoint_line);
                    worked = true;
                    waypoint_data += 2;
                    waypoint_data += i as u32 * 2;
                    i -= 1; // Undo next increment...
                } else {
                    // Couldn't delete for some reason...
                    waypoint_data += 2;
                }
            }
            i += 1;
        }
        worked
    }

    /// This function deletes a waypoint from an SRF file, and returns TRUE if it worked...
    pub fn room_srf_delete_waypoint(&mut self, data: Ptr, waypoint: u8) -> bool {
        // Delete any waypoint links...
        self.room_srf_unlink_waypoint(data, waypoint, waypoint);

        // Now try to delete the waypoint...
        let mut waypoint_data = data + self.sdf_read_unsigned_int(data + SRF_WAYPOINT_OFFSET);
        let mut num_waypoint = self.mem[waypoint_data];
        waypoint_data += 2;
        if waypoint < num_waypoint {
            // Delete table data first...
            let table_entries_to_delete =
                num_waypoint as u16 * num_waypoint as u16 - (num_waypoint as u16 - 1) * (num_waypoint as u16 - 1);
            if self.sdf_insert_data(waypoint_data + num_waypoint as u32 * 4, NULL, -(table_entries_to_delete as i32)) {
                waypoint_data += waypoint as u32 * 4;
                if self.sdf_insert_data(waypoint_data, NULL, -4) {
                    // Waypoint deleted successfully...
                    num_waypoint -= 1;
                    waypoint_data = data + self.sdf_read_unsigned_int(data + SRF_WAYPOINT_OFFSET);
                    self.mem[waypoint_data] = num_waypoint;

                    // Need to scooch back any waypoint link references...
                    self.room_srf_waypoint_replace(data, waypoint);
                    return true;
                } else {
                    // Uh, oh...  We deleted the waypoint's table data, but then had trouble with the waypoint itself...
                    // Our data is gonna be all messed up...  This shouldn't happen (hopefully)...
                    self.mem.set_str(DEBUG_STRING, "CRITICAL DELETE WAYPOINT ERROR");
                    log!("ERROR:  CRITICAL DELETE WAYPOINT ERROR");
                }
            }
        }
        false
    }

    /// This function builds the waypoint to waypoint lookup table for an SRF file (COMPRESSED...)
    pub fn room_srf_build_waypoint_table(&mut self, srf_file: Ptr) {
        // Decode waypoint information...
        let waypoint_data = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_WAYPOINT_OFFSET);
        let num_waypoint = self.mem[waypoint_data];
        let waypoint_line_data =
            waypoint_data + 2 + num_waypoint as u32 * 4 + num_waypoint as u32 * num_waypoint as u32;

        for i in 0..num_waypoint {
            self.room_srf_find_goto_waypoint(waypoint_data, waypoint_line_data, i);
        }
    }

    /// This function adds a new bridge to the srf file, returning TRUE if it worked...
    pub fn room_srf_add_bridge(&mut self, data: Ptr, ax: f32, ay: f32, bx: f32, by: f32) -> bool {
        let mut bridge_data = data + self.sdf_read_unsigned_int(data + SRF_BRIDGE_OFFSET);
        let mut num_bridge = self.mem[bridge_data];
        bridge_data += 2;

        if num_bridge < 255 {
            bridge_data += num_bridge as u32 * 8;
            if self.sdf_insert_data(bridge_data, NULL, 8) {
                // New bridge added successfully...  Now set the positions...
                let mut value = (ax * 256.0) as i32 as i16;
                self.sdf_write_unsigned_short(bridge_data, value as u16);
                value = (ay * 256.0) as i32 as i16;
                self.sdf_write_unsigned_short(bridge_data + 2, value as u16);
                value = (bx * 256.0) as i32 as i16;
                self.sdf_write_unsigned_short(bridge_data + 4, value as u16);
                value = (by * 256.0) as i32 as i16;
                self.sdf_write_unsigned_short(bridge_data + 6, value as u16);
                num_bridge += 1;
                bridge_data = data + self.sdf_read_unsigned_int(data + SRF_BRIDGE_OFFSET);
                self.mem[bridge_data] = num_bridge;
                return true;
            }
        }
        false
    }

    /// This function deletes a bridge from the srf file, returning TRUE if it worked...
    pub fn room_srf_delete_bridge(&mut self, data: Ptr, bridge_to_delete: u8) -> bool {
        let mut bridge_data = data + self.sdf_read_unsigned_int(data + SRF_BRIDGE_OFFSET);
        let mut num_bridge = self.mem[bridge_data];
        bridge_data += 2;
        if bridge_to_delete < num_bridge {
            bridge_data += bridge_to_delete as u32 * 8;
            if self.sdf_insert_data(bridge_data, NULL, -8) {
                // Bridge deleted successfully...
                num_bridge -= 1;
                bridge_data = data + self.sdf_read_unsigned_int(data + SRF_BRIDGE_OFFSET);
                self.mem[bridge_data] = num_bridge;
                return true;
            }
        }
        false
    }

    /// This function does a 2D line-line intersection test...  Line from a to b, line from c to d...
    /// Returns TRUE if there's a collision...
    pub fn room_srf_intersection_helper(&self, a_xy: Ptr, b_xy: Ptr, c_xy: Ptr, d_xy: Ptr) -> bool {
        let mut normal_xy: [f32; 2] = [0.0; 2];

        // Check points a and b against line cd...
        normal_xy[X] = self.mem.f32(c_xy + 4) - self.mem.f32(d_xy + 4);
        normal_xy[Y] = self.mem.f32(d_xy) - self.mem.f32(c_xy);
        let mut temp_xy: [f32; 2] = [0.0; 2];
        temp_xy[X] = self.mem.f32(a_xy) - self.mem.f32(c_xy);
        temp_xy[Y] = self.mem.f32(a_xy + 4) - self.mem.f32(c_xy + 4);
        let dota = normal_xy[X] * temp_xy[X] + normal_xy[Y] * temp_xy[Y];
        temp_xy[X] = self.mem.f32(b_xy) - self.mem.f32(c_xy);
        temp_xy[Y] = self.mem.f32(b_xy + 4) - self.mem.f32(c_xy + 4);
        let dotb = normal_xy[X] * temp_xy[X] + normal_xy[Y] * temp_xy[Y];
        if (dota >= 0.0 && dotb >= 0.0) || (dota <= 0.0 && dotb <= 0.0) {
            // Both points (a & b) are on the same side of line cd...
            return false;
        }

        // Check points c and d against line ab...
        normal_xy[X] = self.mem.f32(a_xy + 4) - self.mem.f32(b_xy + 4);
        normal_xy[Y] = self.mem.f32(b_xy) - self.mem.f32(a_xy);
        temp_xy[X] = self.mem.f32(c_xy) - self.mem.f32(a_xy);
        temp_xy[Y] = self.mem.f32(c_xy + 4) - self.mem.f32(a_xy + 4);
        let dotc = normal_xy[X] * temp_xy[X] + normal_xy[Y] * temp_xy[Y];
        temp_xy[X] = self.mem.f32(d_xy) - self.mem.f32(a_xy);
        temp_xy[Y] = self.mem.f32(d_xy + 4) - self.mem.f32(a_xy + 4);
        let dotd = normal_xy[X] * temp_xy[X] + normal_xy[Y] * temp_xy[Y];
        if (dotc >= 0.0 && dotd >= 0.0) || (dotc <= 0.0 && dotd <= 0.0) {
            // Both points (c & d) are on the same side of line ab...
            return false;
        }
        true
    }

    /// This function attempts to add a triangle to the minimap...  It fails if it intersects
    /// with any existing triangle, or if it's backwards...  returns TRUE if it worked...
    pub fn room_srf_minimap_add_triangle(&mut self, data: Ptr, va: u16, vb: u16, vc: u16) -> bool {
        let stack = self.mem.enter();
        let vc_xyz = self.mem.alloca(12); // [f32; 3]
        let bc_xyz = self.mem.alloca(12); // [f32; 3]
        let normal_xyz = self.mem.alloca(12); // [f32; 3]
        let ab_xyz = self.mem.alloca(12); // [f32; 3]
        let va_xyz = self.mem.alloca(12); // [f32; 3]
        let ra_xyz = self.mem.alloca(12); // [f32; 3]
        let rb_xyz = self.mem.alloca(12); // [f32; 3]

        let mut vertex_data = data + self.sdf_read_unsigned_int(data + SRF_VERTEX_OFFSET);
        vertex_data += 2;
        let mut exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
        let num_exterior_wall = self.sdf_read_unsigned_short(exterior_wall_data);
        exterior_wall_data += 2;
        let mut minimap_data = data + self.sdf_read_unsigned_int(data + SRF_MINIMAP_OFFSET);
        let mut num_minimap_triangle = self.sdf_read_unsigned_short(minimap_data);
        minimap_data += 2;
        let mut vb_xyz: [f32; 3] = [0.0; 3];

        // Error check...
        if num_minimap_triangle < 65535 {
            // Check for inversion...  Vertices must be clockwise to add...
            {
                self.mem.set_f32(
                    va_xyz,
                    self.sdf_read_unsigned_short(vertex_data + va as u32 * 6) as i16 as f32 * ONE_OVER_256,
                );
                self.mem.set_f32(
                    va_xyz + 4,
                    self.sdf_read_unsigned_short(vertex_data + va as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256,
                );
                self.mem.set_f32(va_xyz + 8, 0.0);
            }
            {
                vb_xyz[X] = self.sdf_read_unsigned_short(vertex_data + vb as u32 * 6) as i16 as f32 * ONE_OVER_256;
                vb_xyz[Y] = self.sdf_read_unsigned_short(vertex_data + vb as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256;
                vb_xyz[Z] = 0.0;
            }
            {
                self.mem.set_f32(
                    vc_xyz,
                    self.sdf_read_unsigned_short(vertex_data + vc as u32 * 6) as i16 as f32 * ONE_OVER_256,
                );
                self.mem.set_f32(
                    vc_xyz + 4,
                    self.sdf_read_unsigned_short(vertex_data + vc as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256,
                );
                self.mem.set_f32(vc_xyz + 8, 0.0);
            }
            self.mem.set_f32(ab_xyz, vb_xyz[X] - self.mem.f32(va_xyz));
            self.mem.set_f32(ab_xyz + 4, vb_xyz[Y] - self.mem.f32(va_xyz + 4));
            self.mem.set_f32(ab_xyz + 8, vb_xyz[Z] - self.mem.f32(va_xyz + 8));
            self.mem.set_f32(bc_xyz, self.mem.f32(vc_xyz) - vb_xyz[X]);
            self.mem.set_f32(bc_xyz + 4, self.mem.f32(vc_xyz + 4) - vb_xyz[Y]);
            self.mem.set_f32(bc_xyz + 8, self.mem.f32(vc_xyz + 8) - vb_xyz[Z]);
            self.cross_product(ab_xyz, bc_xyz, normal_xyz);
            if self.mem.f32(normal_xyz + 8) < 0.0 {
                // Inverted...
                self.mem.leave(stack);
                return false;
            }

            // Check for intersections with exterior wall list...
            let read = exterior_wall_data;
            for i in 0..num_exterior_wall {
                let ra = self.sdf_read_unsigned_short(read + i as u32 * 3);
                let rb = self.sdf_read_unsigned_short(read + ((i as i32 + 1) % num_exterior_wall as i32) as u32 * 3);
                {
                    self.mem.set_f32(
                        ra_xyz,
                        self.sdf_read_unsigned_short(vertex_data + ra as u32 * 6) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem.set_f32(
                        ra_xyz + 4,
                        self.sdf_read_unsigned_short(vertex_data + ra as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem.set_f32(ra_xyz + 8, 0.0);
                }
                {
                    self.mem.set_f32(
                        rb_xyz,
                        self.sdf_read_unsigned_short(vertex_data + rb as u32 * 6) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem.set_f32(
                        rb_xyz + 4,
                        self.sdf_read_unsigned_short(vertex_data + rb as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem.set_f32(rb_xyz + 8, 0.0);
                }
                if self.room_srf_intersection_helper(vc_xyz, va_xyz, ra_xyz, rb_xyz) {
                    // Have an intersection...
                    self.mem.leave(stack);
                    return false;
                }
            }

            // Safe to add a new triangle...
            if self.sdf_insert_data(minimap_data, NULL, 6) {
                num_minimap_triangle += 1;
                self.sdf_write_unsigned_short(minimap_data, va);
                self.sdf_write_unsigned_short(minimap_data + 2, vb);
                self.sdf_write_unsigned_short(minimap_data + 4, vc);
                minimap_data -= 2;
                self.sdf_write_unsigned_short(minimap_data, num_minimap_triangle);
                self.mem.leave(stack);
                return true;
            }
        }
        self.mem.leave(stack);
        false
    }

    /// This function builds the minimap from the exterior wall list...
    pub fn room_srf_minimap_build(&mut self, data: Ptr) {
        // Clear out the minimap...
        self.room_srf_minimap_clear(data);

        // Read some info...
        let mut exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
        let num_exterior_wall = self.sdf_read_unsigned_short(exterior_wall_data);
        exterior_wall_data += 2;
        if num_exterior_wall >= 5000 {
            // Error check...
            return;
        }
        let mut build_list: [u16; 5000] = [0; 5000];

        // Fill in the build list with all the vertices of the exterior wall chain...
        for i in 0..num_exterior_wall {
            build_list[i as usize] = self.sdf_read_unsigned_short(exterior_wall_data);
            exterior_wall_data += 3;
        }
        let mut build_list_size = num_exterior_wall;

        // Walk through the build list adding triangles...
        let mut i: u16 = 0;
        let mut trial_count: u16 = 0;
        while build_list_size > 2 && trial_count < 100 {
            // Try to add a new triangle...
            let mut j = ((i as i32 + 1) % build_list_size as i32) as u16;
            let k = ((i as i32 + 2) % build_list_size as i32) as u16;
            let va = build_list[i as usize];
            let vb = build_list[j as usize];
            let vc = build_list[k as usize];
            if self.room_srf_minimap_add_triangle(data, va, vb, vc) {
                // We added the triangle, so remove the second vertex...
                if i > j {
                    // Need to change i if second vertex was lesser...  Wrapped around build list...
                    i -= 1;
                }
                // Now remove j from the build list..
                build_list_size -= 1;
                while j < build_list_size {
                    build_list[j as usize] = build_list[j as usize + 1];
                    j += 1;
                }
                trial_count = 0;
            } else {
                // We were unable to add the triangle, so proceed to the next...
                i = ((i as i32 + 1) % build_list_size as i32) as u16;
            }
            trial_count += 1;
        }
    }

    /// This function adds a new tex vertex to the srf file, returning TRUE if it worked...
    /// Also sets a global variable telling us the number of the new tex vertex...
    pub fn room_srf_add_tex_vertex(&mut self, data: Ptr, x: f32, y: f32) -> bool {
        let mut tex_vertex_data = data + self.sdf_read_unsigned_int(data + SRF_TEX_VERTEX_OFFSET);
        let mut num_tex_vertex = self.sdf_read_unsigned_short(tex_vertex_data);
        tex_vertex_data += 2;

        if num_tex_vertex < 65535 {
            tex_vertex_data += num_tex_vertex as u32 * 4;
            if self.sdf_insert_data(tex_vertex_data, NULL, 4) {
                // New vertex added successfully...  Now set the positions...
                let mut value = (x * 256.0) as i32 as i16;
                self.sdf_write_unsigned_short(tex_vertex_data, value as u16);
                value = (y * 256.0) as i32 as i16;
                self.sdf_write_unsigned_short(tex_vertex_data + 2, value as u16);
                self.room.global_new_tex_vertex = num_tex_vertex;
                num_tex_vertex += 1;
                tex_vertex_data = data + self.sdf_read_unsigned_int(data + SRF_TEX_VERTEX_OFFSET);
                self.sdf_write_unsigned_short(tex_vertex_data, num_tex_vertex);
                return true;
            }
        }
        false
    }

    /// This function deletes a tex vertex from an SRF file, and returns TRUE if it worked...
    /// TEX VERTEX MUST NOT BE USED BY ANY TRIANGLE!!!  Should only ever use this
    /// function as a helper to the clean-up function...
    pub fn room_srf_delete_tex_vertex(&mut self, data: Ptr, tex_vertex: u16) -> bool {
        let mut tex_vertex_data = data + self.sdf_read_unsigned_int(data + SRF_TEX_VERTEX_OFFSET);
        let mut num_tex_vertex = self.sdf_read_unsigned_short(tex_vertex_data);
        tex_vertex_data += 2;
        if tex_vertex < num_tex_vertex {
            tex_vertex_data += tex_vertex as u32 * 4;
            if self.sdf_insert_data(tex_vertex_data, NULL, -4) {
                // Tex vertex deleted successfully...
                num_tex_vertex -= 1;
                tex_vertex_data = data + self.sdf_read_unsigned_int(data + SRF_TEX_VERTEX_OFFSET);
                self.sdf_write_unsigned_short(tex_vertex_data, num_tex_vertex);

                // Need to scooch back any triangle references...
                self.room_srf_triangle_tex_vertex_replace(data, tex_vertex);
                return true;
            }
        }
        false
    }

    /// This function adds a new triangle to a room, under a given texture (MAX_ROOM_TEXTURE), and connected to three
    /// vertices (va, vb, vc)...  It also adds tex vertices and sets their positions according to tvaxy, tvbxy, tvcxy...
    /// 0.0, 0.0 if tv?xy is NULL...  Always tries to add 3 tex vertices...  Vertices should get autowelded later...
    /// Returns TRUE if it worked...
    pub fn room_srf_add_texture_triangle(
        &mut self,
        data: Ptr,
        texture: u8,
        va: u16,
        vb: u16,
        vc: u16,
        tvaxy: Ptr,
        tvbxy: Ptr,
        tvcxy: Ptr,
    ) -> bool {
        // Error check...
        if texture >= MAX_ROOM_TEXTURE as u8 {
            return false;
        }

        // Find our data...
        let vertex_data = data + self.sdf_read_unsigned_int(data + SRF_VERTEX_OFFSET);
        let num_vertex = self.sdf_read_unsigned_short(vertex_data);
        let mut triangle_data = data + self.sdf_read_unsigned_int(data + SRF_TRIANGLE_OFFSET);
        let mut num_triangle: u16;
        for _i in 0..texture as u16 {
            // Skip this texture-triangle set...
            num_triangle = self.sdf_read_unsigned_short(triangle_data);
            triangle_data += 2;
            triangle_data += num_triangle as u32 * 12;
        }
        num_triangle = self.sdf_read_unsigned_short(triangle_data);
        triangle_data += 2;

        // Make sure all of our vertices are valid...
        if va >= num_vertex || vb >= num_vertex || vc >= num_vertex {
            return false;
        }

        // Add tex vertices...
        let mut x: f32 = 0.0;
        let mut y: f32 = 0.0;
        if tvaxy != NULL {
            x = self.mem.f32(tvaxy);
            y = self.mem.f32(tvaxy + 4);
        }
        let tva: u16;
        if self.room_srf_add_tex_vertex(data, x, y) {
            tva = self.room.global_new_tex_vertex;
            triangle_data += 4;
        } else {
            return false;
        }
        // Add tex vertices...
        x = 0.0;
        y = 0.0;
        if tvbxy != NULL {
            x = self.mem.f32(tvbxy);
            y = self.mem.f32(tvbxy + 4);
        }
        let tvb: u16;
        if self.room_srf_add_tex_vertex(data, x, y) {
            tvb = self.room.global_new_tex_vertex;
            triangle_data += 4;
        } else {
            return false;
        }
        // Add tex vertices...
        x = 0.0;
        y = 0.0;
        if tvcxy != NULL {
            x = self.mem.f32(tvcxy);
            y = self.mem.f32(tvcxy + 4);
        }
        let tvc: u16;
        if self.room_srf_add_tex_vertex(data, x, y) {
            tvc = self.room.global_new_tex_vertex;
            triangle_data += 4;
        } else {
            return false;
        }

        // Add the triangle to the texture-triangle data...
        if num_triangle < 65535 && self.sdf_insert_data(triangle_data, NULL, 12) {
            // New triangle added successfully...  Now set the positions...
            self.sdf_write_unsigned_short(triangle_data, va);
            self.sdf_write_unsigned_short(triangle_data + 2, tva);
            self.sdf_write_unsigned_short(triangle_data + 4, vb);
            self.sdf_write_unsigned_short(triangle_data + 6, tvb);
            self.sdf_write_unsigned_short(triangle_data + 8, vc);
            self.sdf_write_unsigned_short(triangle_data + 10, tvc);
            num_triangle += 1;
            triangle_data -= 2;
            self.sdf_write_unsigned_short(triangle_data, num_triangle);
            return true;
        }
        false
    }

    /// This function replaces any non-floor triangle's tex vertex if it can find a lower number'd one that's in
    /// pretty much the same location...
    pub fn room_srf_autoweld_tex_vertices(&mut self, data: Ptr) {
        let mut tex_vertex_data = data + self.sdf_read_unsigned_int(data + SRF_TEX_VERTEX_OFFSET);
        tex_vertex_data += 2;
        let texture_data = data + self.sdf_read_unsigned_int(data + SRF_TEXTURE_OFFSET);
        let mut triangle_data = data + self.sdf_read_unsigned_int(data + SRF_TRIANGLE_OFFSET);
        let mut tex_vertex_xy: [i16; 2] = [0; 2];
        let mut other_tex_vertex_xy: [i16; 2] = [0; 2];

        // Go through each texture of the room...
        for i in 0..MAX_ROOM_TEXTURE {
            let num_triangle = self.sdf_read_unsigned_short(triangle_data);
            triangle_data += 2;
            let triangle_data_start = triangle_data;
            if self.mem[texture_data + i as u32] & ROOM_TEXTURE_FLAG_FLOORTEX != 0 {
                // Skip this texture, since floor autotexture function works pretty well...
                triangle_data += 12 * num_triangle as u32;
            } else {
                // Read through all of the triangle vertices in this texture...
                let num_triangle_vertex = num_triangle as u32 * 3;
                for j in 0..num_triangle_vertex {
                    let vertex = self.sdf_read_unsigned_short(triangle_data);
                    triangle_data += 2;
                    let tex_vertex = self.sdf_read_unsigned_short(triangle_data);
                    triangle_data += 2;
                    tex_vertex_xy[X] =
                        self.sdf_read_unsigned_short(tex_vertex_data + ((tex_vertex as u32) << 2)) as i16;
                    tex_vertex_xy[Y] =
                        self.sdf_read_unsigned_short(tex_vertex_data + ((tex_vertex as u32) << 2) + 2) as i16;

                    // Look for any triangles that share this vertex...
                    let mut other_triangle_data = triangle_data_start;
                    for _k in 0..j {
                        let other_vertex = self.sdf_read_unsigned_short(other_triangle_data);
                        other_triangle_data += 2;
                        if vertex == other_vertex {
                            // Found one...  Are tex vertices near one another?
                            let other_tex_vertex = self.sdf_read_unsigned_short(other_triangle_data);
                            other_tex_vertex_xy[X] =
                                self.sdf_read_unsigned_short(tex_vertex_data + ((other_tex_vertex as u32) << 2)) as i16;
                            other_tex_vertex_xy[Y] = self
                                .sdf_read_unsigned_short(tex_vertex_data + ((other_tex_vertex as u32) << 2) + 2)
                                as i16;
                            let mut disx = other_tex_vertex_xy[X] - tex_vertex_xy[X];
                            let mut disy = other_tex_vertex_xy[Y] - tex_vertex_xy[Y];
                            disx = disx.abs();
                            disy = disy.abs();
                            disx += disy;
                            if disx < 20 {
                                // We found one that's close enough to use...
                                self.sdf_write_unsigned_short(other_triangle_data, other_tex_vertex);
                            }
                        }
                        other_triangle_data += 2;
                    }
                }
            }
        }
    }

    /// This function deletes any unused tex vertex in an srf file...
    pub fn room_srf_clean_up_tex_vertices(&mut self, data: Ptr) {
        // Select all tex vertices...
        {
            self.room.room_select_num = 0;
        }
        let mut tex_vertex_data = data + self.sdf_read_unsigned_int(data + SRF_TEX_VERTEX_OFFSET);
        let num_tex_vertex = self.sdf_read_unsigned_short(tex_vertex_data);
        tex_vertex_data += 2;
        for i in 0..num_tex_vertex {
            self.room_select_add(i, tex_vertex_data, 2);
            tex_vertex_data += 4;
        }

        // Unselect any tex vertex that's used by any triangle...
        let mut triangle_data = data + self.sdf_read_unsigned_int(data + SRF_TRIANGLE_OFFSET);
        for _i in 0..MAX_ROOM_TEXTURE {
            // Read through this texture-triangle set...
            let num_triangle = self.sdf_read_unsigned_short(triangle_data);
            triangle_data += 2;
            for _j in 0..num_triangle {
                // For each tex vertex of the triangle...
                for _k in 0..3u16 {
                    triangle_data += 2;
                    let tex_vertex = self.sdf_read_unsigned_short(triangle_data);
                    triangle_data += 2;
                    // Unselect this tex vertex...
                    if self.room_select_inlist(tex_vertex) {
                        self.room_select_remove(self.room.room_select_index);
                    }
                }
            }
        }

        // Delete all tex vertices that are still selected (in reverse order)...
        let mut i = self.room.room_select_num;
        while i > 0 {
            i -= 1;
            self.room_srf_delete_tex_vertex(data, self.room.room_select_list[i as usize]);
        }
        {
            self.room.room_select_num = 0;
        }
    }

    /// This function returns the texture flags value for a given texture of an srf file...
    /// Can also be used to set the texture flag...
    pub fn room_srf_textureflags(&mut self, data: Ptr, mut texture: u8, set_flags: bool, new_flags: u8) -> u8 {
        texture &= MAX_ROOM_TEXTURE as u8 - 1;
        let texture_data = data + self.sdf_read_unsigned_int(data + SRF_TEXTURE_OFFSET);
        if set_flags {
            self.mem[texture_data + texture as u32] = new_flags;
        }
        self.mem[texture_data + texture as u32]
    }

    /// This function assigns all tex vertex locations in an srf file...  Well for
    /// texture layers that're flagged to autotexture anyway...  For texturing floor...
    pub fn room_srf_autotexture(&mut self, data: Ptr) {
        // First do our clean up...
        self.room_srf_autoweld_tex_vertices(data);
        self.room_srf_clean_up_tex_vertices(data);

        // Find the data blocks...
        let mut vertex_data = data + self.sdf_read_unsigned_int(data + SRF_VERTEX_OFFSET);
        vertex_data += 2;
        let mut tex_vertex_data = data + self.sdf_read_unsigned_int(data + SRF_TEX_VERTEX_OFFSET);
        tex_vertex_data += 2;
        let texture_data = data + self.sdf_read_unsigned_int(data + SRF_TEXTURE_OFFSET);

        // Go through each triangle...
        let mut triangle_data = data + self.sdf_read_unsigned_int(data + SRF_TRIANGLE_OFFSET);
        for i in 0..MAX_ROOM_TEXTURE {
            // Is this texture-triangle set flag'd as being floor?  Only autotexture floor...
            if self.mem[texture_data + i as u32] & ROOM_TEXTURE_FLAG_FLOORTEX != 0 {
                // Read through this texture-triangle set...
                let num_triangle = self.sdf_read_unsigned_short(triangle_data);
                triangle_data += 2;
                for _j in 0..num_triangle {
                    // For each vertex/tex vertex of the triangle...
                    for _k in 0..3u16 {
                        let vertex = self.sdf_read_unsigned_short(triangle_data);
                        triangle_data += 2;
                        let tex_vertex = self.sdf_read_unsigned_short(triangle_data);
                        triangle_data += 2;

                        // Floor mode...
                        let mut value =
                            (self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6) as i16 as i32 / 20) as u16;
                        self.sdf_write_unsigned_short(tex_vertex_data + tex_vertex as u32 * 4, value);
                        value = (self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6 + 2) as i16 as i32 / 20)
                            as u16;
                        self.sdf_write_unsigned_short(tex_vertex_data + tex_vertex as u32 * 4 + 2, value);
                    }
                }
            } else {
                // Skip over non-floor textures...
                let num_triangle = self.sdf_read_unsigned_short(triangle_data);
                triangle_data += 2;
                triangle_data += 12 * num_triangle as u32;
            }
        }
    }

    /// This function assigns tex vertex locations in an srf file for the selected vertices...
    /// Selected vertices must be divided into three types (wall top, floor edge, wall other)...
    /// For texturing walls and transition area of floor...  Autotrim length should also be set
    /// prior to calling...
    pub fn room_srf_autotrim(&mut self, data: Ptr) {
        // Make sure we don't have too few vertices...
        if self.room.room_autotrim_select_count[0] < 2 || self.room.room_select_num < 3 {
            return;
        }

        // Find the data blocks...
        let mut tex_vertex_data = data + self.sdf_read_unsigned_int(data + SRF_TEX_VERTEX_OFFSET);
        tex_vertex_data += 2;
        let mut triangle_data = data + self.sdf_read_unsigned_int(data + SRF_TRIANGLE_OFFSET);
        let texture_data = data + self.sdf_read_unsigned_int(data + SRF_TEXTURE_OFFSET);
        let mut segment_start_xyz: [f32; 3] = [0.0; 3];

        // Find the length of the segment we're currently working on...
        segment_start_xyz[X] = self.mem.f32(ROOM_SELECT_XYZ);
        segment_start_xyz[Y] = self.mem.f32(ROOM_SELECT_XYZ + 4);
        segment_start_xyz[Z] = self.mem.f32(ROOM_SELECT_XYZ + 8);
        let mut segment_end_xyz: [f32; 3] = [0.0; 3];
        segment_end_xyz[X] = self.mem.f32(ROOM_SELECT_XYZ + 12);
        segment_end_xyz[Y] = self.mem.f32(ROOM_SELECT_XYZ + 12 + 4);
        segment_end_xyz[Z] = self.mem.f32(ROOM_SELECT_XYZ + 12 + 8);
        let mut x = segment_end_xyz[X] - segment_start_xyz[X];
        let mut y = segment_end_xyz[Y] - segment_start_xyz[Y];
        let segment_length = sqrt(x * x + y * y);
        let segment_scaling = segment_length * self.room.autotrim_scaling;
        let mut segment_normal_xy: [f32; 2] = [0.0; 2];
        segment_normal_xy[X] = 0.0;
        segment_normal_xy[Y] = 0.0;
        if segment_length > 0.0 {
            segment_normal_xy[X] = x / segment_length;
            segment_normal_xy[Y] = y / segment_length;
        }
        let mut tex_vertex: u16;
        let mut triangle_vertex_xyz: [Ptr; 3] = [NULL; 3];
        let mut triangle_vertex_group: [u8; 3] = [0; 3];

        // Go through each triangle...
        for i in 0..MAX_ROOM_TEXTURE {
            // Read through this texture-triangle set...
            if self.mem[texture_data + i as u32] & ROOM_TEXTURE_FLAG_FLOORTEX != 0 {
                // Don't autotrim floor textures...
                let num_triangle = self.sdf_read_unsigned_short(triangle_data);
                triangle_data += 2;
                triangle_data += 12 * num_triangle as u32;
            } else {
                let num_triangle = self.sdf_read_unsigned_short(triangle_data);
                triangle_data += 2;
                for _j in 0..num_triangle {
                    // Determine if all 3 vertices of triangle are selected...
                    let temp_data = triangle_data;
                    let mut triangle_selected = true;
                    let mut handle_as_floor_edge = false;
                    for k in 0..3u16 {
                        let vertex = self.sdf_read_unsigned_short(triangle_data);
                        triangle_data += 4;
                        if self.room_select_inlist(vertex) {
                            triangle_vertex_xyz[k as usize] = ROOM_SELECT_XYZ + self.room.room_select_index as u32 * 12;
                            // Remember which group each vertex is in...  0 wall top, 1 floor edge, 2 wall other...
                            triangle_vertex_group[k as usize] = 0;
                            if self.room.room_select_index >= self.room.room_autotrim_select_count[0] {
                                triangle_vertex_group[k as usize] += 1;
                            }
                            if self.room.room_select_index >= self.room.room_autotrim_select_count[1] {
                                triangle_vertex_group[k as usize] += 1;
                            }
                            if triangle_vertex_group[k as usize] == 1 {
                                handle_as_floor_edge = true;
                            }
                        } else {
                            triangle_selected = false;
                        }
                    }
                    if triangle_selected {
                        // All 3 vertices were selected, so now figger out XY coordinates for each vertex's
                        // corresponding tex vertex...
                        triangle_data = temp_data;
                        for k in 0..3u16 {
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // old way of doing without adding tex vertices...
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // !!!BAD!!!
                            // Add a new tex vertex for each point of the triangle...
                            triangle_data += 2;
                            if self.room_srf_add_tex_vertex(data, 0.0, 0.0) {
                                // Remember the new tex vertex...
                                tex_vertex = self.room.global_new_tex_vertex;
                                // Change pointer to reflect data insertion (tex_vertex_data should be < triangle_data)...
                                triangle_data += 4;
                                self.sdf_write_unsigned_short(triangle_data, tex_vertex);
                            } else {
                                // Couldn't add for some reason...
                                tex_vertex = self.sdf_read_unsigned_short(triangle_data);
                            }
                            triangle_data += 2;

                            // Now figger out the X position based on distance over segment (plus offset)...
                            x = self.mem.f32(triangle_vertex_xyz[k as usize]) - segment_start_xyz[X];
                            y = self.mem.f32(triangle_vertex_xyz[k as usize] + 4) - segment_start_xyz[Y];
                            let mut z = x * segment_normal_xy[X] + y * segment_normal_xy[Y];
                            let distance = z * self.room.autotrim_scaling + self.room.autotrim_offset;
                            z *= (segment_end_xyz[Z] - segment_start_xyz[Z]) / segment_length;
                            z += segment_start_xyz[Z];
                            let mut value = (distance * 256.0) as i32 as i16 as u16;
                            self.sdf_write_unsigned_short(tex_vertex_data + tex_vertex as u32 * 4, value);

                            // And figger out the Y position...
                            if handle_as_floor_edge {
                                //  ...based on vertex group...
                                value = 246;
                                if triangle_vertex_group[k as usize] == 1 {
                                    value = 10;
                                }
                            } else {
                                //  ...based on distance from top of wall...
                                value = ((z - self.mem.f32(triangle_vertex_xyz[k as usize] + 8))
                                    * WALL_TEXTURE_SCALE
                                    * 256.0) as i32 as i16 as u16;
                            }
                            self.sdf_write_unsigned_short(tex_vertex_data + tex_vertex as u32 * 4 + 2, value);
                        }
                    }
                }
            }
        }
        self.room.autotrim_offset += segment_scaling;
    }

    /// This function adds a new vertex to the srf file, returning TRUE if it worked...
    pub fn room_srf_add_vertex(&mut self, data: Ptr, x: f32, y: f32, z: f32, select_add: u8) -> bool {
        let mut vertex_data = data + self.sdf_read_unsigned_int(data + SRF_VERTEX_OFFSET);
        let mut num_vertex = self.sdf_read_unsigned_short(vertex_data);
        vertex_data += 2;

        if num_vertex < 65535 {
            vertex_data += num_vertex as u32 * 6;
            if self.sdf_insert_data(vertex_data, NULL, 6) {
                // New vertex added successfully...  Now set the positions...
                let mut value = (x * 256.0) as i32 as i16;
                self.sdf_write_unsigned_short(vertex_data, value as u16);
                value = (y * 256.0) as i32 as i16;
                self.sdf_write_unsigned_short(vertex_data + 2, value as u16);
                value = (z * 256.0) as i32 as i16;
                self.sdf_write_unsigned_short(vertex_data + 4, value as u16);
                if select_add != 0 {
                    self.room_select_add(num_vertex, vertex_data, 3);
                }
                num_vertex += 1;
                vertex_data = data + self.sdf_read_unsigned_int(data + SRF_VERTEX_OFFSET);
                self.sdf_write_unsigned_short(vertex_data, num_vertex);
                return true;
            }
        }
        false
    }

    /// This function deletes a vertex from an SRF file, and returns TRUE if it worked...
    pub fn room_srf_delete_vertex(&mut self, data: Ptr, vertex: u16) -> bool {
        // Delete any connected triangle...
        self.room_srf_delete_triangle(data, vertex, vertex, vertex);

        // Clear the wall chain if the given vertex is in it...
        self.room_srf_clear_exterior(data, vertex, false);

        // Now try to delete the vertex...
        let mut vertex_data = data + self.sdf_read_unsigned_int(data + SRF_VERTEX_OFFSET);
        let mut num_vertex = self.sdf_read_unsigned_short(vertex_data);
        vertex_data += 2;
        if vertex < num_vertex {
            vertex_data += vertex as u32 * 6;
            if self.sdf_insert_data(vertex_data, NULL, -6) {
                // Vertex deleted successfully...
                num_vertex -= 1;
                vertex_data = data + self.sdf_read_unsigned_int(data + SRF_VERTEX_OFFSET);
                self.sdf_write_unsigned_short(vertex_data, num_vertex);

                // Need to scooch back any triangle references...
                self.room_srf_triangle_vertex_replace(data, vertex, 0, true);
                return true;
            }
        }
        false
    }

    /// This function finds the best pairs of vertices within the selected group, and turns
    /// each pair into a single vertex.  Renumbers triangle associations to match.
    pub fn room_srf_weld_selected_vertices(&mut self, data: Ptr) {
        let stack = self.mem.enter();
        let distance_xyz = self.mem.alloca(12); // [f32; 3]

        // Need an even number of 'em
        if self.room.room_select_num & 1 != 0 {
            self.message_add(TEXT_ERROR_NEED_AN_EVEN, NULL, false);
            self.mem.leave(stack);
            return;
        }

        // Flag each of our selected vertices as having no partner...
        for i in 0..self.room.room_select_num {
            self.room.room_select_flag[i as usize] = MAX_VERTEX;
        }

        // Find a partner for each vertex
        for i in 0..self.room.room_select_num {
            // Does it have a partner yet?
            if self.room.room_select_flag[i as usize] == MAX_VERTEX {
                // Nope, so find one...
                let axes = self.room.room_select_axes[i as usize];
                let mut best_partner = MAX_VERTEX;
                let mut best_distance: f32 = 9999.9;
                let mut j = i + 1;
                while j < self.room.room_select_num {
                    // Can we pair it with this one?
                    if self.room.room_select_flag[j as usize] == MAX_VERTEX {
                        // Yup, so check how close they are...
                        self.mem.set_f32(distance_xyz, 0.0);
                        if axes > 0 {
                            self.mem.set_f32(
                                distance_xyz,
                                self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12)
                                    - self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12),
                            );
                        }
                        self.mem.set_f32(distance_xyz + 4, 0.0);
                        if axes > 1 {
                            self.mem.set_f32(
                                distance_xyz + 4,
                                self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 4)
                                    - self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4),
                            );
                        }
                        self.mem.set_f32(distance_xyz + 8, 0.0);
                        if axes > 2 {
                            self.mem.set_f32(
                                distance_xyz + 8,
                                self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 8)
                                    - self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                            );
                        }
                        let distance = self.vector_length(distance_xyz);
                        if distance < best_distance {
                            best_partner = j;
                            best_distance = distance;
                        }
                    }
                    j += 1;
                }
                // Shoulda found a partner, so exit if it didn't
                if best_partner == MAX_VERTEX {
                    log!("ERROR:  Partnering error...  Shouldn't happen...");
                    self.mem.leave(stack);
                    return;
                }
                // Remember our partners...
                self.room.room_select_flag[i as usize] = best_partner;
                self.room.room_select_flag[best_partner as usize] = i;
                // Find the center of the points, and move both to that location
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + i as u32 * 12,
                    (self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12)
                        + self.mem.f32(ROOM_SELECT_XYZ + best_partner as u32 * 12))
                        * 0.5,
                );
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + i as u32 * 12 + 4,
                    (self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4)
                        + self.mem.f32(ROOM_SELECT_XYZ + best_partner as u32 * 12 + 4))
                        * 0.5,
                );
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + i as u32 * 12 + 8,
                    (self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8)
                        + self.mem.f32(ROOM_SELECT_XYZ + best_partner as u32 * 12 + 8))
                        * 0.5,
                );
                self.mem
                    .set_f32(ROOM_SELECT_XYZ + best_partner as u32 * 12, self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12));
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + best_partner as u32 * 12 + 4,
                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4),
                );
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + best_partner as u32 * 12 + 8,
                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                );
                if axes > 0 {
                    self.sdf_write_unsigned_short(
                        self.mem.u32(ROOM_SELECT_DATA + i as u32 * 4),
                        (self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) * 256.0) as i32 as i16 as u16,
                    );
                    self.sdf_write_unsigned_short(
                        self.mem.u32(ROOM_SELECT_DATA + best_partner as u32 * 4),
                        (self.mem.f32(ROOM_SELECT_XYZ + best_partner as u32 * 12) * 256.0) as i32 as i16 as u16,
                    );
                }
                if axes > 1 {
                    self.sdf_write_unsigned_short(
                        self.mem.u32(ROOM_SELECT_DATA + i as u32 * 4) + 2,
                        (self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) * 256.0) as i32 as i16 as u16,
                    );
                    self.sdf_write_unsigned_short(
                        self.mem.u32(ROOM_SELECT_DATA + best_partner as u32 * 4) + 2,
                        (self.mem.f32(ROOM_SELECT_XYZ + best_partner as u32 * 12 + 4) * 256.0) as i32 as i16 as u16,
                    );
                }
                if axes > 2 {
                    self.sdf_write_unsigned_short(
                        self.mem.u32(ROOM_SELECT_DATA + i as u32 * 4) + 4,
                        (self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) * 256.0) as i32 as i16 as u16,
                    );
                    self.sdf_write_unsigned_short(
                        self.mem.u32(ROOM_SELECT_DATA + best_partner as u32 * 4) + 4,
                        (self.mem.f32(ROOM_SELECT_XYZ + best_partner as u32 * 12 + 8) * 256.0) as i32 as i16 as u16,
                    );
                }
            }
        }

        // Delete the higher vertex of each pair...  Do in weird order so it doesn't mess up...
        // Do with hacked in replacement thing...
        let mut i: u16 = 50000;
        while i > 0 {
            i -= 1;
            if self.room_select_inlist(i)
                && self.room.room_select_flag[self.room.room_select_index as usize] != MAX_VERTEX
            {
                // Delete the vertex, and replace any reference with one to its partner...
                // Flag its partner to not be deleted...
                let mut best_partner = self.room.room_select_flag[self.room.room_select_index as usize];
                self.room.room_select_flag[best_partner as usize] = MAX_VERTEX;
                best_partner = self.room.room_select_list[best_partner as usize];
                self.room_srf_triangle_vertex_replace(data, i, best_partner, false);
                self.room_srf_exterior_wall_vertex_replace(data, i, best_partner);
                self.room_srf_delete_vertex(data, i);
            }
        }
        {
            self.room.room_select_num = 0;
        }
        self.mem.leave(stack);
    }

    /// This function tries to set the global group number (for editing object-groups)
    pub fn room_group_set(&mut self, srf_file: Ptr, new_group_number: u16) {
        let object_group_data = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_OBJECT_GROUP_OFFSET);
        let num_group = self.sdf_read_unsigned_short(object_group_data);
        if new_group_number < num_group {
            self.room.global_room_active_group = new_group_number;
            self.room.global_room_active_object = 0;
            self.room.global_room_active_object_data = NULL;
        }
    }

    /// This function adds a new object group at the current active group...
    pub fn room_group_add(&mut self, srf_file: Ptr, delete_instead: bool) {
        let mut object_group_data = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_OBJECT_GROUP_OFFSET);
        let mut num_write = object_group_data;
        let mut num_group = self.sdf_read_unsigned_short(object_group_data);
        object_group_data += 2;
        if self.room.global_room_active_group <= num_group {
            // Skip through data to get to the current group...
            for _i in 0..self.room.global_room_active_group {
                let num_object = self.sdf_read_unsigned_short(object_group_data);
                object_group_data += 2;
                object_group_data += 22 * num_object as u32;
            }

            // Add the new group...
            if delete_instead {
                // Err...  I mean delete the current group...
                if num_group > 1 {
                    let num_object = self.sdf_read_unsigned_short(object_group_data);
                    if self.sdf_insert_data(object_group_data, NULL, -(2 + num_object as i32 * 22)) {
                        num_group -= 1;
                        self.sdf_write_unsigned_short(num_write, num_group);
                        if self.room.global_room_active_group > 0 {
                            self.room.global_room_active_group -= 1;
                        }
                        self.room.global_room_active_object = 0;
                        self.room.global_room_active_object_data = NULL;
                    }
                } else if num_group == 1 {
                    // We only have this one group left...  Delete all objects, but not group itself...
                    num_write = object_group_data;
                    let num_object = self.sdf_read_unsigned_short(object_group_data);
                    object_group_data += 2;
                    if self.sdf_insert_data(object_group_data, NULL, -(num_object as i32 * 22)) {
                        self.sdf_write_unsigned_short(num_write, 0);
                        self.room.global_room_active_group = 0;
                        self.room.global_room_active_object = 0;
                        self.room.global_room_active_object_data = NULL;
                    }
                }
            } else {
                if num_group < 65535 && self.sdf_insert_data(object_group_data, NULL, 2) {
                    num_group += 1;
                    self.sdf_write_unsigned_short(num_write, num_group);
                    self.room.global_room_active_object = 0;
                    self.room.global_room_active_object_data = NULL;
                }
            }
        }
    }

    /// This function tries to set the global object number (for editing object-groups)...
    pub fn room_object_set(&mut self, srf_file: Ptr, new_object_number: u16) {
        let mut object_group_data = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_OBJECT_GROUP_OFFSET);
        let num_group = self.sdf_read_unsigned_short(object_group_data);
        object_group_data += 2;
        let mut num_object: u16;

        // Is our current group valid?
        if self.room.global_room_active_group < num_group {
            // Skip through data to get to the current group...
            for _i in 0..self.room.global_room_active_group {
                num_object = self.sdf_read_unsigned_short(object_group_data);
                object_group_data += 2;
                object_group_data += 22 * num_object as u32;
            }

            // Now find the selected object...
            num_object = self.sdf_read_unsigned_short(object_group_data);
            object_group_data += 2;
            if new_object_number < num_object {
                self.room.global_room_active_object = new_object_number;
                self.room.global_room_active_object_data = object_group_data + 22 * new_object_number as u32;
            }
        } else {
            // Reset everything...
            self.room.global_room_active_group = 0;
            self.room.global_room_active_object = 0;
            self.room.global_room_active_object_data = NULL;
        }
    }

    /// This function adds a new object at the current active group-object...
    pub fn room_object_add(&mut self, srf_file: Ptr, delete_instead: bool) {
        let mut object_group_data = srf_file + self.sdf_read_unsigned_int(srf_file + SRF_OBJECT_GROUP_OFFSET);
        let num_group = self.sdf_read_unsigned_short(object_group_data);
        object_group_data += 2;
        let mut num_object: u16;
        if self.room.global_room_active_group < num_group {
            // Skip through data to get to the current group...
            for _i in 0..self.room.global_room_active_group {
                num_object = self.sdf_read_unsigned_short(object_group_data);
                object_group_data += 2;
                object_group_data += 22 * num_object as u32;
            }

            // Skip to the current object...
            let num_write = object_group_data;
            num_object = self.sdf_read_unsigned_short(object_group_data);
            object_group_data += 2;
            if self.room.global_room_active_object <= num_object {
                object_group_data += 22 * self.room.global_room_active_object as u32;

                // Add the new object...
                if delete_instead {
                    // Err...  I mean delete the current object...
                    if num_object > 0 && self.sdf_insert_data(object_group_data, NULL, -22) {
                        num_object -= 1;
                        self.sdf_write_unsigned_short(num_write, num_object);
                        if self.room.global_room_active_object > 0 {
                            self.room.global_room_active_object -= 1;
                            self.room.global_room_active_object_data -= 22;
                        } else {
                            self.room.global_room_active_object_data = NULL;
                        }
                    }
                } else {
                    if num_object < 65535 && self.sdf_insert_data(object_group_data, NULL, 22) {
                        num_object += 1;
                        self.sdf_write_unsigned_short(num_write, num_object);
                        self.mem[object_group_data] = b'C';
                        self.mem[object_group_data + 1] = b'R';
                        self.mem[object_group_data + 2] = b'A';
                        self.mem[object_group_data + 3] = b'N';
                        self.mem[object_group_data + 4] = b'D';
                        self.mem[object_group_data + 5] = b'O';
                        self.mem[object_group_data + 6] = b'M';
                        self.mem[object_group_data + 7] = b'.';
                        self.mem[object_group_data + 8] = b'R';
                        self.mem[object_group_data + 9] = b'U';
                        self.mem[object_group_data + 10] = b'N';
                        self.mem[object_group_data + 11] = 0;
                        self.mem[object_group_data + 13] = 240;
                        self.mem[object_group_data + 14] = TEAM_MONSTER;
                        self.mem[object_group_data + 15] = self.random_number();
                    }
                }
            }
        }
    }

    /// This function plops a hard coded model type o' thing into an SRF file...  Used for making
    /// stairs and fences in the room editor.  A list of control vertices should be selected to
    /// show what path the stair/fence should take.  Control vertices get scooted around to provide
    /// uniform spacing if normalize is set.  Width only works for stairs (64 is default).  Type
    /// 0 means fence, 1 means stairs...
    pub fn room_srf_hardplopper(
        &mut self,
        srf_file: Ptr,
        mut width: u8,
        normalize: u8,
        type_: u8,
        base_vertex_ledge: u8,
        randomize_ledge: u8,
        ledge_height: u8,
    ) {
        let stack = self.mem.enter();
        let vector_xyz = self.mem.alloca(12); // [f32; 3]
        let last_vector_xyz = self.mem.alloca(12); // [f32; 3]
        let temp_xyz = self.mem.alloca(12); // [f32; 3]
        let tex_vertex_xy = self.mem.alloca(40); // [[f32; 2]; 5]
        let mut j: u16;
        let mut final_vector_xyz: [f32; 3] = [0.0; 3];
        let mut right_tex_x: f32;

        if self.room.room_select_num > 1 || type_ == HARDPLOPPER_DECAL {
            let num_original = self.room.room_select_num;
            let num_segment = self.room.room_select_num - 1;

            // Space control vertices well...
            if normalize != 0 {
                for i in 0..num_segment {
                    self.mem.set_f32(
                        vector_xyz,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 12)
                            - self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12),
                    );
                    self.mem.set_f32(
                        vector_xyz + 4,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 12 + 4)
                            - self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4),
                    );
                    self.mem.set_f32(vector_xyz + 8, 0.0);
                    let length = self.vector_length(vector_xyz) * 0.5;
                    if length > 0.0 {
                        self.mem.set_f32(vector_xyz, self.mem.f32(vector_xyz) / length - self.mem.f32(vector_xyz));
                        self.mem.set_f32(
                            vector_xyz + 4,
                            self.mem.f32(vector_xyz + 4) / length - self.mem.f32(vector_xyz + 4),
                        );
                        j = i;
                        while j < num_segment {
                            self.mem.set_f32(
                                ROOM_SELECT_XYZ + j as u32 * 12 + 12,
                                self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 12) + self.mem.f32(vector_xyz),
                            );
                            self.mem.set_f32(
                                ROOM_SELECT_XYZ + j as u32 * 12 + 12 + 4,
                                self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 12 + 4) + self.mem.f32(vector_xyz + 4),
                            );
                            j += 1;
                        }
                    }
                }
            }

            // Adjust the Z values for stairs...
            if type_ == HARDPLOPPER_STAIRS {
                for i in 0..num_segment {
                    self.mem.set_f32(
                        ROOM_SELECT_XYZ + i as u32 * 12 + 12 + 8,
                        self.mem.f32(ROOM_SELECT_XYZ + 8) + (i as i32 + 1) as f32 * 1.0,
                    );
                }
            }
            for i in 0..num_original {
                self.mem.set_f32(
                    ROOM_SELECT_XYZ + i as u32 * 12 + 8,
                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 0.30,
                ); // 0.30f is to offset above floor for cartoon lines...
            }

            // Add new vertices to make up the desired geometry...  Original control vertices should not be modified (should get deleted later)...
            let mut worked = true;
            let mut scaling = width as f32 * 0.01953125;
            let mut i: u16 = 0;
            while i < num_segment {
                self.mem.set_f32(
                    vector_xyz,
                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 12) - self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12),
                );
                self.mem.set_f32(
                    vector_xyz + 4,
                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 12 + 4)
                        - self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4),
                );
                self.mem.set_f32(vector_xyz + 8, 0.0);
                let mut length = self.vector_length(vector_xyz);
                if length > 0.0 {
                    self.mem.set_f32(vector_xyz, self.mem.f32(vector_xyz) / length);
                    self.mem.set_f32(vector_xyz + 4, self.mem.f32(vector_xyz + 4) / length);
                    if i == 0 {
                        self.mem.set_f32(last_vector_xyz, self.mem.f32(vector_xyz));
                        self.mem.set_f32(last_vector_xyz + 4, self.mem.f32(vector_xyz + 4));
                        self.mem.set_f32(last_vector_xyz + 8, self.mem.f32(vector_xyz + 8));
                        if type_ == HARDPLOPPER_LEDGE_LOOP {
                            self.mem.set_f32(
                                last_vector_xyz,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12)
                                    - self.mem.f32(ROOM_SELECT_XYZ + num_segment as u32 * 12),
                            );
                            self.mem.set_f32(
                                last_vector_xyz + 4,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4)
                                    - self.mem.f32(ROOM_SELECT_XYZ + num_segment as u32 * 12 + 4),
                            );
                            self.mem.set_f32(last_vector_xyz + 8, 0.0);
                            length = self.vector_length(last_vector_xyz);
                            if length > 0.0 {
                                self.mem.set_f32(last_vector_xyz, self.mem.f32(last_vector_xyz) / length);
                                self.mem.set_f32(last_vector_xyz + 4, self.mem.f32(last_vector_xyz + 4) / length);
                            }
                        }
                    }
                    final_vector_xyz[X] = (self.mem.f32(last_vector_xyz + 4) + self.mem.f32(vector_xyz + 4)) * -scaling;
                    final_vector_xyz[Y] = (self.mem.f32(last_vector_xyz) + self.mem.f32(vector_xyz)) * scaling;
                    final_vector_xyz[Z] = 0.0;
                    self.mem.set_f32(last_vector_xyz, self.mem.f32(vector_xyz));
                    self.mem.set_f32(last_vector_xyz + 4, self.mem.f32(vector_xyz + 4));
                    self.mem.set_f32(last_vector_xyz + 8, self.mem.f32(vector_xyz + 8));

                    // Add extra vertices for fence...
                    if type_ == HARDPLOPPER_FENCE {
                        let mut k: u16 = 1;
                        if i as i32 + 1 == num_segment as i32 {
                            // Do an extra time to handle final vertex of chain...
                            k += 1;
                        }
                        for _j in 0..k {
                            // Setup vectors...
                            self.mem.set_f32(temp_xyz, final_vector_xyz[X] - final_vector_xyz[Y]);
                            self.mem.set_f32(temp_xyz + 4, final_vector_xyz[Y] + final_vector_xyz[X]);
                            self.mem.set_f32(temp_xyz + 8, 0.0);
                            length = self.vector_length(temp_xyz);
                            if length > 0.0 {
                                self.mem.set_f32(temp_xyz, self.mem.f32(temp_xyz) / length);
                                self.mem.set_f32(temp_xyz + 4, self.mem.f32(temp_xyz + 4) / length);
                            }
                            self.mem.set_f32(temp_xyz, self.mem.f32(temp_xyz) * scaling);
                            self.mem.set_f32(temp_xyz + 4, self.mem.f32(temp_xyz + 4) * scaling);

                            if i > 0 {
                                // Three vertices on left side of post for bottom railing
                                self.mem
                                    .set_f32(temp_xyz + 8, self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 1.25);
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + self.mem.f32(temp_xyz)
                                        - self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + self.mem.f32(temp_xyz + 4)
                                        - self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8),
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12)
                                        - self.mem.f32(temp_xyz + 4)
                                        - self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + self.mem.f32(temp_xyz)
                                        - self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8),
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12)
                                        + (self.mem.f32(temp_xyz) - self.mem.f32(temp_xyz + 4)) * 0.5
                                        - self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4)
                                        + (self.mem.f32(temp_xyz) + self.mem.f32(temp_xyz + 4)) * 0.5
                                        - self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8) - 0.75,
                                    1,
                                );

                                // Three vertices on left side of post for top railing
                                self.mem.set_f32(temp_xyz + 8, self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 3.5);
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + self.mem.f32(temp_xyz)
                                        - self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + self.mem.f32(temp_xyz + 4)
                                        - self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8),
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12)
                                        - self.mem.f32(temp_xyz + 4)
                                        - self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + self.mem.f32(temp_xyz)
                                        - self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8),
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12)
                                        + (self.mem.f32(temp_xyz) - self.mem.f32(temp_xyz + 4)) * 0.5
                                        - self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4)
                                        + (self.mem.f32(temp_xyz) + self.mem.f32(temp_xyz + 4)) * 0.5
                                        - self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8) - 0.75,
                                    1,
                                );
                            }

                            // Four vertices at bottom of post...
                            self.mem.set_f32(temp_xyz + 8, self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8));
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + self.mem.f32(temp_xyz),
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + self.mem.f32(temp_xyz + 4),
                                self.mem.f32(temp_xyz + 8),
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - self.mem.f32(temp_xyz + 4),
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + self.mem.f32(temp_xyz),
                                self.mem.f32(temp_xyz + 8),
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - self.mem.f32(temp_xyz),
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - self.mem.f32(temp_xyz + 4),
                                self.mem.f32(temp_xyz + 8),
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + self.mem.f32(temp_xyz + 4),
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - self.mem.f32(temp_xyz),
                                self.mem.f32(temp_xyz + 8),
                                1,
                            );

                            // Four vertices at top of post...
                            self.mem.set_f32(temp_xyz + 8, self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 4.0);
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + self.mem.f32(temp_xyz),
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + self.mem.f32(temp_xyz + 4),
                                self.mem.f32(temp_xyz + 8),
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - self.mem.f32(temp_xyz + 4),
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + self.mem.f32(temp_xyz),
                                self.mem.f32(temp_xyz + 8),
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - self.mem.f32(temp_xyz),
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - self.mem.f32(temp_xyz + 4),
                                self.mem.f32(temp_xyz + 8),
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + self.mem.f32(temp_xyz + 4),
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - self.mem.f32(temp_xyz),
                                self.mem.f32(temp_xyz + 8),
                                1,
                            );

                            if i < num_segment {
                                // Three vertices on right side of post for bottom railing
                                self.mem
                                    .set_f32(temp_xyz + 8, self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 1.25);
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - self.mem.f32(temp_xyz)
                                        + self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - self.mem.f32(temp_xyz + 4)
                                        + self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8),
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12)
                                        + self.mem.f32(temp_xyz + 4)
                                        + self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - self.mem.f32(temp_xyz)
                                        + self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8),
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12)
                                        + (self.mem.f32(temp_xyz + 4) - self.mem.f32(temp_xyz)) * 0.5
                                        + self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4)
                                        + (-self.mem.f32(temp_xyz) - self.mem.f32(temp_xyz + 4)) * 0.5
                                        + self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8) - 0.75,
                                    1,
                                );

                                // Three vertices on right side of post for top railing
                                self.mem.set_f32(temp_xyz + 8, self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 3.5);
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - self.mem.f32(temp_xyz)
                                        + self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - self.mem.f32(temp_xyz + 4)
                                        + self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8),
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12)
                                        + self.mem.f32(temp_xyz + 4)
                                        + self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - self.mem.f32(temp_xyz)
                                        + self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8),
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12)
                                        + (self.mem.f32(temp_xyz + 4) - self.mem.f32(temp_xyz)) * 0.5
                                        + self.mem.f32(vector_xyz) * 0.22,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4)
                                        + (-self.mem.f32(temp_xyz) - self.mem.f32(temp_xyz + 4)) * 0.5
                                        + self.mem.f32(vector_xyz + 4) * 0.22,
                                    self.mem.f32(temp_xyz + 8) - 0.75,
                                    1,
                                );
                            }

                            // Just in case we're on the last segment...
                            if k > 1 {
                                final_vector_xyz[X] =
                                    (self.mem.f32(vector_xyz + 4) + self.mem.f32(vector_xyz + 4)) * -scaling;
                                final_vector_xyz[Y] = (self.mem.f32(vector_xyz) + self.mem.f32(vector_xyz)) * scaling;
                                i += 1;
                            }
                        }
                    }

                    // Add extra vertices for stairs...
                    if type_ == HARDPLOPPER_STAIRS {
                        let mut k: u16 = 1;
                        if i as i32 + 1 == num_segment as i32 {
                            // Do an extra time to handle final vertex of chain...
                            k += 1;
                        }
                        for _j in 0..k {
                            // Two vertices for low end of step...  To sides of control vertices...
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - final_vector_xyz[X],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - final_vector_xyz[Y],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                                1,
                            );

                            // Two vertices for top of step...  Don't do for last step...
                            if i < num_segment {
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - final_vector_xyz[X],
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - final_vector_xyz[Y],
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 1.0,
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X],
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y],
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 1.0,
                                    1,
                                );
                            }

                            // Also put two vertices at floor level...  Don't do for first step...
                            if i > 0 {
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - final_vector_xyz[X],
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - final_vector_xyz[Y],
                                    self.mem.f32(ROOM_SELECT_XYZ + 8),
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X],
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y],
                                    self.mem.f32(ROOM_SELECT_XYZ + 8),
                                    1,
                                );
                            }

                            // Just in case we're on the last segment...
                            if k > 1 {
                                final_vector_xyz[X] =
                                    (self.mem.f32(vector_xyz + 4) + self.mem.f32(vector_xyz + 4)) * -scaling;
                                final_vector_xyz[Y] = (self.mem.f32(vector_xyz) + self.mem.f32(vector_xyz)) * scaling;
                                i += 1;
                            }
                        }
                    }

                    // Add extra vertices for pavement...
                    if type_ == HARDPLOPPER_PAVEMENT {
                        let mut k: u16 = 1;
                        if i as i32 + 1 == num_segment as i32 {
                            // Do an extra time to handle final vertex of chain...
                            k += 1;
                        }
                        for _j in 0..k {
                            // Expand each vertex into two vertices...
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - final_vector_xyz[X],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - final_vector_xyz[Y],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                                1,
                            );

                            // Just in case we're on the last segment...
                            if k > 1 {
                                final_vector_xyz[X] =
                                    (self.mem.f32(vector_xyz + 4) + self.mem.f32(vector_xyz + 4)) * -scaling;
                                final_vector_xyz[Y] = (self.mem.f32(vector_xyz) + self.mem.f32(vector_xyz)) * scaling;
                                i += 1;
                            }
                        }
                    }

                    // Add extra vertices for mine track...
                    if type_ == HARDPLOPPER_MINE {
                        let mut k: u16 = 1;
                        if i as i32 + 1 == num_segment as i32 {
                            // Do an extra time to handle final vertex of chain...
                            k += 1;
                        }
                        for _j in 0..k {
                            // Expand each vertex into 10 vertices...
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X] * -1.25,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y] * -1.25,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 0.3,
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X] * -1.25,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y] * -1.25,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 0.8,
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + -final_vector_xyz[X],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + -final_vector_xyz[Y],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 0.8,
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + -final_vector_xyz[X],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + -final_vector_xyz[Y],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 0.3,
                                1,
                            );

                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X] * 1.0,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y] * 1.0,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 0.3,
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X] * 1.0,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y] * 1.0,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 0.8,
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X] * 1.25,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y] * 1.25,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 0.8,
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X] * 1.25,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y] * 1.25,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 0.3,
                                1,
                            );

                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X] * -1.75,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y] * -1.75,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 0.0,
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X] * 1.75,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y] * 1.75,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) + 0.0,
                                1,
                            );

                            // Just in case we're on the last segment...
                            if k > 1 {
                                final_vector_xyz[X] =
                                    (self.mem.f32(vector_xyz + 4) + self.mem.f32(vector_xyz + 4)) * -scaling;
                                final_vector_xyz[Y] = (self.mem.f32(vector_xyz) + self.mem.f32(vector_xyz)) * scaling;
                                i += 1;
                            }
                        }
                    }

                    // Add extra vertices for border...
                    if type_ == HARDPLOPPER_BORDER {
                        let mut k: u16 = 1;
                        if i as i32 + 1 == num_segment as i32 {
                            // Do an extra time to handle final vertex of chain...
                            k += 1;
                        }
                        for _j in 0..k {
                            // Expand each vertex into two vertices...
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - final_vector_xyz[X],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - final_vector_xyz[Y],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                                1,
                            );
                            worked &= self.room_srf_add_vertex(
                                srf_file,
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y],
                                self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                                1,
                            );

                            // Just in case we're on the last segment...
                            if k > 1 {
                                final_vector_xyz[X] =
                                    (self.mem.f32(vector_xyz + 4) + self.mem.f32(vector_xyz + 4)) * -scaling;
                                final_vector_xyz[Y] = (self.mem.f32(vector_xyz) + self.mem.f32(vector_xyz)) * scaling;
                                i += 1;
                            }
                        }
                    }

                    // Add extra vertices for ledges...
                    if type_ == HARDPLOPPER_LEDGE || type_ == HARDPLOPPER_LEDGE_LOOP {
                        let mut k: u16 = 1;
                        if i as i32 + 1 == num_segment as i32 {
                            // Do an extra time to handle final vertex of chain...
                            k += 1;
                        }
                        for _j in 0..k {
                            // Vertices...
                            if base_vertex_ledge != 0 {
                                // Five vertices...
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - final_vector_xyz[X] * 0.5,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - final_vector_xyz[Y] * 0.5,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                                    1,
                                );
                                {
                                    self.mem.set_f32(temp_xyz, 0.0);
                                    self.mem.set_f32(temp_xyz + 4, 0.0);
                                    self.mem.set_f32(temp_xyz + 8, 0.0);
                                    if randomize_ledge != 0 {
                                        let mut temp = self.random_number() as f32;
                                        temp *= ONE_OVER_256 * 0.5;
                                        self.mem.set_f32(temp_xyz, temp * final_vector_xyz[X]);
                                        self.mem.set_f32(temp_xyz + 4, temp * final_vector_xyz[Y]);
                                        temp = self.random_number() as f32;
                                        temp *= ONE_OVER_256;
                                        self.mem.set_f32(temp_xyz + 8, temp - 0.5);
                                    }
                                }
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8)
                                        + 1.0
                                        + self.mem.f32(temp_xyz + 8) * 0.5,
                                    1,
                                );
                                {
                                    self.mem.set_f32(temp_xyz, 0.0);
                                    self.mem.set_f32(temp_xyz + 4, 0.0);
                                    self.mem.set_f32(temp_xyz + 8, 0.0);
                                    if randomize_ledge != 0 {
                                        let mut temp = self.random_number() as f32;
                                        temp *= ONE_OVER_256 * 0.5;
                                        self.mem.set_f32(temp_xyz, temp * final_vector_xyz[X]);
                                        self.mem.set_f32(temp_xyz + 4, temp * final_vector_xyz[Y]);
                                        temp = self.random_number() as f32;
                                        temp *= ONE_OVER_256;
                                        self.mem.set_f32(temp_xyz + 8, temp - 0.5);
                                    }
                                }
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - self.mem.f32(temp_xyz),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - self.mem.f32(temp_xyz + 4),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8)
                                        + ledge_height as f32
                                        + self.mem.f32(temp_xyz + 8),
                                    1,
                                );
                                {
                                    self.mem.set_f32(temp_xyz, 0.0);
                                    self.mem.set_f32(temp_xyz + 4, 0.0);
                                    self.mem.set_f32(temp_xyz + 8, 0.0);
                                    if randomize_ledge != 0 {
                                        let mut temp = self.random_number() as f32;
                                        temp *= ONE_OVER_256 * 0.5;
                                        self.mem.set_f32(temp_xyz, temp * final_vector_xyz[X]);
                                        self.mem.set_f32(temp_xyz + 4, temp * final_vector_xyz[Y]);
                                        temp = self.random_number() as f32;
                                        temp *= ONE_OVER_256;
                                        self.mem.set_f32(temp_xyz + 8, temp - 0.5);
                                    }
                                }
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X]
                                        - self.mem.f32(temp_xyz),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y]
                                        - self.mem.f32(temp_xyz + 4),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8)
                                        + ledge_height as f32
                                        + self.mem.f32(temp_xyz + 8),
                                    1,
                                );
                            } else {
                                // Four vertices...
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X] * 0.5,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y] * 0.5,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                                    1,
                                );
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                                    1,
                                );
                                {
                                    self.mem.set_f32(temp_xyz, 0.0);
                                    self.mem.set_f32(temp_xyz + 4, 0.0);
                                    self.mem.set_f32(temp_xyz + 8, 0.0);
                                    if randomize_ledge != 0 {
                                        let mut temp = self.random_number() as f32;
                                        temp *= ONE_OVER_256 * 0.5;
                                        self.mem.set_f32(temp_xyz, temp * final_vector_xyz[X]);
                                        self.mem.set_f32(temp_xyz + 4, temp * final_vector_xyz[Y]);
                                        temp = self.random_number() as f32;
                                        temp *= ONE_OVER_256;
                                        self.mem.set_f32(temp_xyz + 8, temp - 0.5);
                                    }
                                }
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - self.mem.f32(temp_xyz),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - self.mem.f32(temp_xyz + 4),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8)
                                        + ledge_height as f32
                                        + self.mem.f32(temp_xyz + 8)
                                        - 1.0,
                                    1,
                                );
                                {
                                    self.mem.set_f32(temp_xyz, 0.0);
                                    self.mem.set_f32(temp_xyz + 4, 0.0);
                                    self.mem.set_f32(temp_xyz + 8, 0.0);
                                    if randomize_ledge != 0 {
                                        let mut temp = self.random_number() as f32;
                                        temp *= ONE_OVER_256 * 0.5;
                                        self.mem.set_f32(temp_xyz, temp * final_vector_xyz[X]);
                                        self.mem.set_f32(temp_xyz + 4, temp * final_vector_xyz[Y]);
                                        temp = self.random_number() as f32;
                                        temp *= ONE_OVER_256;
                                        self.mem.set_f32(temp_xyz + 8, temp - 0.5);
                                    }
                                }
                                worked &= self.room_srf_add_vertex(
                                    srf_file,
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + final_vector_xyz[X]
                                        - self.mem.f32(temp_xyz),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + final_vector_xyz[Y]
                                        - self.mem.f32(temp_xyz + 4),
                                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8)
                                        + ledge_height as f32
                                        + self.mem.f32(temp_xyz + 8)
                                        - 1.0,
                                    1,
                                );
                            }

                            // Just in case we're on the last segment...
                            if k > 1 {
                                if type_ == HARDPLOPPER_LEDGE_LOOP {
                                    self.mem.set_f32(
                                        vector_xyz,
                                        self.mem.f32(ROOM_SELECT_XYZ)
                                            - self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 12),
                                    );
                                    self.mem.set_f32(
                                        vector_xyz + 4,
                                        self.mem.f32(ROOM_SELECT_XYZ + 4)
                                            - self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 12 + 4),
                                    );
                                    self.mem.set_f32(vector_xyz + 8, 0.0);
                                    length = self.vector_length(vector_xyz);
                                    if length > 0.0 {
                                        self.mem.set_f32(vector_xyz, self.mem.f32(vector_xyz) / length);
                                        self.mem.set_f32(vector_xyz + 4, self.mem.f32(vector_xyz + 4) / length);
                                    }
                                    final_vector_xyz[X] =
                                        (self.mem.f32(last_vector_xyz + 4) + self.mem.f32(vector_xyz + 4)) * -scaling;
                                    final_vector_xyz[Y] =
                                        (self.mem.f32(last_vector_xyz) + self.mem.f32(vector_xyz)) * scaling;
                                } else {
                                    final_vector_xyz[X] =
                                        (self.mem.f32(vector_xyz + 4) + self.mem.f32(vector_xyz + 4)) * -scaling;
                                    final_vector_xyz[Y] =
                                        (self.mem.f32(vector_xyz) + self.mem.f32(vector_xyz)) * scaling;
                                }
                                i += 1;
                            }
                        }
                    }
                }
                i += 1;
            }

            // Add extra vertices for decal...  Need 4 of 'em...
            if type_ == HARDPLOPPER_DECAL {
                for i in 0..num_original {
                    worked &= self.room_srf_add_vertex(
                        srf_file,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - 2.0,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + 2.0,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                        1,
                    );
                    worked &= self.room_srf_add_vertex(
                        srf_file,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) - 2.0,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - 2.0,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                        1,
                    );
                    worked &= self.room_srf_add_vertex(
                        srf_file,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + 2.0,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) - 2.0,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                        1,
                    );
                    worked &= self.room_srf_add_vertex(
                        srf_file,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) + 2.0,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) + 2.0,
                        self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                        1,
                    );
                }
            }

            // Make sure all vertex locations are up to date...
            for i in 0..self.room.room_select_num {
                self.sdf_write_unsigned_short(
                    self.mem.u32(ROOM_SELECT_DATA + i as u32 * 4),
                    (self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12) * 256.0) as i32 as i16 as u16,
                );
                self.sdf_write_unsigned_short(
                    self.mem.u32(ROOM_SELECT_DATA + i as u32 * 4) + 2,
                    (self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4) * 256.0) as i32 as i16 as u16,
                );
                self.sdf_write_unsigned_short(
                    self.mem.u32(ROOM_SELECT_DATA + i as u32 * 4) + 4,
                    (self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8) * 256.0) as i32 as i16 as u16,
                );
            }

            if worked {
                // Add all triangles...
                if type_ == HARDPLOPPER_FENCE {
                    j = num_original; // First vertex (index into selected vertex array) of current segment...

                    for i in 0..num_segment + 1 {
                        //  s+4    s+5     s+12    s+11                s+17    s+18
                        //  s+7    s+6         s+13                        s+19
                        //  s+0    s+1
                        //  s+3    s+2
                        // Post top & bottom triangles...
                        let mut left_x: f32 = 0.8125;
                        let mut right_x: f32 = 0.96875;
                        let mut top_y: f32 = 0.53125;
                        let mut bottom_y: f32 = 0.9375;
                        self.mem.set_f32(tex_vertex_xy, left_x);
                        self.mem.set_f32(tex_vertex_xy + 4, bottom_y);
                        self.mem.set_f32(tex_vertex_xy + 8, left_x);
                        self.mem.set_f32(tex_vertex_xy + 8 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 16, right_x);
                        self.mem.set_f32(tex_vertex_xy + 16 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 24, right_x);
                        self.mem.set_f32(tex_vertex_xy + 24 + 4, bottom_y);
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 4],
                            self.room.room_select_list[j as usize + 5],
                            self.room.room_select_list[j as usize + 6],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 4],
                            self.room.room_select_list[j as usize + 6],
                            self.room.room_select_list[j as usize + 7],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 2],
                            self.room.room_select_list[j as usize + 1],
                            self.room.room_select_list[j as usize],
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 8,
                            tex_vertex_xy,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 3],
                            self.room.room_select_list[j as usize + 2],
                            self.room.room_select_list[j as usize],
                            tex_vertex_xy + 24,
                            tex_vertex_xy + 16,
                            tex_vertex_xy,
                        );

                        // Post side triangles
                        left_x = 0.0625;
                        right_x = 0.8125;
                        top_y = 0.53125;
                        bottom_y = 0.9375;
                        self.mem.set_f32(tex_vertex_xy, left_x);
                        self.mem.set_f32(tex_vertex_xy + 4, bottom_y);
                        self.mem.set_f32(tex_vertex_xy + 8, left_x);
                        self.mem.set_f32(tex_vertex_xy + 8 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 16, right_x);
                        self.mem.set_f32(tex_vertex_xy + 16 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 24, right_x);
                        self.mem.set_f32(tex_vertex_xy + 24 + 4, bottom_y);
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 7],
                            self.room.room_select_list[j as usize + 6],
                            self.room.room_select_list[j as usize + 2],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 7],
                            self.room.room_select_list[j as usize + 2],
                            self.room.room_select_list[j as usize + 3],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 4],
                            self.room.room_select_list[j as usize + 7],
                            self.room.room_select_list[j as usize + 3],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 4],
                            self.room.room_select_list[j as usize + 3],
                            self.room.room_select_list[j as usize],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 5],
                            self.room.room_select_list[j as usize + 4],
                            self.room.room_select_list[j as usize],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 5],
                            self.room.room_select_list[j as usize],
                            self.room.room_select_list[j as usize + 1],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 6],
                            self.room.room_select_list[j as usize + 5],
                            self.room.room_select_list[j as usize + 1],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            16,
                            self.room.room_select_list[j as usize + 6],
                            self.room.room_select_list[j as usize + 1],
                            self.room.room_select_list[j as usize + 2],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );

                        // Rail triangles...
                        if i < num_segment {
                            // Do bottom railing first, then top railing...
                            self.mem.set_f32(
                                vector_xyz,
                                self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 96)
                                    - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 168),
                            );
                            self.mem.set_f32(
                                vector_xyz + 4,
                                self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 96 + 4)
                                    - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 168 + 4),
                            );
                            self.mem.set_f32(vector_xyz + 8, 0.0);
                            let length = self.vector_length(vector_xyz);
                            left_x = 0.0;
                            right_x = length * 0.15;
                            top_y = 0.0625;
                            bottom_y = 0.4375;
                            self.mem.set_f32(tex_vertex_xy, left_x);
                            self.mem.set_f32(tex_vertex_xy + 4, bottom_y);
                            self.mem.set_f32(tex_vertex_xy + 8, left_x);
                            self.mem.set_f32(tex_vertex_xy + 8 + 4, top_y);
                            self.mem.set_f32(tex_vertex_xy + 16, right_x);
                            self.mem.set_f32(tex_vertex_xy + 16 + 4, top_y);
                            self.mem.set_f32(tex_vertex_xy + 24, right_x);
                            self.mem.set_f32(tex_vertex_xy + 24 + 4, bottom_y);

                            let mut k: u16 = 0;
                            while k < 4 {
                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    16,
                                    self.room.room_select_list[j as usize + 8 + k as usize],
                                    self.room.room_select_list[j as usize + 9 + k as usize],
                                    self.room.room_select_list[j as usize + 10 + k as usize],
                                    tex_vertex_xy,
                                    tex_vertex_xy + 8,
                                    tex_vertex_xy + 16,
                                );
                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    16,
                                    self.room.room_select_list[j as usize + 14 + k as usize],
                                    self.room.room_select_list[j as usize + 15 + k as usize],
                                    self.room.room_select_list[j as usize + 16 + k as usize],
                                    tex_vertex_xy,
                                    tex_vertex_xy + 16,
                                    tex_vertex_xy + 24,
                                );

                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    16,
                                    self.room.room_select_list[j as usize + 8 + k as usize],
                                    self.room.room_select_list[j as usize + 15 + k as usize],
                                    self.room.room_select_list[j as usize + 14 + k as usize],
                                    tex_vertex_xy + 8,
                                    tex_vertex_xy + 16,
                                    tex_vertex_xy + 24,
                                );
                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    16,
                                    self.room.room_select_list[j as usize + 8 + k as usize],
                                    self.room.room_select_list[j as usize + 14 + k as usize],
                                    self.room.room_select_list[j as usize + 9 + k as usize],
                                    tex_vertex_xy + 8,
                                    tex_vertex_xy + 24,
                                    tex_vertex_xy,
                                );

                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    16,
                                    self.room.room_select_list[j as usize + 15 + k as usize],
                                    self.room.room_select_list[j as usize + 8 + k as usize],
                                    self.room.room_select_list[j as usize + 10 + k as usize],
                                    tex_vertex_xy + 8,
                                    tex_vertex_xy + 16,
                                    tex_vertex_xy + 24,
                                );
                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    16,
                                    self.room.room_select_list[j as usize + 15 + k as usize],
                                    self.room.room_select_list[j as usize + 10 + k as usize],
                                    self.room.room_select_list[j as usize + 16 + k as usize],
                                    tex_vertex_xy + 8,
                                    tex_vertex_xy + 24,
                                    tex_vertex_xy,
                                );

                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    16,
                                    self.room.room_select_list[j as usize + 9 + k as usize],
                                    self.room.room_select_list[j as usize + 14 + k as usize],
                                    self.room.room_select_list[j as usize + 16 + k as usize],
                                    tex_vertex_xy + 8,
                                    tex_vertex_xy + 16,
                                    tex_vertex_xy + 24,
                                );
                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    16,
                                    self.room.room_select_list[j as usize + 9 + k as usize],
                                    self.room.room_select_list[j as usize + 16 + k as usize],
                                    self.room.room_select_list[j as usize + 10 + k as usize],
                                    tex_vertex_xy + 8,
                                    tex_vertex_xy + 24,
                                    tex_vertex_xy,
                                );
                                k += 3;
                            }
                        }

                        j += 20;
                    }
                }
                if type_ == HARDPLOPPER_STAIRS {
                    j = num_original; // First vertex (index into selected vertex array) of current segment...
                    let mut left_tex_x: f32 = 4.0;
                    right_tex_x = 0.5;
                    for i in 0..num_segment {
                        // 2    3       s+0     s+1
                        // 0    1
                        // 4?   5?      s+s+0   s+s+5
                        let skip = if i > 0 { 6 } else { 4 };
                        let skipstt = if i > 0 { 4 } else { 0 };
                        let skiplow = if (i as i32) < num_segment as i32 - 1 { 4 } else { 2 };

                        // Riser
                        let mut left_x = (self.rand() & 255) as f32 * ONE_OVER_256;
                        let mut right_x = left_x + scaling * WALL_TEXTURE_SCALE * 4.0;
                        let mut top_y: f32 = 0.0;
                        let mut bottom_y = WALL_TEXTURE_SCALE;
                        self.mem.set_f32(tex_vertex_xy, left_x);
                        self.mem.set_f32(tex_vertex_xy + 4, bottom_y);
                        self.mem.set_f32(tex_vertex_xy + 8, left_x);
                        self.mem.set_f32(tex_vertex_xy + 8 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 16, right_x);
                        self.mem.set_f32(tex_vertex_xy + 16 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 24, right_x);
                        self.mem.set_f32(tex_vertex_xy + 24 + 4, bottom_y);
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            6,
                            self.room.room_select_list[j as usize],
                            self.room.room_select_list[j as usize + 2],
                            self.room.room_select_list[j as usize + 1],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 24,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            6,
                            self.room.room_select_list[j as usize + 2],
                            self.room.room_select_list[j as usize + 3],
                            self.room.room_select_list[j as usize + 1],
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );

                        // Walkable area of step
                        self.mem.set_f32(tex_vertex_xy + 4, 0.95);
                        self.mem.set_f32(tex_vertex_xy + 8 + 4, 0.05);
                        self.mem.set_f32(tex_vertex_xy + 16 + 4, 0.05);
                        self.mem.set_f32(tex_vertex_xy + 24 + 4, 0.95);
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            5,
                            self.room.room_select_list[j as usize + 2],
                            self.room.room_select_list[j as usize + skip as usize],
                            self.room.room_select_list[j as usize + 3],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 24,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            5,
                            self.room.room_select_list[j as usize + skip as usize],
                            self.room.room_select_list[j as usize + skip as usize + 1],
                            self.room.room_select_list[j as usize + 3],
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );

                        // Right wall side
                        self.mem.set_f32(
                            vector_xyz,
                            self.mem.f32(ROOM_SELECT_XYZ + (j as u32 + skip as u32) * 12 + 12)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 36),
                        );
                        self.mem.set_f32(
                            vector_xyz + 4,
                            self.mem.f32(ROOM_SELECT_XYZ + (j as u32 + skip as u32) * 12 + 12 + 4)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 36 + 4),
                        );
                        self.mem.set_f32(vector_xyz + 8, 0.0);
                        let mut length = self.vector_length(vector_xyz);
                        left_x = right_tex_x * WALL_TEXTURE_SCALE;
                        right_x = (right_tex_x + length) * WALL_TEXTURE_SCALE;
                        top_y = 1.0 - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 36 + 8) * WALL_TEXTURE_SCALE;
                        bottom_y = 1.0
                            - self.mem.f32(ROOM_SELECT_XYZ + (j as u32 + skip as u32 + skiplow as u32) * 12 + 12 + 8)
                                * WALL_TEXTURE_SCALE;
                        self.mem.set_f32(tex_vertex_xy, left_x);
                        self.mem.set_f32(tex_vertex_xy + 4, bottom_y);
                        self.mem.set_f32(tex_vertex_xy + 8, left_x);
                        self.mem.set_f32(tex_vertex_xy + 8 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 16, right_x);
                        self.mem.set_f32(tex_vertex_xy + 16 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 24, right_x);
                        self.mem.set_f32(tex_vertex_xy + 24 + 4, bottom_y);
                        self.mem.set_f32(tex_vertex_xy + 32, left_x);
                        self.mem.set_f32(
                            tex_vertex_xy + 32 + 4,
                            1.0 - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 12 + 8) * WALL_TEXTURE_SCALE,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            6,
                            self.room.room_select_list[j as usize + 1],
                            self.room.room_select_list[j as usize + 3],
                            self.room.room_select_list[j as usize + skip as usize + 1],
                            tex_vertex_xy + 32,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            6,
                            self.room.room_select_list[j as usize + 1],
                            self.room.room_select_list[j as usize + skip as usize + 1],
                            self.room.room_select_list[j as usize + skip as usize + skiplow as usize + 1],
                            tex_vertex_xy + 32,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );
                        if i > 0 {
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                6,
                                self.room.room_select_list[j as usize + 1],
                                self.room.room_select_list[j as usize + skip as usize + skiplow as usize + 1],
                                self.room.room_select_list[j as usize + 5],
                                tex_vertex_xy + 32,
                                tex_vertex_xy + 24,
                                tex_vertex_xy,
                            );
                        }
                        right_tex_x += length;

                        // Left wall side
                        self.mem.set_f32(
                            vector_xyz,
                            self.mem.f32(ROOM_SELECT_XYZ + (j as u32 + skip as u32) * 12)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 24),
                        );
                        self.mem.set_f32(
                            vector_xyz + 4,
                            self.mem.f32(ROOM_SELECT_XYZ + (j as u32 + skip as u32) * 12 + 4)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 24 + 4),
                        );
                        self.mem.set_f32(vector_xyz + 8, 0.0);
                        length = self.vector_length(vector_xyz);
                        left_x = (left_tex_x - length) * WALL_TEXTURE_SCALE;
                        right_x = left_tex_x * WALL_TEXTURE_SCALE;
                        top_y = 1.0 - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 24 + 8) * WALL_TEXTURE_SCALE;
                        bottom_y = 1.0
                            - self.mem.f32(ROOM_SELECT_XYZ + (j as u32 + skip as u32 + skiplow as u32) * 12 + 8)
                                * WALL_TEXTURE_SCALE;
                        self.mem.set_f32(tex_vertex_xy, left_x);
                        self.mem.set_f32(tex_vertex_xy + 4, bottom_y);
                        self.mem.set_f32(tex_vertex_xy + 8, left_x);
                        self.mem.set_f32(tex_vertex_xy + 8 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 16, right_x);
                        self.mem.set_f32(tex_vertex_xy + 16 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 24, right_x);
                        self.mem.set_f32(tex_vertex_xy + 24 + 4, bottom_y);
                        self.mem.set_f32(tex_vertex_xy + 32, right_x);
                        self.mem.set_f32(
                            tex_vertex_xy + 32 + 4,
                            1.0 - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 8) * WALL_TEXTURE_SCALE,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            6,
                            self.room.room_select_list[j as usize],
                            self.room.room_select_list[j as usize + skip as usize],
                            self.room.room_select_list[j as usize + 2],
                            tex_vertex_xy + 32,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            6,
                            self.room.room_select_list[j as usize],
                            self.room.room_select_list[j as usize + skip as usize + skiplow as usize],
                            self.room.room_select_list[j as usize + skip as usize],
                            tex_vertex_xy + 32,
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                        );
                        if i > 0 {
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                6,
                                self.room.room_select_list[j as usize],
                                self.room.room_select_list[j as usize + 4],
                                self.room.room_select_list[j as usize + skip as usize + skiplow as usize],
                                tex_vertex_xy + 32,
                                tex_vertex_xy + 24,
                                tex_vertex_xy,
                            );
                        }
                        left_tex_x -= length;

                        // Unseen bottom (for lines)
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            6,
                            self.room.room_select_list[j as usize + skipstt as usize],
                            self.room.room_select_list[j as usize + skipstt as usize + 1],
                            self.room.room_select_list[j as usize + skip as usize + skiplow as usize + 1],
                            NULL,
                            NULL,
                            NULL,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            6,
                            self.room.room_select_list[j as usize + skipstt as usize],
                            self.room.room_select_list[j as usize + skip as usize + skiplow as usize + 1],
                            self.room.room_select_list[j as usize + skip as usize + skiplow as usize],
                            NULL,
                            NULL,
                            NULL,
                        );
                        j += skip;
                    }
                }
                if type_ == HARDPLOPPER_LEDGE || type_ == HARDPLOPPER_LEDGE_LOOP {
                    let skiplow = if base_vertex_ledge != 0 { 1 } else { 0 };
                    scaling = WALL_TEXTURE_SCALE;
                    if type_ == HARDPLOPPER_LEDGE_LOOP {
                        // Find the total length of the ledge...
                        j = num_original; // First vertex (index into selected vertex array) of current segment...
                        right_tex_x = 0.0;
                        for i in 0..num_segment + 1 {
                            let mut skip = j + skiplow + 4;
                            if i >= num_segment {
                                skip = num_original;
                            }
                            self.mem.set_f32(
                                vector_xyz,
                                self.mem.f32(ROOM_SELECT_XYZ + (skip as u32 + skiplow as u32) * 12 + 24)
                                    - self.mem.f32(ROOM_SELECT_XYZ + (j as u32 + skiplow as u32) * 12 + 24),
                            );
                            self.mem.set_f32(
                                vector_xyz + 4,
                                self.mem.f32(ROOM_SELECT_XYZ + (skip as u32 + skiplow as u32) * 12 + 24 + 4)
                                    - self.mem.f32(ROOM_SELECT_XYZ + (j as u32 + skiplow as u32) * 12 + 24 + 4),
                            );
                            self.mem.set_f32(vector_xyz + 8, 0.0);
                            let length = self.vector_length(vector_xyz);
                            right_tex_x += length;
                            j += skiplow + 4;
                        }
                        // Recompute scaling to ensure a complete wrap of texture coordinates...
                        if right_tex_x > 0.0 {
                            scaling = (right_tex_x * WALL_TEXTURE_SCALE) as i32 as f32;
                            scaling /= right_tex_x;
                        }
                    }
                    j = num_original; // First vertex (index into selected vertex array) of current segment...
                    right_tex_x = 0.0;
                    for i in 0..num_segment + (type_ == HARDPLOPPER_LEDGE_LOOP) as u16 {
                        // Skip takes the place of j (for next set of vertices)...
                        let mut skip = j + skiplow + 4;
                        if i >= num_segment {
                            skip = num_original;
                        }

                        // Ledge cap triangles...
                        self.mem.set_f32(
                            vector_xyz,
                            self.mem.f32(ROOM_SELECT_XYZ + (skip as u32 + skiplow as u32) * 12 + 24)
                                - self.mem.f32(ROOM_SELECT_XYZ + (j as u32 + skiplow as u32) * 12 + 24),
                        );
                        self.mem.set_f32(
                            vector_xyz + 4,
                            self.mem.f32(ROOM_SELECT_XYZ + (skip as u32 + skiplow as u32) * 12 + 24 + 4)
                                - self.mem.f32(ROOM_SELECT_XYZ + (j as u32 + skiplow as u32) * 12 + 24 + 4),
                        );
                        self.mem.set_f32(vector_xyz + 8, 0.0);
                        let length = self.vector_length(vector_xyz);
                        let right_x = right_tex_x * scaling;
                        let left_x = (right_tex_x + length) * scaling;
                        let mut top_y: f32 = 0.0390625;
                        let mut bottom_y: f32 = 0.9609375;
                        right_tex_x += length;
                        self.mem.set_f32(tex_vertex_xy, left_x);
                        self.mem.set_f32(tex_vertex_xy + 4, bottom_y);
                        self.mem.set_f32(tex_vertex_xy + 8, left_x);
                        self.mem.set_f32(tex_vertex_xy + 8 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 16, right_x);
                        self.mem.set_f32(tex_vertex_xy + 16 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 24, right_x);
                        self.mem.set_f32(tex_vertex_xy + 24 + 4, bottom_y);
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            5,
                            self.room.room_select_list[skip as usize + skiplow as usize + 2],
                            self.room.room_select_list[skip as usize + skiplow as usize + 3],
                            self.room.room_select_list[j as usize + skiplow as usize + 3],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            5,
                            self.room.room_select_list[skip as usize + skiplow as usize + 2],
                            self.room.room_select_list[j as usize + skiplow as usize + 3],
                            self.room.room_select_list[j as usize + skiplow as usize + 2],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );

                        // Ledge base triangles...
                        if base_vertex_ledge != 0 {
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                5,
                                self.room.room_select_list[skip as usize + 1],
                                self.room.room_select_list[skip as usize + 2],
                                self.room.room_select_list[j as usize + 2],
                                tex_vertex_xy,
                                tex_vertex_xy + 8,
                                tex_vertex_xy + 16,
                            );
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                5,
                                self.room.room_select_list[skip as usize + 1],
                                self.room.room_select_list[j as usize + 2],
                                self.room.room_select_list[j as usize + 1],
                                tex_vertex_xy,
                                tex_vertex_xy + 16,
                                tex_vertex_xy + 24,
                            );
                        }

                        // Unseen bottom (for lines)
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            5,
                            self.room.room_select_list[skip as usize],
                            self.room.room_select_list[skip as usize + 1],
                            self.room.room_select_list[j as usize + 1],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            5,
                            self.room.room_select_list[skip as usize],
                            self.room.room_select_list[j as usize + 1],
                            self.room.room_select_list[j as usize],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );

                        // Ledge wall triangles...
                        top_y = 0.0;
                        bottom_y = (self.mem.f32(ROOM_SELECT_XYZ + (skip as u32 + skiplow as u32) * 12 + 24 + 8)
                            - self.mem.f32(ROOM_SELECT_XYZ + (skip as u32 + skiplow as u32) * 12 + 12 + 8))
                            * WALL_TEXTURE_SCALE;
                        self.mem.set_f32(tex_vertex_xy, left_x);
                        self.mem.set_f32(tex_vertex_xy + 4, bottom_y);
                        self.mem.set_f32(tex_vertex_xy + 8, left_x);
                        self.mem.set_f32(tex_vertex_xy + 8 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 16, right_x);
                        self.mem.set_f32(tex_vertex_xy + 16 + 4, top_y);
                        self.mem.set_f32(tex_vertex_xy + 24, right_x);
                        self.mem.set_f32(tex_vertex_xy + 24 + 4, bottom_y);
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            4,
                            self.room.room_select_list[skip as usize + skiplow as usize + 1],
                            self.room.room_select_list[skip as usize + skiplow as usize + 2],
                            self.room.room_select_list[j as usize + skiplow as usize + 2],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            4,
                            self.room.room_select_list[skip as usize + skiplow as usize + 1],
                            self.room.room_select_list[j as usize + skiplow as usize + 2],
                            self.room.room_select_list[j as usize + skiplow as usize + 1],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );

                        // Skip to the next set of vertices...
                        j += skiplow + 4;
                    }
                }
                if type_ == HARDPLOPPER_DECAL {
                    width &= 15; // Really decal number...
                    let mut temp = (width & 3) as f32 * 0.25;
                    let left_x = temp + 0.0078125;
                    let right_x = temp + 0.2421875;
                    temp = (width >> 2) as f32 * 0.25;
                    let top_y = temp + 0.0078125;
                    let bottom_y = temp + 0.2421875;
                    self.mem.set_f32(tex_vertex_xy, left_x);
                    self.mem.set_f32(tex_vertex_xy + 4, bottom_y);
                    self.mem.set_f32(tex_vertex_xy + 8, left_x);
                    self.mem.set_f32(tex_vertex_xy + 8 + 4, top_y);
                    self.mem.set_f32(tex_vertex_xy + 16, right_x);
                    self.mem.set_f32(tex_vertex_xy + 16 + 4, top_y);
                    self.mem.set_f32(tex_vertex_xy + 24, right_x);
                    self.mem.set_f32(tex_vertex_xy + 24 + 4, bottom_y);

                    j = num_original;
                    for _i in 0..num_original {
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            29,
                            self.room.room_select_list[j as usize],
                            self.room.room_select_list[j as usize + 1],
                            self.room.room_select_list[j as usize + 2],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            29,
                            self.room.room_select_list[j as usize],
                            self.room.room_select_list[j as usize + 2],
                            self.room.room_select_list[j as usize + 3],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );
                        j += 4;
                    }
                }
                if type_ == HARDPLOPPER_PAVEMENT {
                    self.mem.set_f32(tex_vertex_xy, 0.0);
                    self.mem.set_f32(tex_vertex_xy + 8, 0.0);
                    self.mem.set_f32(tex_vertex_xy + 16, 1.0);
                    self.mem.set_f32(tex_vertex_xy + 24, 1.0);
                    j = num_original; // First vertex (index into selected vertex array) of current segment...
                    for _i in 0..num_segment {
                        // Reset bottom edges...
                        self.mem.set_f32(tex_vertex_xy + 4, 0.0);
                        self.mem.set_f32(tex_vertex_xy + 24 + 4, 0.0);

                        // Left side of road...
                        self.mem.set_f32(
                            vector_xyz,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 24),
                        );
                        self.mem.set_f32(
                            vector_xyz + 4,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 4)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 24 + 4),
                        );
                        self.mem.set_f32(
                            vector_xyz + 8,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 8)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 24 + 8),
                        );
                        let mut length = self.vector_length(vector_xyz);
                        self.mem.set_f32(tex_vertex_xy + 8 + 4, length * WALL_TEXTURE_SCALE * 4.0 + 0.25);
                        self.mem.set_f32(
                            tex_vertex_xy + 8 + 4,
                            (self.mem.f32(tex_vertex_xy + 8 + 4) * 4.0) as i32 as f32 * 0.25,
                        );

                        // Right side of road...
                        self.mem.set_f32(
                            vector_xyz,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 12)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 36),
                        );
                        self.mem.set_f32(
                            vector_xyz + 4,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 12 + 4)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 36 + 4),
                        );
                        self.mem.set_f32(
                            vector_xyz + 8,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 12 + 8)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 36 + 8),
                        );
                        length = self.vector_length(vector_xyz);
                        self.mem.set_f32(tex_vertex_xy + 16 + 4, length * WALL_TEXTURE_SCALE * 4.0 + 0.25);
                        self.mem.set_f32(
                            tex_vertex_xy + 16 + 4,
                            (self.mem.f32(tex_vertex_xy + 16 + 4) * 4.0) as i32 as f32 * 0.25,
                        );

                        // Plop the triangles...
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            17,
                            self.room.room_select_list[j as usize],
                            self.room.room_select_list[j as usize + 2],
                            self.room.room_select_list[j as usize + 3],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            17,
                            self.room.room_select_list[j as usize],
                            self.room.room_select_list[j as usize + 3],
                            self.room.room_select_list[j as usize + 1],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );
                        j += 2;
                    }
                }
                if type_ == HARDPLOPPER_BORDER {
                    let texture = (ledge_height - 2) & 31;
                    self.mem.set_f32(tex_vertex_xy, 0.0);
                    self.mem.set_f32(tex_vertex_xy + 8, 0.0);
                    self.mem.set_f32(tex_vertex_xy + 16, 0.0);
                    self.mem.set_f32(tex_vertex_xy + 24, 0.0);
                    self.mem.set_f32(tex_vertex_xy + 4, 0.0625);
                    self.mem.set_f32(tex_vertex_xy + 8 + 4, 0.0625);
                    self.mem.set_f32(tex_vertex_xy + 16 + 4, 0.9375);
                    self.mem.set_f32(tex_vertex_xy + 24 + 4, 0.9375);
                    j = num_original; // First vertex (index into selected vertex array) of current segment...
                    for _i in 0..num_segment {
                        // Reset edges...
                        self.mem.set_f32(tex_vertex_xy, self.mem.f32(tex_vertex_xy + 8));
                        self.mem.set_f32(tex_vertex_xy + 24, self.mem.f32(tex_vertex_xy + 16));

                        // Left side of border...
                        self.mem.set_f32(
                            vector_xyz,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 24),
                        );
                        self.mem.set_f32(
                            vector_xyz + 4,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 4)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 24 + 4),
                        );
                        self.mem.set_f32(
                            vector_xyz + 8,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 8)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 24 + 8),
                        );
                        let mut length = self.vector_length(vector_xyz);
                        self.mem.set_f32(
                            tex_vertex_xy + 8,
                            self.mem.f32(tex_vertex_xy) + length * WALL_TEXTURE_SCALE * 2.0,
                        );

                        // Right side of border...
                        self.mem.set_f32(
                            vector_xyz,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 12)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 36),
                        );
                        self.mem.set_f32(
                            vector_xyz + 4,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 12 + 4)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 36 + 4),
                        );
                        self.mem.set_f32(
                            vector_xyz + 8,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 12 + 8)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 36 + 8),
                        );
                        length = self.vector_length(vector_xyz);
                        self.mem.set_f32(
                            tex_vertex_xy + 16,
                            self.mem.f32(tex_vertex_xy + 24) + length * WALL_TEXTURE_SCALE * 2.0,
                        );

                        // Average 'em together...
                        self.mem.set_f32(
                            tex_vertex_xy + 8,
                            (self.mem.f32(tex_vertex_xy + 8) + self.mem.f32(tex_vertex_xy + 16)) * 0.5,
                        );
                        self.mem.set_f32(tex_vertex_xy + 16, self.mem.f32(tex_vertex_xy + 8));

                        // Plop the triangles...
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            texture,
                            self.room.room_select_list[j as usize],
                            self.room.room_select_list[j as usize + 2],
                            self.room.room_select_list[j as usize + 3],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            texture,
                            self.room.room_select_list[j as usize],
                            self.room.room_select_list[j as usize + 3],
                            self.room.room_select_list[j as usize + 1],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );
                        j += 2;
                    }
                }
                if type_ == HARDPLOPPER_MINE {
                    self.mem.set_f32(tex_vertex_xy, 0.0);
                    self.mem.set_f32(tex_vertex_xy + 8, 0.0);
                    self.mem.set_f32(tex_vertex_xy + 16, 0.0);
                    self.mem.set_f32(tex_vertex_xy + 24, 0.0);
                    j = num_original; // First vertex (index into selected vertex array) of current segment...
                    for i in 0..num_segment {
                        // Reset edges...
                        self.mem.set_f32(tex_vertex_xy, self.mem.f32(tex_vertex_xy + 8));
                        self.mem.set_f32(tex_vertex_xy + 24, self.mem.f32(tex_vertex_xy + 16));

                        // Left side of border...
                        self.mem.set_f32(
                            vector_xyz,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 96)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 216),
                        );
                        self.mem.set_f32(
                            vector_xyz + 4,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 96 + 4)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 216 + 4),
                        );
                        self.mem.set_f32(
                            vector_xyz + 8,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 96 + 8)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 216 + 8),
                        );
                        let mut length = self.vector_length(vector_xyz);
                        self.mem.set_f32(
                            tex_vertex_xy + 8,
                            self.mem.f32(tex_vertex_xy) + length * WALL_TEXTURE_SCALE * 2.0,
                        );

                        // Right side of border...
                        self.mem.set_f32(
                            vector_xyz,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 108)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 228),
                        );
                        self.mem.set_f32(
                            vector_xyz + 4,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 108 + 4)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 228 + 4),
                        );
                        self.mem.set_f32(
                            vector_xyz + 8,
                            self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 108 + 8)
                                - self.mem.f32(ROOM_SELECT_XYZ + j as u32 * 12 + 228 + 8),
                        );
                        length = self.vector_length(vector_xyz);
                        self.mem.set_f32(
                            tex_vertex_xy + 16,
                            self.mem.f32(tex_vertex_xy + 24) + length * WALL_TEXTURE_SCALE * 2.0,
                        );

                        // Average 'em together...
                        self.mem.set_f32(
                            tex_vertex_xy + 8,
                            (self.mem.f32(tex_vertex_xy + 8) + self.mem.f32(tex_vertex_xy + 16)) * 0.5,
                        );
                        self.mem.set_f32(tex_vertex_xy + 16, self.mem.f32(tex_vertex_xy + 8));

                        // Plop rail triangles...
                        self.mem.set_f32(tex_vertex_xy, self.mem.f32(tex_vertex_xy) * 0.25);
                        self.mem.set_f32(tex_vertex_xy + 8, self.mem.f32(tex_vertex_xy + 8) * 0.25);
                        self.mem.set_f32(tex_vertex_xy + 16, self.mem.f32(tex_vertex_xy + 16) * 0.25);
                        self.mem.set_f32(tex_vertex_xy + 24, self.mem.f32(tex_vertex_xy + 24) * 0.25);
                        let mut k: u16 = 0;
                        while k < 5 {
                            // Left side
                            self.mem.set_f32(tex_vertex_xy + 4, 0.00);
                            self.mem.set_f32(tex_vertex_xy + 8 + 4, 0.00);
                            self.mem.set_f32(tex_vertex_xy + 16 + 4, 0.25);
                            self.mem.set_f32(tex_vertex_xy + 24 + 4, 0.25);
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                14,
                                self.room.room_select_list[(j as usize) + k as usize],
                                self.room.room_select_list[j as usize + 10 + k as usize],
                                self.room.room_select_list[j as usize + 11 + k as usize],
                                tex_vertex_xy,
                                tex_vertex_xy + 8,
                                tex_vertex_xy + 16,
                            );
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                14,
                                self.room.room_select_list[(j as usize) + k as usize],
                                self.room.room_select_list[j as usize + 11 + k as usize],
                                self.room.room_select_list[j as usize + 1 + k as usize],
                                tex_vertex_xy,
                                tex_vertex_xy + 16,
                                tex_vertex_xy + 24,
                            );

                            // Top side
                            self.mem.set_f32(tex_vertex_xy + 4, 0.25);
                            self.mem.set_f32(tex_vertex_xy + 8 + 4, 0.25);
                            self.mem.set_f32(tex_vertex_xy + 16 + 4, 0.50);
                            self.mem.set_f32(tex_vertex_xy + 24 + 4, 0.50);
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                14,
                                self.room.room_select_list[j as usize + 1 + k as usize],
                                self.room.room_select_list[j as usize + 11 + k as usize],
                                self.room.room_select_list[j as usize + 12 + k as usize],
                                tex_vertex_xy,
                                tex_vertex_xy + 8,
                                tex_vertex_xy + 16,
                            );
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                14,
                                self.room.room_select_list[j as usize + 1 + k as usize],
                                self.room.room_select_list[j as usize + 12 + k as usize],
                                self.room.room_select_list[j as usize + 2 + k as usize],
                                tex_vertex_xy,
                                tex_vertex_xy + 16,
                                tex_vertex_xy + 24,
                            );

                            // Right side
                            self.mem.set_f32(tex_vertex_xy + 4, 0.50);
                            self.mem.set_f32(tex_vertex_xy + 8 + 4, 0.50);
                            self.mem.set_f32(tex_vertex_xy + 16 + 4, 0.75);
                            self.mem.set_f32(tex_vertex_xy + 24 + 4, 0.75);
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                14,
                                self.room.room_select_list[j as usize + 2 + k as usize],
                                self.room.room_select_list[j as usize + 12 + k as usize],
                                self.room.room_select_list[j as usize + 13 + k as usize],
                                tex_vertex_xy,
                                tex_vertex_xy + 8,
                                tex_vertex_xy + 16,
                            );
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                14,
                                self.room.room_select_list[j as usize + 2 + k as usize],
                                self.room.room_select_list[j as usize + 13 + k as usize],
                                self.room.room_select_list[j as usize + 3 + k as usize],
                                tex_vertex_xy,
                                tex_vertex_xy + 16,
                                tex_vertex_xy + 24,
                            );

                            // Under side
                            self.mem.set_f32(tex_vertex_xy + 4, 0.75);
                            self.mem.set_f32(tex_vertex_xy + 8 + 4, 0.75);
                            self.mem.set_f32(tex_vertex_xy + 16 + 4, 1.00);
                            self.mem.set_f32(tex_vertex_xy + 24 + 4, 1.00);
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                14,
                                self.room.room_select_list[j as usize + 3 + k as usize],
                                self.room.room_select_list[j as usize + 13 + k as usize],
                                self.room.room_select_list[j as usize + 10 + k as usize],
                                tex_vertex_xy,
                                tex_vertex_xy + 8,
                                tex_vertex_xy + 16,
                            );
                            self.room_srf_add_texture_triangle(
                                srf_file,
                                14,
                                self.room.room_select_list[j as usize + 3 + k as usize],
                                self.room.room_select_list[j as usize + 10 + k as usize],
                                self.room.room_select_list[(j as usize) + k as usize],
                                tex_vertex_xy,
                                tex_vertex_xy + 16,
                                tex_vertex_xy + 24,
                            );

                            // Plop starting segment endcaps...
                            if i == 0 {
                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    14,
                                    self.room.room_select_list[(j as usize) + k as usize],
                                    self.room.room_select_list[j as usize + 1 + k as usize],
                                    self.room.room_select_list[j as usize + 2 + k as usize],
                                    tex_vertex_xy,
                                    tex_vertex_xy + 8,
                                    tex_vertex_xy + 16,
                                );
                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    14,
                                    self.room.room_select_list[(j as usize) + k as usize],
                                    self.room.room_select_list[j as usize + 2 + k as usize],
                                    self.room.room_select_list[j as usize + 3 + k as usize],
                                    tex_vertex_xy,
                                    tex_vertex_xy + 16,
                                    tex_vertex_xy + 24,
                                );
                            }

                            // Plop ending segment endcaps...
                            if i as i32 == num_segment as i32 - 1 {
                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    14,
                                    self.room.room_select_list[j as usize + 10 + k as usize],
                                    self.room.room_select_list[j as usize + 13 + k as usize],
                                    self.room.room_select_list[j as usize + 12 + k as usize],
                                    tex_vertex_xy,
                                    tex_vertex_xy + 8,
                                    tex_vertex_xy + 16,
                                );
                                self.room_srf_add_texture_triangle(
                                    srf_file,
                                    14,
                                    self.room.room_select_list[j as usize + 10 + k as usize],
                                    self.room.room_select_list[j as usize + 12 + k as usize],
                                    self.room.room_select_list[j as usize + 11 + k as usize],
                                    tex_vertex_xy,
                                    tex_vertex_xy + 16,
                                    tex_vertex_xy + 24,
                                );
                            }

                            k += 4;
                        }
                        self.mem.set_f32(tex_vertex_xy, self.mem.f32(tex_vertex_xy) * 4.00);
                        self.mem.set_f32(tex_vertex_xy + 8, self.mem.f32(tex_vertex_xy + 8) * 4.00);
                        self.mem.set_f32(tex_vertex_xy + 16, self.mem.f32(tex_vertex_xy + 16) * 4.00);
                        self.mem.set_f32(tex_vertex_xy + 24, self.mem.f32(tex_vertex_xy + 24) * 4.00);

                        // Plop wooden tie triangles
                        self.mem.set_f32(tex_vertex_xy + 4, 0.00);
                        self.mem.set_f32(tex_vertex_xy + 8 + 4, 0.00);
                        self.mem.set_f32(tex_vertex_xy + 16 + 4, 1.00);
                        self.mem.set_f32(tex_vertex_xy + 24 + 4, 1.00);
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            15,
                            self.room.room_select_list[j as usize + 8],
                            self.room.room_select_list[j as usize + 18],
                            self.room.room_select_list[j as usize + 19],
                            tex_vertex_xy,
                            tex_vertex_xy + 8,
                            tex_vertex_xy + 16,
                        );
                        self.room_srf_add_texture_triangle(
                            srf_file,
                            15,
                            self.room.room_select_list[j as usize + 8],
                            self.room.room_select_list[j as usize + 19],
                            self.room.room_select_list[j as usize + 9],
                            tex_vertex_xy,
                            tex_vertex_xy + 16,
                            tex_vertex_xy + 24,
                        );

                        j += 10;
                    }
                }
            }

            // Delete all control vertices...
            self.room.room_select_num = num_original;
            i = 50000;
            while i > 0 {
                i -= 1;
                if self.room_select_inlist(i) {
                    self.room_srf_delete_vertex(srf_file, i);
                }
            }
            self.room.room_select_num = 0;
            self.room_srf_autotexture(srf_file);
        }
        self.mem.leave(stack);
    }

    /// This function copies the selected vertices and any attached triangles into an internal
    /// copy buffer...
    pub fn room_srf_copy(&mut self, data: Ptr) {
        let mut vertex_xyz: [f32; 3] = [0.0; 3];

        if self.room.room_select_num > 0 && self.room.room_select_num < MAX_ROOM_COPY_VERTEX {
            let mut tex_vertex_data = data + self.sdf_read_unsigned_int(data + SRF_TEX_VERTEX_OFFSET);
            tex_vertex_data += 2;
            let mut triangle_data = data + self.sdf_read_unsigned_int(data + SRF_TRIANGLE_OFFSET);
            // Copy selected vertices into buffer...
            for i in 0..self.room.room_select_num {
                self.room.room_copy_vertex_original[i as usize] = self.room.room_select_list[i as usize];
                self.mem.set_f32(ROOM_COPY_VERTEX_XYZ + i as u32 * 12, self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12));
                self.mem.set_f32(
                    ROOM_COPY_VERTEX_XYZ + i as u32 * 12 + 4,
                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 4),
                );
                self.mem.set_f32(
                    ROOM_COPY_VERTEX_XYZ + i as u32 * 12 + 8,
                    self.mem.f32(ROOM_SELECT_XYZ + i as u32 * 12 + 8),
                );
            }
            self.room.num_room_copy_vertex = self.room.room_select_num as u32;
            // Copy selected tex triangles and related stuff into buffer...
            self.room.num_room_copy_triangle = 0;
            for i in 0..MAX_ROOM_TEXTURE {
                let num_triangle = self.sdf_read_unsigned_short(triangle_data);
                triangle_data += 2;
                for _j in 0..num_triangle {
                    let mut match_count: u8 = 0;
                    for _k in 0..3u16 {
                        let vertex = self.sdf_read_unsigned_short(triangle_data);
                        triangle_data += 4;
                        if self.room_select_inlist(vertex) {
                            match_count += 1;
                        }
                    }
                    if match_count == 3 && self.room.num_room_copy_triangle < MAX_ROOM_COPY_TRIANGLE {
                        // All 3 of this triangle's vertices are selected, so let's add it to our list...
                        triangle_data -= 12;
                        for k in 0..3u16 {
                            let vertex = self.sdf_read_unsigned_short(triangle_data);
                            triangle_data += 2;
                            let tex_vertex = self.sdf_read_unsigned_short(triangle_data);
                            triangle_data += 2;
                            {
                                vertex_xyz[X] = self.sdf_read_unsigned_short(tex_vertex_data + tex_vertex as u32 * 4)
                                    as i16 as f32
                                    * ONE_OVER_256;
                                vertex_xyz[Y] = self
                                    .sdf_read_unsigned_short(tex_vertex_data + tex_vertex as u32 * 4 + 2)
                                    as i16 as f32
                                    * ONE_OVER_256;
                                vertex_xyz[Z] = 0.0;
                            }
                            self.mem.set_u16(
                                ROOM_COPY_TRIANGLE_VERTEX + self.room.num_room_copy_triangle * 6 + k as u32 * 2,
                                vertex,
                            );
                            self.mem.set_f32(
                                ROOM_COPY_TRIANGLE_TEX_VERTEX_XY + self.room.num_room_copy_triangle * 24 + k as u32 * 8,
                                vertex_xyz[X],
                            );
                            self.mem.set_f32(
                                ROOM_COPY_TRIANGLE_TEX_VERTEX_XY
                                    + self.room.num_room_copy_triangle * 24
                                    + k as u32 * 8
                                    + 4,
                                vertex_xyz[Y],
                            );
                        }
                        self.room.room_copy_triangle_texture[self.room.num_room_copy_triangle as usize] = i;
                        self.room.num_room_copy_triangle += 1;
                    }
                }
            }
        }
    }

    /// This function pastes the stuff in the internal copy buffer back into the room...
    pub fn room_srf_paste(&mut self, data: Ptr) {
        // Error Check...
        let vertex_data = data + self.sdf_read_unsigned_int(data + SRF_VERTEX_OFFSET);
        let num_vertex_original = self.sdf_read_unsigned_short(vertex_data);
        let mut temp = num_vertex_original as u32;
        temp += self.room.num_room_copy_vertex;
        if temp > 65535 {
            return;
        }

        // Add all copied vertices back into room...
        {
            self.room.room_select_num = 0;
        }
        let mut worked: u8 = 0;
        for i in 0..self.room.num_room_copy_vertex as u16 {
            worked |= self.room_srf_add_vertex(
                data,
                self.mem.f32(ROOM_COPY_VERTEX_XYZ + i as u32 * 12),
                self.mem.f32(ROOM_COPY_VERTEX_XYZ + i as u32 * 12 + 4),
                self.mem.f32(ROOM_COPY_VERTEX_XYZ + i as u32 * 12 + 8),
                1,
            ) as u8;
        }
        let mut vertex: [u16; 3] = [0; 3];

        if worked != 0 {
            // Add all of the copied triangles back into room...
            for i in 0..self.room.num_room_copy_triangle as u16 {
                worked = 0;
                for j in 0..3u16 {
                    vertex[j as usize] = 0;
                    let mut k: u16 = 0;
                    while (k as u32) < self.room.num_room_copy_vertex {
                        if self.mem.u16(ROOM_COPY_TRIANGLE_VERTEX + i as u32 * 6 + j as u32 * 2)
                            == self.room.room_copy_vertex_original[k as usize]
                        {
                            vertex[j as usize] = k + num_vertex_original;
                            k = self.room.num_room_copy_vertex as u16;
                            worked += 1;
                        }
                        k += 1;
                    }
                }
                if worked == 3 {
                    self.room_srf_add_texture_triangle(
                        data,
                        self.room.room_copy_triangle_texture[i as usize] as u8,
                        vertex[0],
                        vertex[1],
                        vertex[2],
                        ROOM_COPY_TRIANGLE_TEX_VERTEX_XY + i as u32 * 24,
                        ROOM_COPY_TRIANGLE_TEX_VERTEX_XY + i as u32 * 24 + 8,
                        ROOM_COPY_TRIANGLE_TEX_VERTEX_XY + i as u32 * 24 + 16,
                    );
                }
            }
        }
    }

    /// This function finds the center xyz position of a given wall...  Returns TRUE if it worked
    /// and fills in the values of center_xyz[]...  Returns FALSE if it failed...
    pub fn room_find_wall_center(
        &mut self,
        data: Ptr,
        rotation: u16,
        mut wall: u16,
        center_xyz: Ptr,
        offset_xyz: Ptr,
        mut normal_add: f32,
    ) -> bool {
        // Generate the rotation information...
        let angle = rotation as f32 * (2.0 * PI / 65536.0);
        let sine = sin(angle);
        let cosine = cos(angle);
        let x = self.mem.f32(offset_xyz);
        let y = self.mem.f32(offset_xyz + 4);
        let z = self.mem.f32(offset_xyz + 8);

        // Start to read the SRF file...
        let mut vertex_data = data + self.sdf_read_unsigned_int(data + SRF_VERTEX_OFFSET);
        vertex_data += 2;
        let mut exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
        let num_exterior_wall = self.sdf_read_unsigned_short(exterior_wall_data);
        exterior_wall_data += 2;
        let mut temp_xyz: [f32; 3] = [0.0; 3];
        let mut vertex_xyz: [f32; 3] = [0.0; 3];
        let mut side_xy: [f32; 2] = [0.0; 2];
        let last_vertex: u16;
        if wall < num_exterior_wall {
            let vertex = self.sdf_read_unsigned_short(exterior_wall_data + 3 * wall as u32);
            if wall == 0 {
                last_vertex = self.sdf_read_unsigned_short(exterior_wall_data + 3 * num_exterior_wall as u32 - 3);
            } else {
                wall -= 1;
                last_vertex = self.sdf_read_unsigned_short(exterior_wall_data + 3 * wall as u32);
            }
            {
                temp_xyz[X] =
                    self.sdf_read_unsigned_short(vertex_data + last_vertex as u32 * 6) as i16 as f32 * ONE_OVER_256;
                temp_xyz[Y] =
                    self.sdf_read_unsigned_short(vertex_data + last_vertex as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256;
                temp_xyz[Z] =
                    self.sdf_read_unsigned_short(vertex_data + last_vertex as u32 * 6 + 4) as i16 as f32 * ONE_OVER_256;
                vertex_xyz[X] = cosine * temp_xyz[X] - sine * temp_xyz[Y] + x;
                vertex_xyz[Y] = sine * temp_xyz[X] + cosine * temp_xyz[Y] + y;
                vertex_xyz[Z] = temp_xyz[Z] + z;
            }
            self.mem.set_f32(center_xyz, vertex_xyz[X]);
            self.mem.set_f32(center_xyz + 4, vertex_xyz[Y]);
            self.mem.set_f32(center_xyz + 8, vertex_xyz[Z]);
            {
                temp_xyz[X] =
                    self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6) as i16 as f32 * ONE_OVER_256;
                temp_xyz[Y] =
                    self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256;
                temp_xyz[Z] =
                    self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6 + 4) as i16 as f32 * ONE_OVER_256;
                vertex_xyz[X] = cosine * temp_xyz[X] - sine * temp_xyz[Y] + x;
                vertex_xyz[Y] = sine * temp_xyz[X] + cosine * temp_xyz[Y] + y;
                vertex_xyz[Z] = temp_xyz[Z] + z;
            }
            if normal_add > 0.001 {
                side_xy[X] = vertex_xyz[Y] - self.mem.f32(center_xyz + 4);
                side_xy[Y] = -(vertex_xyz[X] - self.mem.f32(center_xyz));
                let distance = sqrt(side_xy[X] * side_xy[X] + side_xy[Y] * side_xy[Y]) + 0.0000001;
                normal_add /= distance;
                self.mem.set_f32(center_xyz, self.mem.f32(center_xyz) + vertex_xyz[X]);
                self.mem.set_f32(center_xyz + 4, self.mem.f32(center_xyz + 4) + vertex_xyz[Y]);
                self.mem.set_f32(center_xyz + 8, self.mem.f32(center_xyz + 8) + vertex_xyz[Z]);
                self.mem.set_f32(center_xyz, self.mem.f32(center_xyz) * 0.5);
                self.mem.set_f32(center_xyz + 4, self.mem.f32(center_xyz + 4) * 0.5);
                self.mem.set_f32(center_xyz + 8, self.mem.f32(center_xyz + 8) * 0.5);
                self.mem.set_f32(center_xyz, self.mem.f32(center_xyz) + (side_xy[X] * normal_add));
                self.mem.set_f32(center_xyz + 4, self.mem.f32(center_xyz + 4) + (side_xy[Y] * normal_add));
                self.map.map_room_door_spin =
                    (f64::atan2(side_xy[Y] as f64, side_xy[X] as f64) * 10430.37835047) as i32 as i16 as u16 + 32768;
                return true;
            }
            self.mem.set_f32(center_xyz, self.mem.f32(center_xyz) + vertex_xyz[X]);
            self.mem.set_f32(center_xyz + 4, self.mem.f32(center_xyz + 4) + vertex_xyz[Y]);
            self.mem.set_f32(center_xyz + 8, self.mem.f32(center_xyz + 8) + vertex_xyz[Z]);
            self.mem.set_f32(center_xyz, self.mem.f32(center_xyz) * 0.5);
            self.mem.set_f32(center_xyz + 4, self.mem.f32(center_xyz + 4) * 0.5);
            self.mem.set_f32(center_xyz + 8, self.mem.f32(center_xyz + 8) * 0.5);
            return true;
        }
        self.mem.set_f32(center_xyz, x);
        self.mem.set_f32(center_xyz + 4, y);
        self.mem.set_f32(center_xyz + 8, z);
        false
    }

    /// This function returns the best wall for sticking a door in for a given SRF file and
    /// a direction out of the room...  Walls_to_not_use is a list of 5 walls that already
    /// have doors in 'em...   Returns 255 if there weren't any good walls...  vector_xy should
    /// be of unit length...
    pub fn room_find_best_wall(
        &self,
        data: Ptr,
        allow_bottom_doors: bool,
        rotation: u16,
        vector_xy: Ptr,
        walls_to_not_use: Ptr,
    ) -> u8 {
        // Generate the rotation information...
        let angle = rotation as f32 * (2.0 * PI / 65536.0);
        let sine = sin(angle);
        let cosine = cos(angle);
        let x: f32 = 0.0;
        let y: f32 = 0.0;
        let z: f32 = 0.0;

        // Start to read the SRF file...
        let mut vertex_data = data + self.sdf_read_unsigned_int(data + SRF_VERTEX_OFFSET);
        vertex_data += 2;
        let mut exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
        let num_exterior_wall = self.sdf_read_unsigned_short(exterior_wall_data);
        exterior_wall_data += 2;
        let mut read = exterior_wall_data;

        // Go through each wall segment...
        let mut best_wall: u16 = 255;
        let mut best_dot: f32 = 0.707;
        let mut vertex = self.sdf_read_unsigned_short(read + 3 * num_exterior_wall as u32 - 3);
        let mut temp_xyz: [f32; 3] = [0.0; 3];
        let mut vertex_xyz: [f32; 3] = [0.0; 3];
        let mut last_vertex_xyz: [f32; 3] = [0.0; 3];
        let mut wall_xy: [f32; 2] = [0.0; 2];
        let mut side_xy: [f32; 2] = [0.0; 2];
        for i in 0..num_exterior_wall {
            let last_vertex = vertex;
            vertex = self.sdf_read_unsigned_short(read);
            read += 2;
            let door_flags = self.mem[read];
            read += 1;

            if door_flags & 15 >= ROOM_WALL_FLAG_LOW_DOOR {
                // Flagged as possible door...  Make sure it's not in our do-not-use list...
                let mut keep_going = true;
                for j in 0..5u16 {
                    if i == self.mem[walls_to_not_use + j as u32] as u16 {
                        keep_going = false;
                    }
                }
                if keep_going {
                    // Check the dot product, of the wall side normal & the supplied vector to
                    // see if this is the best wall...
                    {
                        temp_xyz[X] = self.sdf_read_unsigned_short(vertex_data + last_vertex as u32 * 6) as i16 as f32
                            * ONE_OVER_256;
                        temp_xyz[Y] = self.sdf_read_unsigned_short(vertex_data + last_vertex as u32 * 6 + 2) as i16
                            as f32
                            * ONE_OVER_256;
                        temp_xyz[Z] = self.sdf_read_unsigned_short(vertex_data + last_vertex as u32 * 6 + 4) as i16
                            as f32
                            * ONE_OVER_256;
                        vertex_xyz[X] = cosine * temp_xyz[X] - sine * temp_xyz[Y] + x;
                        vertex_xyz[Y] = sine * temp_xyz[X] + cosine * temp_xyz[Y] + y;
                        vertex_xyz[Z] = temp_xyz[Z] + z;
                    }
                    last_vertex_xyz[X] = vertex_xyz[X];
                    last_vertex_xyz[Y] = vertex_xyz[Y];
                    last_vertex_xyz[Z] = vertex_xyz[Z];
                    {
                        temp_xyz[X] =
                            self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6) as i16 as f32 * ONE_OVER_256;
                        temp_xyz[Y] = self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6 + 2) as i16 as f32
                            * ONE_OVER_256;
                        temp_xyz[Z] = self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6 + 4) as i16 as f32
                            * ONE_OVER_256;
                        vertex_xyz[X] = cosine * temp_xyz[X] - sine * temp_xyz[Y] + x;
                        vertex_xyz[Y] = sine * temp_xyz[X] + cosine * temp_xyz[Y] + y;
                        vertex_xyz[Z] = temp_xyz[Z] + z;
                    }
                    wall_xy[X] = vertex_xyz[X] - last_vertex_xyz[X];
                    wall_xy[Y] = vertex_xyz[Y] - last_vertex_xyz[Y];
                    side_xy[X] = wall_xy[Y];
                    side_xy[Y] = -wall_xy[X];
                    let distance = sqrt(side_xy[X] * side_xy[X] + side_xy[Y] * side_xy[Y]) + 0.000001;
                    side_xy[X] /= distance;
                    side_xy[Y] /= distance;
                    let dot = side_xy[X] * self.mem.f32(vector_xy) + side_xy[Y] * self.mem.f32(vector_xy + 4);
                    if dot > best_dot && ((vertex_xyz[Z] > -1.0 && last_vertex_xyz[Z] > -1.0) || allow_bottom_doors) {
                        best_wall = i;
                        best_dot = dot;
                    }
                }
            }
        }
        if best_wall < 255 {
            return best_wall as u8;
        }
        255
    }

    /// This function draws a compressed (.SRF) room...  Used for the minimap, and also for
    /// the room editor tool.
    pub fn room_draw_srf(&mut self, x: f32, y: f32, z: f32, data: Ptr, color_rgb: Ptr, rotation: u16, mut mode: u8) {
        let stack = self.mem.enter();
        let temp_xyz = self.mem.alloca(12); // [f32; 3]
        let vertex_xyz = self.mem.alloca(12); // [f32; 3]
        let center_xyz = self.mem.alloca(12); // [f32; 3]

        // Figger our mode stuff...
        let mut submode = mode & 15; // 0 = Normal, 1 = Crosshairs, 2 = Dual crosshairs
        let workmode = submode; // 0 = Vertex, 1 = Waypoint, 2 = Bridge, 3 = Object group
        mode &= 240;
        if mode == ROOM_MODE_GRID || mode == ROOM_MODE_OBJECT_GROUP {
            submode = 0; // Low 15 bits interpretted as workmode when we're in grid/object mode...
        }

        // Generate the rotation information...
        let mut angle = rotation as f32 * (2.0 * PI / 65536.0);
        let sine = sin(angle);
        let cosine = cos(angle);

        // Pick our color...
        self.display_color(color_rgb);

        // Start to read the SRF file...
        let mut minimap_data = data + self.sdf_read_unsigned_int(data + SRF_MINIMAP_OFFSET);
        let num_minimap_triangle = self.sdf_read_unsigned_short(minimap_data);
        minimap_data += 2;
        let mut vertex_data = data + self.sdf_read_unsigned_int(data + SRF_VERTEX_OFFSET);
        let num_vertex = self.sdf_read_unsigned_short(vertex_data);
        vertex_data += 2;
        let mut j: u16 = 0;

        // Draw the room for the minimap...
        if mode == ROOM_MODE_MINIMAP {
            // Draw the minimap geometry...
            for i in 0..num_minimap_triangle {
                display_start_fan();
                j = self.sdf_read_unsigned_short(minimap_data + i as u32 * 6);
                {
                    self.mem.set_f32(
                        temp_xyz,
                        self.sdf_read_unsigned_short(vertex_data + j as u32 * 6) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem.set_f32(
                        temp_xyz + 4,
                        self.sdf_read_unsigned_short(vertex_data + j as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem.set_f32(
                        temp_xyz + 8,
                        self.sdf_read_unsigned_short(vertex_data + j as u32 * 6 + 4) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem
                        .set_f32(vertex_xyz, cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x);
                    self.mem.set_f32(
                        vertex_xyz + 4,
                        sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                    );
                    self.mem.set_f32(vertex_xyz + 8, self.mem.f32(temp_xyz + 8) + z);
                }
                self.display_vertex(vertex_xyz);
                j = self.sdf_read_unsigned_short(minimap_data + i as u32 * 6 + 2);
                {
                    self.mem.set_f32(
                        temp_xyz,
                        self.sdf_read_unsigned_short(vertex_data + j as u32 * 6) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem.set_f32(
                        temp_xyz + 4,
                        self.sdf_read_unsigned_short(vertex_data + j as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem.set_f32(
                        temp_xyz + 8,
                        self.sdf_read_unsigned_short(vertex_data + j as u32 * 6 + 4) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem
                        .set_f32(vertex_xyz, cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x);
                    self.mem.set_f32(
                        vertex_xyz + 4,
                        sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                    );
                    self.mem.set_f32(vertex_xyz + 8, self.mem.f32(temp_xyz + 8) + z);
                }
                self.display_vertex(vertex_xyz);
                j = self.sdf_read_unsigned_short(minimap_data + i as u32 * 6 + 4);
                {
                    self.mem.set_f32(
                        temp_xyz,
                        self.sdf_read_unsigned_short(vertex_data + j as u32 * 6) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem.set_f32(
                        temp_xyz + 4,
                        self.sdf_read_unsigned_short(vertex_data + j as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem.set_f32(
                        temp_xyz + 8,
                        self.sdf_read_unsigned_short(vertex_data + j as u32 * 6 + 4) as i16 as f32 * ONE_OVER_256,
                    );
                    self.mem
                        .set_f32(vertex_xyz, cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x);
                    self.mem.set_f32(
                        vertex_xyz + 4,
                        sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                    );
                    self.mem.set_f32(vertex_xyz + 8, self.mem.f32(temp_xyz + 8) + z);
                }
                self.display_vertex(vertex_xyz);
                display_end();
            }
        }
        let mut perp_xyz: [f32; 3] = [0.0; 3];
        let mut num_object: u16;
        let mut m: u16 = 0;
        let mut best_data: Ptr = NULL;
        let mut search_data: Ptr = NULL;
        let mut new_y: f32;
        let mut new_d: f32;
        let mut new_x: f32;
        if DEVTOOL {
            let mut exterior_wall_data = data + self.sdf_read_unsigned_int(data + SRF_EXTERIOR_WALL_OFFSET);
            let num_exterior_wall = self.sdf_read_unsigned_short(exterior_wall_data);
            exterior_wall_data += 2;
            let mut tex_vertex_data = data + self.sdf_read_unsigned_int(data + SRF_TEX_VERTEX_OFFSET);
            tex_vertex_data += 2;
            let mut triangle_data = data + self.sdf_read_unsigned_int(data + SRF_TRIANGLE_OFFSET);
            let mut waypoint_data = data + self.sdf_read_unsigned_int(data + SRF_WAYPOINT_OFFSET);
            let num_waypoint = self.mem[waypoint_data];
            waypoint_data += 2;
            let mut waypoint_line_data =
                waypoint_data + num_waypoint as u32 * 4 + num_waypoint as u32 * num_waypoint as u32;
            let num_waypoint_line = self.sdf_read_unsigned_short(waypoint_line_data);
            waypoint_line_data += 2;
            let mut bridge_data = data + self.sdf_read_unsigned_int(data + SRF_BRIDGE_OFFSET);
            let num_bridge = self.mem[bridge_data] as u16;
            bridge_data += 2;
            let mut object_group_data = data + self.sdf_read_unsigned_int(data + SRF_OBJECT_GROUP_OFFSET);
            let num_group = self.sdf_read_unsigned_short(object_group_data);
            object_group_data += 2;

            // Draw the xy grid...
            if mode == ROOM_MODE_GRID {
                // Horizontal lines...
                display_texture_off();
                self.mem.set_f32(vertex_xyz + 8, 0.0);
                let mut gy: f32 = -100.0;
                while gy < 101.0 {
                    display_start_line();
                    self.mem.set_f32(vertex_xyz + 4, gy);
                    self.mem.set_f32(vertex_xyz, -100.0);
                    self.display_vertex(vertex_xyz);
                    self.mem.set_f32(vertex_xyz, 100.0);
                    self.display_vertex(vertex_xyz);
                    display_end();
                    gy += 10.0;
                }
                // Vertical lines...
                let mut gx: f32 = -100.0;
                while gx < 101.0 {
                    display_start_line();
                    self.mem.set_f32(vertex_xyz, gx);
                    self.mem.set_f32(vertex_xyz + 4, -100.0);
                    self.display_vertex(vertex_xyz);
                    self.mem.set_f32(vertex_xyz + 4, 100.0);
                    self.display_vertex(vertex_xyz);
                    display_end();
                    gx += 10.0;
                }
                display_texture_on();

                // Handle box selection of vertices...  Other stuff too...
                if self.room.plopping_bridge && self.input.mouse_down[BUTTON0] == 0 {
                    self.room_srf_add_bridge(
                        data,
                        self.mem.f32(SELECT_CENTER_XYZ),
                        self.mem.f32(SELECT_CENTER_XYZ + 4),
                        self.mem.f32(SELECT_OFFSET_XYZ),
                        self.mem.f32(SELECT_OFFSET_XYZ + 4),
                    );
                    self.room.plopping_bridge = false;
                }
                if self.render.selection_close_type == BORDER_SELECT {
                    if workmode == ROOM_WORKMODE_VERTEX {
                        for i in 0..num_vertex {
                            if !self.room_select_inlist(i) {
                                {
                                    self.mem.set_f32(
                                        temp_xyz,
                                        self.sdf_read_unsigned_short(vertex_data + i as u32 * 6) as i16 as f32
                                            * ONE_OVER_256,
                                    );
                                    self.mem.set_f32(
                                        temp_xyz + 4,
                                        self.sdf_read_unsigned_short(vertex_data + i as u32 * 6 + 2) as i16 as f32
                                            * ONE_OVER_256,
                                    );
                                    self.mem.set_f32(
                                        temp_xyz + 8,
                                        self.sdf_read_unsigned_short(vertex_data + i as u32 * 6 + 4) as i16 as f32
                                            * ONE_OVER_256,
                                    );
                                    self.mem.set_f32(
                                        vertex_xyz,
                                        cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                                    );
                                    self.mem.set_f32(
                                        vertex_xyz + 4,
                                        sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                                    );
                                    self.mem.set_f32(vertex_xyz + 8, self.mem.f32(temp_xyz + 8) + z);
                                }
                                (new_x, new_y) = self.render_get_point_xy(
                                    self.mem.f32(vertex_xyz),
                                    self.mem.f32(vertex_xyz + 4),
                                    self.mem.f32(vertex_xyz + 8),
                                );
                                if new_x > self.render.selection_box_tl[X]
                                    && new_x < self.render.selection_box_br[X]
                                    && new_y > self.render.selection_box_tl[Y]
                                    && new_y < self.render.selection_box_br[Y]
                                {
                                    self.room_select_add(i, vertex_data + i as u32 * 6, 3);
                                }
                            }
                        }
                    }
                } else if self.render.selection_close_type == BORDER_CROSS_HAIRS {
                    self.room_get_point_xyz(
                        (self.input.mouse_x - self.script.script_window_x) / self.render.script_window_w,
                        (self.input.mouse_y - self.script.script_window_y) / self.render.script_window_h,
                        SELECT_CENTER_XYZ,
                        SELECT_CENTER_XYZ + 4,
                        SELECT_CENTER_XYZ + 8,
                        100.0,
                        (self.input.key_down[SCANCODE_LCTRL] || self.input.key_down[SCANCODE_RCTRL]) as u8 != 0,
                        (self.input.key_down[SCANCODE_LSHIFT] || self.input.key_down[SCANCODE_RSHIFT]) as u8 != 0,
                    );
                } else if self.render.selection_close_type == BORDER_MOVE {
                    if self.render.select_move_on {
                        // Working on movement...  Center xyz should've been magically set by now...
                        self.room_get_point_xyz(
                            (self.input.mouse_x - self.script.script_window_x) / self.render.script_window_w,
                            (self.input.mouse_y - self.script.script_window_y) / self.render.script_window_h,
                            SELECT_OFFSET_XYZ,
                            SELECT_OFFSET_XYZ + 4,
                            SELECT_OFFSET_XYZ + 8,
                            100.0,
                            (self.input.key_down[SCANCODE_LCTRL] || self.input.key_down[SCANCODE_RCTRL]) as u8 != 0,
                            (self.input.key_down[SCANCODE_LSHIFT] || self.input.key_down[SCANCODE_RSHIFT]) as u8 != 0,
                        );
                        self.room_srf_move();
                        if self.render.selection_move == MOVE_MODE_BRIDGE_PLOP {
                            self.room.plopping_bridge = true;
                        }
                    } else {
                        // Done with movement
                        self.room_get_point_xyz(
                            (self.input.mouse_x - self.script.script_window_x) / self.render.script_window_w,
                            (self.input.mouse_y - self.script.script_window_y) / self.render.script_window_h,
                            SELECT_CENTER_XYZ,
                            SELECT_CENTER_XYZ + 4,
                            SELECT_CENTER_XYZ + 8,
                            100.0,
                            (self.input.key_down[SCANCODE_LCTRL] || self.input.key_down[SCANCODE_RCTRL]) as u8 != 0,
                            (self.input.key_down[SCANCODE_LSHIFT] || self.input.key_down[SCANCODE_RSHIFT]) as u8 != 0,
                        );
                        self.mem.set_f32(SELECT_CENTER_XYZ + 8, 0.0);
                        self.mem.set_f32(SELECT_OFFSET_XYZ, self.mem.f32(SELECT_CENTER_XYZ));
                        self.mem.set_f32(SELECT_OFFSET_XYZ + 4, self.mem.f32(SELECT_CENTER_XYZ + 4));
                        self.mem.set_f32(SELECT_OFFSET_XYZ + 8, self.mem.f32(SELECT_CENTER_XYZ + 8));
                        self.room_select_update_xyz();
                    }
                } else if self.render.selection_close_type == BORDER_POINT_PICK {
                    let mut best_vertex: u16 = 65535;
                    let mut best_depth: f32 = 99999.0;
                    let mut k: u16 = 0;

                    if workmode == ROOM_WORKMODE_VERTEX {
                        // Selecting vertices
                        search_data = vertex_data; // Start of item coordinates
                        j = 6; // Size of each item
                        k = num_vertex; // Number of items to check
                        m = 3; // Number of axes for each item...  (2 or 3)
                    }
                    if workmode == ROOM_WORKMODE_WAYPOINT {
                        search_data = waypoint_data; // Start of item coordinates
                        j = 4; // Size of each item
                        k = num_waypoint as u16; // Number of items to check
                        m = 2; // Number of axes for each item...  (2 or 3)
                    }
                    if workmode == ROOM_WORKMODE_BRIDGE {
                        search_data = bridge_data; // Start of item coordinates
                        j = 4; // Size of each item
                        k = num_bridge * 2; // Number of items to check
                        m = 2; // Number of axes for each item...  (2 or 3)
                    }
                    if workmode == ROOM_WORKMODE_OBJECT {
                        search_data = object_group_data; // Start of item coordinates
                        j = 22; // Size of each item
                        k = 0; // Number of items to check
                        m = 3; // Number of axes for each item...  (2 or 3)
                        if self.room.global_room_active_group < num_group {
                            // Skip through data to get to the current group...
                            for _i in 0..self.room.global_room_active_group {
                                num_object = self.sdf_read_unsigned_short(search_data);
                                search_data += 2;
                                search_data += 22 * num_object as u32;
                            }
                            k = self.sdf_read_unsigned_short(search_data);
                            search_data += 2;
                            search_data += 16; // Skip name & other data...
                        }
                    }

                    // Look through the coordinates
                    for i in 0..k {
                        if !self.room_select_inlist(i) {
                            self.mem.set_f32(
                                temp_xyz,
                                self.sdf_read_unsigned_short(search_data) as i16 as f32 * ONE_OVER_256,
                            );
                            self.mem.set_f32(
                                temp_xyz + 4,
                                self.sdf_read_unsigned_short(search_data + 2) as i16 as f32 * ONE_OVER_256,
                            );
                            self.mem.set_f32(temp_xyz + 8, 0.0);
                            if m == 3 {
                                self.mem.set_f32(
                                    temp_xyz + 8,
                                    self.sdf_read_unsigned_short(search_data + 4) as i16 as f32 * ONE_OVER_256,
                                );
                            }
                            (new_x, new_y, new_d) = self.render_get_point_xyd(
                                self.mem.f32(temp_xyz),
                                self.mem.f32(temp_xyz + 4),
                                self.mem.f32(temp_xyz + 8),
                            );
                            new_x -= self.input.mouse_x;
                            new_y -= self.input.mouse_y;
                            new_x = sqrt(new_x * new_x + new_y * new_y);
                            if new_x < 5.0 && new_d < best_depth {
                                best_depth = new_d;
                                best_vertex = i;
                                best_data = search_data;
                            }
                        }
                        search_data += j as u32;
                    }
                    if best_vertex != 65535 {
                        self.room_select_add(best_vertex, best_data, m as u8);
                    }
                } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_ALL {
                    if workmode == ROOM_WORKMODE_VERTEX {
                        for i in 0..num_vertex {
                            if !self.room_select_inlist(i) {
                                self.room_select_add(i, vertex_data + i as u32 * 6, 3);
                            }
                        }
                    }
                    self.render.selection_close_type = 0;
                } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_INVERT {
                    if workmode == ROOM_WORKMODE_VERTEX {
                        for i in 0..num_vertex {
                            if !self.room_select_inlist(i) {
                                self.room_select_add(i, vertex_data + i as u32 * 6, 3);
                            } else {
                                // Items with a NULL data get removed later
                                self.mem.set_u32(ROOM_SELECT_DATA + self.room.room_select_index as u32 * 4, NULL);
                            }
                        }
                        let mut i: u16 = 0;
                        while i < self.room.room_select_num {
                            if self.mem.u32(ROOM_SELECT_DATA + i as u32 * 4) == NULL {
                                self.room_select_remove(i);
                                i -= 1;
                            }
                            i += 1;
                        }
                    }
                    self.render.selection_close_type = 0;
                } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_CONNECTED {
                    if workmode == ROOM_WORKMODE_VERTEX {
                        // Flag all of our original vertices
                        for i in 0..self.room.room_select_num {
                            self.room.room_select_flag[i as usize] = 1;
                        }
                        // Go through each triangle, looking for vertices that are selected...
                        search_data = triangle_data;
                        for _j in 0..MAX_ROOM_TEXTURE {
                            let num_triangle = self.sdf_read_unsigned_short(search_data);
                            search_data += 2;
                            for _k in 0..num_triangle {
                                let mut found_connection = false;
                                for _m in 0..3u16 {
                                    let vertex = self.sdf_read_unsigned_short(search_data);
                                    search_data += 4;
                                    if self.room_select_inlist(vertex)
                                        && self.room.room_select_flag[self.room.room_select_index as usize] != 0
                                    {
                                        found_connection = true;
                                    }
                                }
                                if found_connection {
                                    search_data -= 12;
                                    for _m in 0..3u16 {
                                        let vertex = self.sdf_read_unsigned_short(search_data);
                                        search_data += 4;
                                        if !self.room_select_inlist(vertex) {
                                            self.room_select_add(vertex, vertex_data + vertex as u32 * 6, 3);
                                        }
                                    }
                                }
                            }
                        }
                    }
                    self.render.selection_close_type = 0;
                }
            }
            // Draw the room vertices...
            if mode == ROOM_MODE_VERTEX {
                display_texture_off();
                for i in 0..num_vertex {
                    {
                        self.mem.set_f32(
                            temp_xyz,
                            self.sdf_read_unsigned_short(vertex_data + i as u32 * 6) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            temp_xyz + 4,
                            self.sdf_read_unsigned_short(vertex_data + i as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            temp_xyz + 8,
                            self.sdf_read_unsigned_short(vertex_data + i as u32 * 6 + 4) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            vertex_xyz,
                            cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                        );
                        self.mem.set_f32(
                            vertex_xyz + 4,
                            sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                        );
                        self.mem.set_f32(vertex_xyz + 8, self.mem.f32(temp_xyz + 8) + z);
                    }
                    let mut inlist = false;
                    if self.room_select_inlist(i)
                        && self.mem.u32(ROOM_SELECT_DATA + self.room.room_select_index as u32 * 4)
                            == vertex_data + i as u32 * 6
                    {
                        inlist = true;
                    }
                    if inlist {
                        self.display_riser_marker(
                            WHITE,
                            self.mem.f32(vertex_xyz),
                            self.mem.f32(vertex_xyz + 4),
                            self.mem.f32(vertex_xyz + 8),
                            1.0,
                        );
                    } else {
                        self.display_riser_marker(
                            color_rgb,
                            self.mem.f32(vertex_xyz),
                            self.mem.f32(vertex_xyz + 4),
                            self.mem.f32(vertex_xyz + 8),
                            1.0,
                        );
                    }
                }
                display_texture_on();
            }
            // Draw the room triangles...
            if mode == ROOM_MODE_TRIANGLE {
                display_texture_on();
                for i in 0..MAX_ROOM_TEXTURE {
                    if i == 30 {
                        display_blend_trans();
                        self.mem[COLOR_TEMP] = 0;
                        self.mem[COLOR_TEMP + 1] = 0;
                        self.mem[COLOR_TEMP + 2] = 250;
                        self.mem[COLOR_TEMP + 3] =
                            (80.0 + sin((self.engine.main_video_frame & 63) as f32 * 0.0490859375) * 64.0) as i32 as u8;
                        self.display_color_alpha(COLOR_TEMP);
                        display_zbuffer_write_off();
                    }
                    display_pick_texture(self.room.room_editor_texture[i as usize]);
                    let num_triangle = self.sdf_read_unsigned_short(triangle_data);
                    triangle_data += 2;
                    for _j in 0..num_triangle {
                        display_start_fan();
                        for _k in 0..3u16 {
                            let vertex = self.sdf_read_unsigned_short(triangle_data);
                            triangle_data += 2;
                            let tex_vertex = self.sdf_read_unsigned_short(triangle_data);
                            triangle_data += 2;
                            {
                                self.mem.set_f32(
                                    vertex_xyz,
                                    self.sdf_read_unsigned_short(tex_vertex_data + tex_vertex as u32 * 4) as i16 as f32
                                        * ONE_OVER_256,
                                );
                                self.mem.set_f32(
                                    vertex_xyz + 4,
                                    self.sdf_read_unsigned_short(tex_vertex_data + tex_vertex as u32 * 4 + 2) as i16
                                        as f32
                                        * ONE_OVER_256,
                                );
                                self.mem.set_f32(vertex_xyz + 8, 0.0);
                            }
                            self.display_texpos(vertex_xyz);
                            {
                                self.mem.set_f32(
                                    temp_xyz,
                                    self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6) as i16 as f32
                                        * ONE_OVER_256,
                                );
                                self.mem.set_f32(
                                    temp_xyz + 4,
                                    self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6 + 2) as i16 as f32
                                        * ONE_OVER_256,
                                );
                                self.mem.set_f32(
                                    temp_xyz + 8,
                                    self.sdf_read_unsigned_short(vertex_data + vertex as u32 * 6 + 4) as i16 as f32
                                        * ONE_OVER_256,
                                );
                                self.mem.set_f32(
                                    vertex_xyz,
                                    cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                                );
                                self.mem.set_f32(
                                    vertex_xyz + 4,
                                    sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                                );
                                self.mem.set_f32(vertex_xyz + 8, self.mem.f32(temp_xyz + 8) + z);
                            }
                            self.display_vertex(vertex_xyz);
                        }
                        display_end();
                    }
                }
                display_blend_off();
                self.display_color(color_rgb);
                display_zbuffer_write_on();
            }
            // Draw the room exterior wall chain...
            if mode == ROOM_MODE_EXTERIOR_WALL && num_exterior_wall != 0 {
                display_zbuffer_off();
                display_texture_off();
                j = 0;
                for i in 0..num_exterior_wall + 1 {
                    let k = j; // Last vertex
                    j = self.sdf_read_unsigned_short(exterior_wall_data + 3 * (i % num_exterior_wall) as u32); // Current vertex
                    let flags = self.mem[exterior_wall_data + 3 * (i % num_exterior_wall) as u32 + 2]; // Flags for current vertex

                    if i > 0 {
                        // Draw the wall line...
                        self.display_color(color_rgb);
                        display_start_line();
                        {
                            self.mem.set_f32(
                                temp_xyz,
                                self.sdf_read_unsigned_short(vertex_data + k as u32 * 6) as i16 as f32 * ONE_OVER_256,
                            );
                            self.mem.set_f32(
                                temp_xyz + 4,
                                self.sdf_read_unsigned_short(vertex_data + k as u32 * 6 + 2) as i16 as f32
                                    * ONE_OVER_256,
                            );
                            self.mem.set_f32(
                                temp_xyz + 8,
                                self.sdf_read_unsigned_short(vertex_data + k as u32 * 6 + 4) as i16 as f32
                                    * ONE_OVER_256,
                            );
                            self.mem.set_f32(
                                vertex_xyz,
                                cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                            );
                            self.mem.set_f32(
                                vertex_xyz + 4,
                                sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                            );
                            self.mem.set_f32(vertex_xyz + 8, self.mem.f32(temp_xyz + 8) + z);
                        }
                        self.display_vertex(vertex_xyz);
                        {
                            self.mem.set_f32(
                                temp_xyz,
                                self.sdf_read_unsigned_short(vertex_data + j as u32 * 6) as i16 as f32 * ONE_OVER_256,
                            );
                            self.mem.set_f32(
                                temp_xyz + 4,
                                self.sdf_read_unsigned_short(vertex_data + j as u32 * 6 + 2) as i16 as f32
                                    * ONE_OVER_256,
                            );
                            self.mem.set_f32(
                                temp_xyz + 8,
                                self.sdf_read_unsigned_short(vertex_data + j as u32 * 6 + 4) as i16 as f32
                                    * ONE_OVER_256,
                            );
                            self.mem.set_f32(
                                vertex_xyz,
                                cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                            );
                            self.mem.set_f32(
                                vertex_xyz + 4,
                                sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                            );
                            self.mem.set_f32(vertex_xyz + 8, self.mem.f32(temp_xyz + 8) + z);
                        }
                        self.display_vertex(vertex_xyz);
                        display_end();

                        // Check the low 4 bits of flags for the door type...
                        if flags & 15 != ROOM_WALL_FLAG_LOW_NORMAL_WALL {
                            // We've got a door (or a slanted wall), so draw it as a color'd line perpendicular to wall line...
                            if flags & 15 == ROOM_WALL_FLAG_LOW_NO_TRIM_WALL {
                                self.display_color(BRONZE);
                            }
                            if flags & 15 == ROOM_WALL_FLAG_LOW_NO_WALL {
                                self.display_color(BLACK);
                            }
                            if flags & 15 == ROOM_WALL_FLAG_LOW_DOOR {
                                self.display_color(WHITE);
                            }
                            if flags & 15 == ROOM_WALL_FLAG_LOW_SHUTTER {
                                self.display_color(GREEN);
                            }
                            if flags & 15 == ROOM_WALL_FLAG_LOW_PASSAGE {
                                self.display_color(MAGENTA);
                            }
                            if flags & 15 == ROOM_WALL_FLAG_LOW_BOSS_DOOR {
                                self.display_color(CYAN);
                            }
                            if flags & 15 == ROOM_WALL_FLAG_LOW_CRACKED_DOOR {
                                self.display_color(YELLOW);
                            }
                            if flags & 15 == ROOM_WALL_FLAG_LOW_SECRET_DOOR {
                                self.display_color(LIGHT_GREEN);
                            }

                            {
                                self.mem.set_f32(
                                    temp_xyz,
                                    self.sdf_read_unsigned_short(vertex_data + k as u32 * 6) as i16 as f32
                                        * ONE_OVER_256,
                                );
                                self.mem.set_f32(
                                    temp_xyz + 4,
                                    self.sdf_read_unsigned_short(vertex_data + k as u32 * 6 + 2) as i16 as f32
                                        * ONE_OVER_256,
                                );
                                self.mem.set_f32(
                                    temp_xyz + 8,
                                    self.sdf_read_unsigned_short(vertex_data + k as u32 * 6 + 4) as i16 as f32
                                        * ONE_OVER_256,
                                );
                                self.mem.set_f32(
                                    vertex_xyz,
                                    cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                                );
                                self.mem.set_f32(
                                    vertex_xyz + 4,
                                    sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                                );
                                self.mem.set_f32(vertex_xyz + 8, self.mem.f32(temp_xyz + 8) + z);
                            }
                            self.mem.set_f32(center_xyz, self.mem.f32(vertex_xyz));
                            self.mem.set_f32(center_xyz + 4, self.mem.f32(vertex_xyz + 4));
                            self.mem.set_f32(center_xyz + 8, self.mem.f32(vertex_xyz + 8));
                            {
                                self.mem.set_f32(
                                    temp_xyz,
                                    self.sdf_read_unsigned_short(vertex_data + j as u32 * 6) as i16 as f32
                                        * ONE_OVER_256,
                                );
                                self.mem.set_f32(
                                    temp_xyz + 4,
                                    self.sdf_read_unsigned_short(vertex_data + j as u32 * 6 + 2) as i16 as f32
                                        * ONE_OVER_256,
                                );
                                self.mem.set_f32(
                                    temp_xyz + 8,
                                    self.sdf_read_unsigned_short(vertex_data + j as u32 * 6 + 4) as i16 as f32
                                        * ONE_OVER_256,
                                );
                                self.mem.set_f32(
                                    vertex_xyz,
                                    cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                                );
                                self.mem.set_f32(
                                    vertex_xyz + 4,
                                    sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                                );
                                self.mem.set_f32(vertex_xyz + 8, self.mem.f32(temp_xyz + 8) + z);
                            }
                            perp_xyz[X] = -(self.mem.f32(vertex_xyz + 4) - self.mem.f32(center_xyz + 4));
                            perp_xyz[Y] = self.mem.f32(vertex_xyz) - self.mem.f32(center_xyz);
                            new_d = sqrt(perp_xyz[X] * perp_xyz[X] + perp_xyz[Y] * perp_xyz[Y]) + 0.0000001;
                            perp_xyz[X] /= new_d;
                            perp_xyz[Y] /= new_d;
                            self.mem.set_f32(center_xyz, (self.mem.f32(center_xyz) + self.mem.f32(vertex_xyz)) * 0.5);
                            self.mem.set_f32(
                                center_xyz + 4,
                                (self.mem.f32(center_xyz + 4) + self.mem.f32(vertex_xyz + 4)) * 0.5,
                            );
                            self.mem.set_f32(
                                center_xyz + 8,
                                (self.mem.f32(center_xyz + 8) + self.mem.f32(vertex_xyz + 8)) * 0.5,
                            );
                            self.mem.set_f32(vertex_xyz, self.mem.f32(center_xyz) + perp_xyz[X]);
                            self.mem.set_f32(vertex_xyz + 4, self.mem.f32(center_xyz + 4) + perp_xyz[Y]);
                            self.mem.set_f32(vertex_xyz + 8, self.mem.f32(center_xyz + 8));
                            self.mem.set_f32(center_xyz, self.mem.f32(center_xyz) - perp_xyz[X]);
                            self.mem.set_f32(center_xyz + 4, self.mem.f32(center_xyz + 4) - perp_xyz[Y]);
                            display_start_line();
                            self.display_vertex(center_xyz);
                            self.display_vertex(vertex_xyz);
                            display_end();
                        }
                    }
                }
                display_texture_on();
                display_zbuffer_on();
            }
            // Draw the room waypoints...
            if mode == ROOM_MODE_WAYPOINT {
                display_zbuffer_off();
                display_texture_off();
                for i in 0..num_waypoint as u16 {
                    {
                        self.mem.set_f32(
                            temp_xyz,
                            self.sdf_read_unsigned_short(waypoint_data + i as u32 * 4) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            temp_xyz + 4,
                            self.sdf_read_unsigned_short(waypoint_data + i as u32 * 4 + 2) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            vertex_xyz,
                            cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                        );
                        self.mem.set_f32(
                            vertex_xyz + 4,
                            sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                        );
                        self.mem.set_f32(vertex_xyz + 8, 0.0);
                    }
                    let mut inlist = false;
                    if self.room_select_inlist(i)
                        && self.mem.u32(ROOM_SELECT_DATA + self.room.room_select_index as u32 * 4)
                            == waypoint_data + i as u32 * 4
                    {
                        inlist = true;
                    }
                    if inlist {
                        self.display_solid_marker(
                            WHITE,
                            self.mem.f32(vertex_xyz),
                            self.mem.f32(vertex_xyz + 4),
                            self.mem.f32(vertex_xyz + 8),
                            1.0,
                        );
                    } else {
                        self.display_solid_marker(
                            color_rgb,
                            self.mem.f32(vertex_xyz),
                            self.mem.f32(vertex_xyz + 4),
                            self.mem.f32(vertex_xyz + 8),
                            1.0,
                        );
                    }
                }
                self.display_color(color_rgb);
                for i in 0..num_waypoint_line {
                    display_start_line();
                    j = self.mem[waypoint_line_data + i as u32 * 2] as u16;
                    let k = self.mem[waypoint_line_data + i as u32 * 2 + 1] as u16;
                    {
                        self.mem.set_f32(
                            temp_xyz,
                            self.sdf_read_unsigned_short(waypoint_data + j as u32 * 4) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            temp_xyz + 4,
                            self.sdf_read_unsigned_short(waypoint_data + j as u32 * 4 + 2) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            vertex_xyz,
                            cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                        );
                        self.mem.set_f32(
                            vertex_xyz + 4,
                            sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                        );
                        self.mem.set_f32(vertex_xyz + 8, 0.0);
                    }
                    self.display_vertex(vertex_xyz);
                    {
                        self.mem.set_f32(
                            temp_xyz,
                            self.sdf_read_unsigned_short(waypoint_data + k as u32 * 4) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            temp_xyz + 4,
                            self.sdf_read_unsigned_short(waypoint_data + k as u32 * 4 + 2) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            vertex_xyz,
                            cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                        );
                        self.mem.set_f32(
                            vertex_xyz + 4,
                            sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                        );
                        self.mem.set_f32(vertex_xyz + 8, 0.0);
                    }
                    self.display_vertex(vertex_xyz);
                    display_end();
                }
                display_texture_on();
                display_zbuffer_on();
            }
            // Draw all of the room bridges...
            if mode == ROOM_MODE_BRIDGE {
                display_zbuffer_off();
                display_texture_off();
                for i in 0..num_bridge {
                    display_start_line();
                    {
                        self.mem.set_f32(
                            temp_xyz,
                            self.sdf_read_unsigned_short(bridge_data + i as u32 * 8) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            temp_xyz + 4,
                            self.sdf_read_unsigned_short(bridge_data + i as u32 * 8 + 2) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            vertex_xyz,
                            cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                        );
                        self.mem.set_f32(
                            vertex_xyz + 4,
                            sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                        );
                        self.mem.set_f32(vertex_xyz + 8, 0.0);
                    }
                    self.display_vertex(vertex_xyz);
                    {
                        self.mem.set_f32(
                            temp_xyz,
                            self.sdf_read_unsigned_short(bridge_data + i as u32 * 8 + 4) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            temp_xyz + 4,
                            self.sdf_read_unsigned_short(bridge_data + i as u32 * 8 + 4 + 2) as i16 as f32
                                * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            vertex_xyz,
                            cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                        );
                        self.mem.set_f32(
                            vertex_xyz + 4,
                            sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                        );
                        self.mem.set_f32(vertex_xyz + 8, 0.0);
                    }
                    self.display_vertex(vertex_xyz);
                    display_end();

                    {
                        self.mem.set_f32(
                            temp_xyz,
                            self.sdf_read_unsigned_short(bridge_data + i as u32 * 8) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            temp_xyz + 4,
                            self.sdf_read_unsigned_short(bridge_data + i as u32 * 8 + 2) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            vertex_xyz,
                            cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                        );
                        self.mem.set_f32(
                            vertex_xyz + 4,
                            sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                        );
                        self.mem.set_f32(vertex_xyz + 8, 0.0);
                    }
                    let mut inlist = false;
                    if self.room_select_inlist(i * 2)
                        && self.mem.u32(ROOM_SELECT_DATA + self.room.room_select_index as u32 * 4)
                            == bridge_data + i as u32 * 8
                    {
                        inlist = true;
                    }
                    if inlist {
                        self.display_solid_marker(
                            WHITE,
                            self.mem.f32(vertex_xyz),
                            self.mem.f32(vertex_xyz + 4),
                            self.mem.f32(vertex_xyz + 8),
                            1.0,
                        );
                    } else {
                        self.display_solid_marker(
                            color_rgb,
                            self.mem.f32(vertex_xyz),
                            self.mem.f32(vertex_xyz + 4),
                            self.mem.f32(vertex_xyz + 8),
                            1.0,
                        );
                    }
                    {
                        self.mem.set_f32(
                            temp_xyz,
                            self.sdf_read_unsigned_short(bridge_data + i as u32 * 8 + 4) as i16 as f32 * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            temp_xyz + 4,
                            self.sdf_read_unsigned_short(bridge_data + i as u32 * 8 + 4 + 2) as i16 as f32
                                * ONE_OVER_256,
                        );
                        self.mem.set_f32(
                            vertex_xyz,
                            cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                        );
                        self.mem.set_f32(
                            vertex_xyz + 4,
                            sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                        );
                        self.mem.set_f32(vertex_xyz + 8, 0.0);
                    }
                    inlist = false;
                    if self.room_select_inlist(i * 2 + 1)
                        && self.mem.u32(ROOM_SELECT_DATA + self.room.room_select_index as u32 * 4)
                            == bridge_data + i as u32 * 8 + 4
                    {
                        inlist = true;
                    }
                    if inlist {
                        self.display_solid_marker(
                            WHITE,
                            self.mem.f32(vertex_xyz),
                            self.mem.f32(vertex_xyz + 4),
                            self.mem.f32(vertex_xyz + 8),
                            1.0,
                        );
                    } else {
                        self.display_solid_marker(
                            color_rgb,
                            self.mem.f32(vertex_xyz),
                            self.mem.f32(vertex_xyz + 4),
                            self.mem.f32(vertex_xyz + 8),
                            1.0,
                        );
                    }
                }
                display_texture_on();
                display_zbuffer_on();
            }
            if mode == ROOM_MODE_OBJECT_GROUP {
                // Clear out the mouse text...
                if workmode == ROOM_WORKMODE_OBJECT {
                    self.mem[MOUSE_TEXT] = 0;
                }

                // Is our current group valid?
                if self.room.global_room_active_group < num_group {
                    // Skip through data to get to the current group...
                    for _i in 0..self.room.global_room_active_group {
                        num_object = self.sdf_read_unsigned_short(object_group_data);
                        object_group_data += 2;
                        object_group_data += 22 * num_object as u32;
                    }

                    // Now draw all the objects in the current group...
                    display_zbuffer_off();
                    display_texture_off();
                    num_object = self.sdf_read_unsigned_short(object_group_data);
                    object_group_data += 2;
                    for i in 0..num_object {
                        {
                            self.mem.set_f32(
                                temp_xyz,
                                self.sdf_read_unsigned_short(object_group_data + 16) as i16 as f32 * ONE_OVER_256,
                            );
                            self.mem.set_f32(
                                temp_xyz + 4,
                                self.sdf_read_unsigned_short(object_group_data + 18) as i16 as f32 * ONE_OVER_256,
                            );
                            self.mem.set_f32(
                                temp_xyz + 8,
                                self.sdf_read_unsigned_short(object_group_data + 20) as i16 as f32 * ONE_OVER_256,
                            );
                            self.mem.set_f32(
                                vertex_xyz,
                                cosine * self.mem.f32(temp_xyz) - sine * self.mem.f32(temp_xyz + 4) + x,
                            );
                            self.mem.set_f32(
                                vertex_xyz + 4,
                                sine * self.mem.f32(temp_xyz) + cosine * self.mem.f32(temp_xyz + 4) + y,
                            );
                            self.mem.set_f32(vertex_xyz + 8, self.mem.f32(temp_xyz + 8) + z);
                        }
                        let team = self.mem[object_group_data + 14];
                        if team == TEAM_NEUTRAL {
                            self.mem[COLOR_TEMP] = 150;
                            self.mem[COLOR_TEMP + 1] = 150;
                            self.mem[COLOR_TEMP + 2] = 150;
                        }
                        if team == TEAM_MONSTER {
                            self.mem[COLOR_TEMP] = 255;
                            self.mem[COLOR_TEMP + 1] = 255;
                            self.mem[COLOR_TEMP + 2] = 0;
                        }
                        if team == TEAM_GOOD {
                            self.mem[COLOR_TEMP] = 0;
                            self.mem[COLOR_TEMP + 1] = 255;
                            self.mem[COLOR_TEMP + 2] = 0;
                        }
                        if team == TEAM_EVIL {
                            self.mem[COLOR_TEMP] = 255;
                            self.mem[COLOR_TEMP + 1] = 0;
                            self.mem[COLOR_TEMP + 2] = 0;
                        }

                        // Draw .DDD's as a different color...
                        self.mem[object_group_data + 12] = 0;
                        let length = self.mem.strlen(object_group_data) as u8;
                        if length > 4 {
                            // Is it a .DDD file?
                            if self.mem[object_group_data + (length as u32 - 1)] == b'D'
                                && self.mem[object_group_data + (length as u32 - 2)] == b'D'
                                && self.mem[object_group_data + (length as u32 - 3)] == b'D'
                                && self.mem[object_group_data + (length as u32 - 4)] == b'.'
                            {
                                {
                                    self.mem[COLOR_TEMP] = 255;
                                    self.mem[COLOR_TEMP + 1] = 255;
                                    self.mem[COLOR_TEMP + 2] = 255;
                                }
                            }
                        }

                        let mut size: f32 = 1.0;
                        if workmode == ROOM_WORKMODE_OBJECT {
                            if self.room_select_inlist(i)
                                && self.mem.u32(ROOM_SELECT_DATA + self.room.room_select_index as u32 * 4)
                                    == object_group_data + 16
                            {
                                self.mem[COLOR_TEMP] = 255;
                                self.mem[COLOR_TEMP + 1] = 255;
                                self.mem[COLOR_TEMP + 2] = 255;
                                self.mem.copy(MOUSE_TEXT, object_group_data, 13);
                                self.mem[MOUSE_TEXT + 12] = 0;

                                self.room.global_room_active_object = i;
                                self.room.global_room_active_object_data = object_group_data;
                            }
                            if i == self.room.global_room_active_object
                                && object_group_data == self.room.global_room_active_object_data
                            {
                                size = 2.0;
                            }
                        }
                        self.display_solid_marker(
                            COLOR_TEMP,
                            self.mem.f32(vertex_xyz),
                            self.mem.f32(vertex_xyz + 4),
                            self.mem.f32(vertex_xyz + 8),
                            size,
                        );

                        // Riser line
                        display_start_line();
                        self.display_vertex(vertex_xyz);
                        self.mem.set_f32(temp_xyz, self.mem.f32(vertex_xyz));
                        self.mem.set_f32(temp_xyz + 4, self.mem.f32(vertex_xyz + 4));
                        self.mem.set_f32(temp_xyz + 8, 0.0);
                        self.display_vertex(temp_xyz);
                        display_end();

                        // Facing line
                        display_start_line();
                        self.display_vertex(vertex_xyz);
                        angle =
                            (rotation + ((self.mem[object_group_data + 15] as u16) << 8)) as f32 * (2.0 * PI / 65536.0);
                        self.mem.set_f32(temp_xyz, -(sin(angle) * 5.0) + self.mem.f32(vertex_xyz));
                        self.mem.set_f32(temp_xyz + 4, cos(angle) * 5.0 + self.mem.f32(vertex_xyz + 4));
                        self.mem.set_f32(temp_xyz + 8, self.mem.f32(vertex_xyz + 8));
                        self.display_vertex(temp_xyz);
                        display_end();
                        object_group_data += 22;
                    }
                    display_texture_on();
                    display_zbuffer_on();
                }
            }
            // Do all of the submodes...
            // Submode 1 for selection crosshairs...
            if submode == 1 {
                display_zbuffer_off();
                display_texture_off();
                self.display_crosshairs(
                    WHITE,
                    self.mem.f32(SELECT_CENTER_XYZ),
                    self.mem.f32(SELECT_CENTER_XYZ + 4),
                    100.00,
                );
                self.display_riser_marker(
                    WHITE,
                    self.mem.f32(SELECT_CENTER_XYZ),
                    self.mem.f32(SELECT_CENTER_XYZ + 4),
                    self.mem.f32(SELECT_CENTER_XYZ + 8),
                    2.0,
                );
                display_texture_on();
                display_zbuffer_on();
            }
            // Submode 2 for selection & offset crosshairs
            if submode == 2 {
                display_zbuffer_off();
                display_texture_off();

                self.display_crosshairs(
                    RED,
                    self.mem.f32(SELECT_CENTER_XYZ),
                    self.mem.f32(SELECT_CENTER_XYZ + 4),
                    100.00,
                );
                self.display_riser_marker(
                    RED,
                    self.mem.f32(SELECT_CENTER_XYZ),
                    self.mem.f32(SELECT_CENTER_XYZ + 4),
                    self.mem.f32(SELECT_CENTER_XYZ + 8),
                    2.0,
                );

                self.display_crosshairs(
                    WHITE,
                    self.mem.f32(SELECT_OFFSET_XYZ),
                    self.mem.f32(SELECT_OFFSET_XYZ + 4),
                    100.00,
                );
                self.display_riser_marker(
                    WHITE,
                    self.mem.f32(SELECT_OFFSET_XYZ),
                    self.mem.f32(SELECT_OFFSET_XYZ + 4),
                    self.mem.f32(SELECT_OFFSET_XYZ + 8),
                    2.0,
                );

                display_start_line();
                self.display_vertex(SELECT_CENTER_XYZ);
                self.display_vertex(SELECT_OFFSET_XYZ);
                display_end();

                display_texture_on();
                display_zbuffer_on();
            }
        }
        self.mem.leave(stack);
    }

    /// This function draws an uncompressed room...
    pub fn room_draw(&mut self, data: Ptr) {
        let stack = self.mem.enter();
        let vertex_xyz = self.mem.alloca(12); // [f32; 3]

        // Read the header...
        let mut vertex_data = data + self.mem.u32(data + SRF_VERTEX_OFFSET);
        let mut num_vertex;
        vertex_data += 2;
        let mut tex_vertex_data = data + self.mem.u32(data + SRF_TEX_VERTEX_OFFSET);
        tex_vertex_data += 2;
        let mut triangle_data = data + self.mem.u32(data + SRF_TRIANGLE_OFFSET);
        let texture_data = data + self.mem.u32(data + SRF_TEXTURE_OFFSET);

        // Setup some basic display stuff...
        display_blend_off();
        display_zbuffer_on();
        display_paperdoll_off();
        display_shade_on();
        display_texture_on();

        // Draw the triangle strips...  Last two textures are used for water...  Drawn later...
        // First pass is for non-transparent textures...
        for texture in 0..MAX_ROOM_TEXTURE as u8 - 2 {
            let num_strip = self.mem.u16(triangle_data);
            triangle_data += 2;
            if num_strip > 0 {
                let flags = self.mem[texture_data + ((texture as u32) << 3) + 4];
                if flags & ROOM_TEXTURE_FLAG_NODRAW != 0 || flags & ROOM_TEXTURE_FLAG_ALPHATRANS != 0 {
                    // Skip over this texture...
                    for _i in 0..num_strip {
                        num_vertex = self.mem.u16(triangle_data);
                        triangle_data += 2;
                        triangle_data += (num_vertex as u32) << 2;
                    }
                } else {
                    // Draw the triangle strips...
                    let hardware_texture = self.mem.u32(texture_data + ((texture as u32) << 3));
                    display_pick_texture(hardware_texture);

                    if flags & ROOM_TEXTURE_FLAG_PAPERDOLL != 0 {
                        display_paperdoll_on();
                    }
                    for _i in 0..num_strip {
                        num_vertex = self.mem.u16(triangle_data);
                        triangle_data += 2;
                        display_start_strip();
                        for _j in 0..num_vertex {
                            // Read the vertex and tex vertex
                            let vertex = self.mem.u16(triangle_data);
                            triangle_data += 2;
                            let tex_vertex = self.mem.u16(triangle_data);
                            triangle_data += 2;
                            let current_vertex_data = vertex_data + vertex as u32 * 26;
                            let current_tex_vertex_data = tex_vertex_data + tex_vertex as u32 * 22;

                            // Determine final light intensity...
                            let mut light = if flags & ROOM_TEXTURE_FLAG_SMOOTH != 0 {
                                self.mem[current_vertex_data + 25]
                            } else {
                                ((self.mem[current_vertex_data + 25] as i32
                                    * self.mem[current_tex_vertex_data + 21] as i32)
                                    >> 8) as u8
                            };
                            light = if flags & ROOM_TEXTURE_FLAG_PAPERDOLL != 0 {
                                ((light as i32 + 255) >> 1) as u8
                            } else {
                                light
                            };
                            self.mem[COLOR_TEMP] = light;
                            self.mem[COLOR_TEMP + 1] = light;
                            self.mem[COLOR_TEMP + 2] = light;
                            self.display_color(COLOR_TEMP);

                            // Add to draw list...
                            self.display_texpos(current_tex_vertex_data);
                            self.display_vertex(current_vertex_data);
                        }
                        display_end();
                    }
                    if flags & ROOM_TEXTURE_FLAG_PAPERDOLL != 0 {
                        display_paperdoll_off();
                    }
                }
            }
        }

        // Draw the triangle strips...  Last two textures are used for water...  Drawn later...
        // Second pass is for transparent textures...
        triangle_data = data + self.mem.u32(data + SRF_TRIANGLE_OFFSET);
        for texture in 0..MAX_ROOM_TEXTURE as u8 - 2 {
            let num_strip = self.mem.u16(triangle_data);
            triangle_data += 2;
            if num_strip > 0 {
                let flags = self.mem[texture_data + ((texture as u32) << 3) + 4];
                if flags & ROOM_TEXTURE_FLAG_NODRAW != 0 || flags & ROOM_TEXTURE_FLAG_ALPHATRANS == 0 {
                    // Skip over this texture...
                    for _i in 0..num_strip {
                        num_vertex = self.mem.u16(triangle_data);
                        triangle_data += 2;
                        triangle_data += (num_vertex as u32) << 2;
                    }
                } else {
                    // Draw the triangle strips...
                    let hardware_texture = self.mem.u32(texture_data + ((texture as u32) << 3));
                    display_pick_texture(hardware_texture);
                    if flags & ROOM_TEXTURE_FLAG_ALPHATRANS != 0 {
                        display_blend_trans();
                        display_zbuffer_write_off();
                    }
                    for _i in 0..num_strip {
                        num_vertex = self.mem.u16(triangle_data);
                        triangle_data += 2;
                        display_start_strip();
                        for _j in 0..num_vertex {
                            // Read the vertex and tex vertex
                            let vertex = self.mem.u16(triangle_data);
                            triangle_data += 2;
                            let tex_vertex = self.mem.u16(triangle_data);
                            triangle_data += 2;
                            let current_vertex_data = vertex_data + vertex as u32 * 26;
                            let current_tex_vertex_data = tex_vertex_data + tex_vertex as u32 * 22;

                            // Determine final light intensity...
                            let light = if flags & ROOM_TEXTURE_FLAG_SMOOTH != 0 {
                                self.mem[current_vertex_data + 25]
                            } else {
                                ((self.mem[current_vertex_data + 25] as i32
                                    * self.mem[current_tex_vertex_data + 21] as i32)
                                    >> 8) as u8
                            };
                            self.mem[COLOR_TEMP] = light;
                            self.mem[COLOR_TEMP + 1] = light;
                            self.mem[COLOR_TEMP + 2] = light;
                            self.display_color(COLOR_TEMP);

                            // Add to draw list...
                            self.display_texpos(current_tex_vertex_data);
                            self.display_vertex(current_vertex_data);
                        }
                        display_end();
                    }
                    if flags & ROOM_TEXTURE_FLAG_ALPHATRANS != 0 {
                        display_blend_off();
                        display_zbuffer_write_on();
                    }
                }
            }
        }

        // Check user flag for whether or not we should draw room outline...
        if self.display.line_mode & 2 != 0 {
            // Now draw the backfaces...
            triangle_data = data + self.mem.u32(data + SRF_TRIANGLE_OFFSET);
            let cartoon_line_size = (self.display.camera_distance + 60.0) * ROOM_LINE_SIZE;

            // Setup some basic display stuff...
            display_blend_off();
            display_shade_off();
            display_texture_off();
            display_cull_frontface();
            self.display_color(BLACK);

            // Draw the triangle strips...
            for texture in 0..MAX_ROOM_TEXTURE as u8 - 2 {
                let num_strip = self.mem.u16(triangle_data);
                triangle_data += 2;
                let flags = self.mem[texture_data + ((texture as u32) << 3) + 4];
                if flags & ROOM_TEXTURE_FLAG_NODRAW != 0 || flags & ROOM_TEXTURE_FLAG_NOLINE != 0 {
                    // Skip over the line for this texture...
                    for _i in 0..num_strip {
                        num_vertex = self.mem.u16(triangle_data);
                        triangle_data += 2;
                        triangle_data += (num_vertex as u32) << 2;
                    }
                } else {
                    // Draw the line for this texture...  Backfaces...
                    for _i in 0..num_strip {
                        num_vertex = self.mem.u16(triangle_data);
                        triangle_data += 2;
                        display_start_strip();
                        for _j in 0..num_vertex {
                            // Read the vertex
                            let vertex = self.mem.u16(triangle_data);
                            triangle_data += 4;
                            let current_vertex_data = vertex_data + vertex as u32 * 26;
                            self.mem.set_f32(
                                vertex_xyz,
                                self.mem.f32(current_vertex_data)
                                    + self.mem.f32(current_vertex_data + 12) * cartoon_line_size,
                            );
                            self.mem.set_f32(
                                vertex_xyz + 4,
                                self.mem.f32(current_vertex_data + 4)
                                    + self.mem.f32(current_vertex_data + 16) * cartoon_line_size,
                            );
                            self.mem.set_f32(
                                vertex_xyz + 8,
                                self.mem.f32(current_vertex_data + 8)
                                    + self.mem.f32(current_vertex_data + 20) * cartoon_line_size,
                            );

                            // Add to draw list...
                            self.display_vertex(vertex_xyz);
                        }
                        display_end();
                    }
                }
            }
            display_cull_on();
        }
        display_shade_off();
        self.mem.leave(stack);
    }

    /// This function searches the waypoints of an uncompress'd room (data) for the
    /// best path from the from_xy location to the to_xy location...  The next
    /// waypoint's location (or to_xy if that's better) is written into write_xy...
    /// Returns TRUE if a path was found, FALSE if not...
    pub fn room_findpath(&mut self, data: Ptr, from_xy: Ptr, to_xy: Ptr, write_xy: Ptr, character_data: Ptr) -> bool {
        let mut return_code = true;
        let mut waypoint_data = data + self.mem.u32(data + SRF_WAYPOINT_OFFSET);
        let num_waypoint = self.mem[waypoint_data];
        waypoint_data += 2;
        let mut disx: f32;
        let mut disy: f32;
        let mut distance: f32;
        if num_waypoint > 0 {
            let waypoint_xy_start = waypoint_data;
            waypoint_data += (num_waypoint as u32) << 3;

            // Find our to_waypoint...
            let mut best_distance: f32 = 9999999.0;
            let mut to_waypoint: u8 = 0;
            let mut waypoint_xy = waypoint_xy_start;
            for i in 0..num_waypoint {
                disx = self.mem.f32(waypoint_xy) - self.mem.f32(to_xy);
                disy = self.mem.f32(waypoint_xy + 4) - self.mem.f32(to_xy + 4);
                distance = disx * disx + disy * disy;
                if distance < best_distance {
                    best_distance = distance;
                    to_waypoint = i;
                }
                waypoint_xy += 8;
            }

            // Is our from spot closer to the target than our final waypoint?
            disx = self.mem.f32(to_xy) - self.mem.f32(from_xy);
            disy = self.mem.f32(to_xy + 4) - self.mem.f32(from_xy + 4);
            distance = disx * disx + disy * disy;
            if distance < best_distance {
                // Looks better just to go straight to our target...
                self.mem.set_f32(write_xy, self.mem.f32(to_xy));
                self.mem.set_f32(write_xy + 4, self.mem.f32(to_xy + 4));
            } else {
                // Find our from_waypoint...
                best_distance = 9999999.0;
                let mut from_waypoint: u8 = 0;
                waypoint_xy = waypoint_xy_start;
                for i in 0..num_waypoint {
                    disx = self.mem.f32(waypoint_xy) - self.mem.f32(from_xy);
                    disy = self.mem.f32(waypoint_xy + 4) - self.mem.f32(from_xy + 4);
                    distance = disx * disx + disy * disy;
                    if distance < best_distance {
                        best_distance = distance;
                        from_waypoint = i;
                    }
                    waypoint_xy += 8;
                }

                // Check old character data...
                if from_waypoint == self.mem[character_data + 51] && best_distance > 25.0 {
                    // nextway
                    // Hasn't gotten close enough to next waypoint yet, so retain last waypoint as our starting point...
                    from_waypoint = self.mem[character_data + 50]; // lastway
                }

                if from_waypoint == to_waypoint {
                    // Looks like we're really close...  Just go 'fer the target...
                    self.mem.set_f32(write_xy, self.mem.f32(to_xy));
                    self.mem.set_f32(write_xy + 4, self.mem.f32(to_xy + 4));
                } else {
                    // Use the look up table we computed (when the SRF file was created) to find the next waypoint,
                    // given the from and to waypoint...
                    waypoint_data += from_waypoint as u32 * num_waypoint as u32 + to_waypoint as u32;
                    to_waypoint = self.mem[waypoint_data]; // Our new waypoint...
                    if from_waypoint == to_waypoint {
                        // Hmm...  That shouldn't happen, should it?
                        // Means that we're trying to get to a waypoint on a seperate chain...
                        return_code = false;
                    }
                    waypoint_xy = waypoint_xy_start + ((to_waypoint as u32) << 1) * 4;
                    self.mem.set_f32(write_xy, self.mem.f32(waypoint_xy));
                    self.mem.set_f32(write_xy + 4, self.mem.f32(waypoint_xy + 4));

                    // Record new character data...
                    self.mem[character_data + 50] = from_waypoint;
                    self.mem[character_data + 51] = to_waypoint;
                }
            }
        } else {
            // No waypoint data...  We'll just have to give 'em the to_xy...
            self.mem.set_f32(write_xy, self.mem.f32(to_xy));
            self.mem.set_f32(write_xy + 4, self.mem.f32(to_xy + 4));
        }
        return_code
    }

    pub fn room_heightmap_height(&self, data: Ptr, fx: f32, fy: f32) -> f32 {
        self.mem.i16(
            data + self.mem.u32(data + SRF_HEIGHTMAP_OFFSET)
                + (((fy + ROOM_HEIGHTMAP_BIAS) * ROOM_HEIGHTMAP_PRECISION + (ROOM_HEIGHTMAP_SIZE >> 1) as f32) as i32
                    as i16 as u32
                    & (ROOM_HEIGHTMAP_SIZE as u32 - 1))
                    * ROOM_HEIGHTMAP_SIZE as u32
                    * 2
                + (((fx + ROOM_HEIGHTMAP_BIAS) * ROOM_HEIGHTMAP_PRECISION + (ROOM_HEIGHTMAP_SIZE >> 1) as f32) as i32
                    as i16 as u32
                    & (ROOM_HEIGHTMAP_SIZE as u32 - 1))
                    * 2,
        ) as f32
            * ROOM_HEIGHTMAP_SCALE
    }
}
