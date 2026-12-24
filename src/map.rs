// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const MAP_ROOM_FLAG_FOUND: u8 = 128;
pub const MAP_ROOM_FLAG_DUAL_LEVEL: u8 = 64;
pub const MAP_ROOM_FLAG_TOWN: u8 = 32;
pub const MAP_ROOM_FLAG_BOSS: u8 = 16;
pub const MAP_ROOM_FLAG_VIRTUE: u8 = 8;
pub const MAP_ROOM_FLAG_OUTSIDE: u8 = 4;
pub const MAX_MAP_ROOM: u16 = 4000;
pub const MAX_AUTOMAP_ROOM: u16 = 200;
pub const OVERLAP_DISTANCE: f32 = 200.0;
pub const OVERLAP_DISTANCE_SQUARED: f32 = OVERLAP_DISTANCE * OVERLAP_DISTANCE;
pub const MAX_MULTICONNECT: u16 = 64;

pub struct MapState {
    pub num_map_room: u16,
    pub num_automap_room: u16,
    pub automap_room_list: [u16; 200],
    pub map_current_room: u16,
    pub map_last_town_room: u16,
    /// For figgerin' door xyz location on room change...
    pub map_room_door_pushback: f32,
    pub num_multiconnect: u16,
    pub map_multiconnect_list: [u16; 64],
    pub map_add_srf_file: Ptr,
    pub map_add_x: f32,
    pub map_add_y: f32,
    pub map_add_rotation: u16,
    pub map_add_seed: u8,
    pub map_add_twset: u8,
    pub map_add_level: u8,
    pub map_add_flags: u8,
    pub map_add_difficulty: u8,
    pub map_add_area: u8,
    pub map_add_from_room: u16,
    pub map_add_multi_connect: u8,
    pub automap_prime_level: u8,
    /// For telling players their new spin on room change...
    pub map_room_door_spin: u16,
}

impl Default for MapState {
    fn default() -> Self {
        Self {
            num_map_room: 0,
            num_automap_room: 0,
            automap_room_list: [0; 200],
            map_current_room: 0,
            map_last_town_room: 0,
            map_room_door_pushback: 0.0,
            num_multiconnect: 0,
            map_multiconnect_list: [0; 64],
            map_add_srf_file: NULL,
            map_add_x: 0.0,
            map_add_y: 0.0,
            map_add_rotation: 0,
            map_add_seed: 0,
            map_add_twset: 0,
            map_add_level: 0,
            map_add_flags: 0,
            map_add_difficulty: 0,
            map_add_area: 0,
            map_add_from_room: 0,
            map_add_multi_connect: 0,
            automap_prime_level: 0,
            map_room_door_spin: 0,
        }
    }
}

impl Game {
    /// This function clears the map...
    pub fn map_clear(&mut self) {
        self.map.num_map_room = 0;
    }

    /// This function returns TRUE if the hallway between room_a and room_b intersects
    /// any other room on the map...
    pub fn map_doors_overlap(&mut self, room_a: u16, room_a_wall: u8, room_b: u16, room_b_wall: u8) -> bool {
        let stack = self.mem.enter();
        let room_a_xyz = self.mem.alloca(12); // [f32; 3]
        let room_a_door_xyz = self.mem.alloca(12); // [f32; 3]
        let room_b_xyz = self.mem.alloca(12); // [f32; 3]
        let room_b_door_xyz = self.mem.alloca(12); // [f32; 3]

        // Find the endpoints of the hallway...
        self.mem.set_f32(room_a_xyz, (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 4) as f32 - 32768.0) * 10.0);
        self.mem
            .set_f32(room_a_xyz + 4, (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 6) as f32 - 32768.0) * 10.0);
        self.mem.set_f32(room_a_xyz + 8, 0.0);
        let room_a_srf = self.model_slot_get_ptr(MAP_ROOM_DATA + room_a as u32 * 40);
        let room_a_rotation = self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 8);
        self.room_find_wall_center(room_a_srf, room_a_rotation, room_a_wall as u16, room_a_door_xyz, room_a_xyz, 0.0);

        self.mem.set_f32(room_b_xyz, (self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 4) as f32 - 32768.0) * 10.0);
        self.mem
            .set_f32(room_b_xyz + 4, (self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 6) as f32 - 32768.0) * 10.0);
        self.mem.set_f32(room_b_xyz + 8, 0.0);
        let room_b_srf = self.model_slot_get_ptr(MAP_ROOM_DATA + room_b as u32 * 40);
        let room_b_rotation = self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 8);
        self.room_find_wall_center(room_b_srf, room_b_rotation, room_b_wall as u16, room_b_door_xyz, room_b_xyz, 0.0);
        let mut check_vertex_xy: [[f32; 2]; 3] = [[0.0; 2]; 3];

        // Find 3 points along the line to check...
        check_vertex_xy[0][X] = self.mem.f32(room_a_door_xyz) * 0.75 + self.mem.f32(room_b_door_xyz) * 0.25;
        check_vertex_xy[0][Y] = self.mem.f32(room_a_door_xyz + 4) * 0.75 + self.mem.f32(room_b_door_xyz + 4) * 0.25;
        check_vertex_xy[1][X] = self.mem.f32(room_a_door_xyz) * 0.50 + self.mem.f32(room_b_door_xyz) * 0.50;
        check_vertex_xy[1][Y] = self.mem.f32(room_a_door_xyz + 4) * 0.50 + self.mem.f32(room_b_door_xyz + 4) * 0.50;
        check_vertex_xy[2][X] = self.mem.f32(room_a_door_xyz) * 0.25 + self.mem.f32(room_b_door_xyz) * 0.75;
        check_vertex_xy[2][Y] = self.mem.f32(room_a_door_xyz + 4) * 0.25 + self.mem.f32(room_b_door_xyz + 4) * 0.75;

        // Now check our hallway against every other room...
        let room_a_level = self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 12];
        let room_b_level = self.mem[MAP_ROOM_DATA + room_b as u32 * 40 + 12];
        let mut check_xy: [f32; 2] = [0.0; 2];
        let mut temp_xyz: [f32; 3] = [0.0; 3];
        let mut dis_xy: [f32; 2] = [0.0; 2];
        let mut vertex_xyz: [f32; 3] = [0.0; 3];
        let mut triangle_vertex_xy: [[f32; 2]; 3] = [[0.0; 2]; 3];
        let mut triangle_normal_xy: [[f32; 2]; 3] = [[0.0; 2]; 3];
        for room_c in 0..self.map.num_map_room {
            if room_c != room_a && room_c != room_b {
                let room_c_level = self.mem[MAP_ROOM_DATA + room_c as u32 * 40 + 12];
                if room_c_level == room_a_level || room_c_level == room_b_level {
                    let room_c_srf = self.model_slot_get_ptr(MAP_ROOM_DATA + room_c as u32 * 40);
                    let room_c_rotation = self.mem.u16(MAP_ROOM_DATA + room_c as u32 * 40 + 8);
                    let angle = room_c_rotation as f32 * (2.0 * PI / 65536.0);
                    let sine = sin(angle);
                    let cosine = cos(angle);
                    let x = (self.mem.u16(MAP_ROOM_DATA + room_c as u32 * 40 + 4) as f32 - 32768.0) * 10.0;
                    let y = (self.mem.u16(MAP_ROOM_DATA + room_c as u32 * 40 + 6) as f32 - 32768.0) * 10.0;
                    let z: f32 = 0.0;

                    // Read the SRF file header...
                    let mut room_c_vertex_data =
                        room_c_srf + self.sdf_read_unsigned_int(room_c_srf + SRF_VERTEX_OFFSET);
                    room_c_vertex_data += 2;
                    let mut room_c_minimap_data =
                        room_c_srf + self.sdf_read_unsigned_int(room_c_srf + SRF_MINIMAP_OFFSET);
                    let room_c_num_minimap_triangle = self.sdf_read_unsigned_short(room_c_minimap_data);
                    room_c_minimap_data += 2;

                    // Go through each of our check vertices....
                    for i in 0..3u16 {
                        check_xy[X] = check_vertex_xy[i as usize][X];
                        check_xy[Y] = check_vertex_xy[i as usize][Y];

                        // Go through each minimap triangle of room_c
                        let vertex_data = room_c_vertex_data;
                        let mut data = room_c_minimap_data;
                        for _j in 0..room_c_num_minimap_triangle {
                            // Find location of each vertex of this triangle...
                            for k in 0..3u16 {
                                let m = self.sdf_read_unsigned_short(data);
                                data += 2;
                                {
                                    temp_xyz[X] = self.sdf_read_unsigned_short(vertex_data + m as u32 * 6) as i16
                                        as f32
                                        * ONE_OVER_256;
                                    temp_xyz[Y] = self.sdf_read_unsigned_short(vertex_data + m as u32 * 6 + 2) as i16
                                        as f32
                                        * ONE_OVER_256;
                                    temp_xyz[Z] = self.sdf_read_unsigned_short(vertex_data + m as u32 * 6 + 4) as i16
                                        as f32
                                        * ONE_OVER_256;
                                    vertex_xyz[X] = cosine * temp_xyz[X] - sine * temp_xyz[Y] + x;
                                    vertex_xyz[Y] = sine * temp_xyz[X] + cosine * temp_xyz[Y] + y;
                                    vertex_xyz[Z] = temp_xyz[Z] + z;
                                }
                                triangle_vertex_xy[k as usize][X] = vertex_xyz[X];
                                triangle_vertex_xy[k as usize][Y] = vertex_xyz[Y];
                            }

                            // Now find a normal vector for each edge of this triangle...
                            for k in 0..3u16 {
                                let m = ((k as i32 + 1) % 3) as u16;
                                triangle_normal_xy[k as usize][X] =
                                    -(triangle_vertex_xy[m as usize][Y] - triangle_vertex_xy[k as usize][Y]);
                                triangle_normal_xy[k as usize][Y] =
                                    triangle_vertex_xy[m as usize][X] - triangle_vertex_xy[k as usize][X];
                            }

                            // Now check the check vertex against each edge normal...
                            let mut positive_count: u8 = 0;
                            for k in 0..3u16 {
                                dis_xy[X] = check_xy[X] - triangle_vertex_xy[k as usize][X];
                                dis_xy[Y] = check_xy[Y] - triangle_vertex_xy[k as usize][Y];
                                let dot = dis_xy[X] * triangle_normal_xy[k as usize][X]
                                    + dis_xy[Y] * triangle_normal_xy[k as usize][Y];
                                if dot > 0.0 {
                                    positive_count += 1;
                                }
                            }

                            // If all 3 dot products were positive, it means our check vertex lies within the triangle...
                            if positive_count == 3 {
                                self.mem.leave(stack);
                                return true;
                            }
                        }
                    }
                }
            }
        }
        self.mem.leave(stack);
        false
    }

    /// This function adds a door between two rooms...  Returns TRUE if it
    /// worked, or FALSE if it didn't...  May fail if rooms are too far
    /// apart, or if there are too many doors in the rooms already, or if
    /// the best walls aren't useable (walls might have doors in 'em already
    /// or walls might not be flagged for doors)...
    pub fn map_connect_rooms(&mut self, room_a: u16, room_b: u16) -> bool {
        let stack = self.mem.enter();
        let vector_xy = self.mem.alloca(8); // [f32; 2]
        let mut room_a_xy: [f32; 2] = [0.0; 2];
        let mut room_b_xy: [f32; 2] = [0.0; 2];

        if room_a < self.map.num_map_room && room_b < self.map.num_map_room {
            let mut num_door_a: u8 = 0;
            let mut num_door_b: u8 = 0;
            for i in 0..5u16 {
                if self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 14 + ((i as u32) << 1)) < self.map.num_map_room {
                    num_door_a += 1;
                }
                if self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 14 + ((i as u32) << 1)) < self.map.num_map_room {
                    num_door_b += 1;
                }
            }

            if num_door_a < 5 && num_door_b < 5 {
                // Find the best wall for each room (wall normal must be pointing in general direction of
                // other room & be flagged as doorable & be unused)...
                let room_a_srf_file = self.model_slot_get_ptr(MAP_ROOM_DATA + room_a as u32 * 40);
                room_a_xy[X] = (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 4) as f32 - 32768.0) * 10.0;
                room_a_xy[Y] = (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 6) as f32 - 32768.0) * 10.0;
                let room_a_rotation = self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 8);
                let room_b_srf_file = self.model_slot_get_ptr(MAP_ROOM_DATA + room_b as u32 * 40);
                room_b_xy[X] = (self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 4) as f32 - 32768.0) * 10.0;
                room_b_xy[Y] = (self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 6) as f32 - 32768.0) * 10.0;
                let room_b_rotation = self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 8);
                self.mem.set_f32(vector_xy, room_b_xy[X] - room_a_xy[X]);
                self.mem.set_f32(vector_xy + 4, room_b_xy[Y] - room_a_xy[Y]);
                let dis = sqrt(
                    self.mem.f32(vector_xy) * self.mem.f32(vector_xy)
                        + self.mem.f32(vector_xy + 4) * self.mem.f32(vector_xy + 4),
                ) + 0.0001;

                self.mem.set_f32(vector_xy, self.mem.f32(vector_xy) / dis);
                self.mem.set_f32(vector_xy + 4, self.mem.f32(vector_xy + 4) / dis);
                let mut allow_bottom_doors = true;
                if self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 13] & MAP_ROOM_FLAG_DUAL_LEVEL != 0 {
                    allow_bottom_doors = false;
                    if self.mem[MAP_ROOM_DATA + room_b as u32 * 40 + 12]
                        > self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 12]
                    {
                        allow_bottom_doors = true;
                    }
                }
                let room_a_wall = self.room_find_best_wall(
                    room_a_srf_file,
                    allow_bottom_doors,
                    room_a_rotation,
                    vector_xy,
                    MAP_ROOM_DATA + room_a as u32 * 40 + 24,
                );

                self.mem.set_f32(vector_xy, -self.mem.f32(vector_xy));
                self.mem.set_f32(vector_xy + 4, -self.mem.f32(vector_xy + 4));
                allow_bottom_doors = true;
                if self.mem[MAP_ROOM_DATA + room_b as u32 * 40 + 13] & MAP_ROOM_FLAG_DUAL_LEVEL != 0 {
                    allow_bottom_doors = false;
                    if self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 12]
                        > self.mem[MAP_ROOM_DATA + room_b as u32 * 40 + 12]
                    {
                        allow_bottom_doors = true;
                    }
                }
                let room_b_wall = self.room_find_best_wall(
                    room_b_srf_file,
                    allow_bottom_doors,
                    room_b_rotation,
                    vector_xy,
                    MAP_ROOM_DATA + room_b as u32 * 40 + 24,
                );
                if room_a_wall < 255 && room_b_wall < 255 {
                    // Make sure the hallway doesn't run into any other room ('cause that gets confusing)
                    // Hallways can crisscross one another, though...
                    if !self.map_doors_overlap(room_a, room_a_wall, room_b, room_b_wall) {
                        // Add the door to each door list...
                        self.mem.set_u16(MAP_ROOM_DATA + room_a as u32 * 40 + 14 + ((num_door_a as u32) << 1), room_b);
                        self.mem.set_u16(MAP_ROOM_DATA + room_b as u32 * 40 + 14 + ((num_door_b as u32) << 1), room_a);

                        // Remember which wall each door should attach to...
                        self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + (num_door_a as u32 + 24)] = room_a_wall;
                        self.mem[MAP_ROOM_DATA + room_b as u32 * 40 + (num_door_b as u32 + 24)] = room_b_wall;
                        self.mem.leave(stack);
                        return true;
                    }
                }
            }
        }
        self.mem.leave(stack);
        false
    }

    /// This function returns TRUE if any exterior wall vertex of room_a lie within any
    /// minimap triangle of room_b...
    pub fn map_rooms_overlap_elaborate(
        &self,
        room_a_srf: Ptr,
        room_a_xy: Ptr,
        room_a_rotation: u16,
        room_b_srf: Ptr,
        room_b_xy: Ptr,
        room_b_rotation: u16,
    ) -> bool {
        let mut angle = room_a_rotation as f32 * (2.0 * PI / 65536.0);
        let room_a_sine = sin(angle);
        let room_a_cosine = cos(angle);
        angle = room_b_rotation as f32 * (2.0 * PI / 65536.0);
        let room_b_sine = sin(angle);
        let room_b_cosine = cos(angle);
        let z: f32 = 0.0;

        // Read the SRF file headers...
        let mut room_a_vertex_data = room_a_srf + self.sdf_read_unsigned_int(room_a_srf + SRF_VERTEX_OFFSET);
        room_a_vertex_data += 2;
        let mut room_a_exterior_wall_data =
            room_a_srf + self.sdf_read_unsigned_int(room_a_srf + SRF_EXTERIOR_WALL_OFFSET);
        let room_a_num_exterior_wall = self.sdf_read_unsigned_short(room_a_exterior_wall_data);
        room_a_exterior_wall_data += 2;
        let mut room_b_vertex_data = room_b_srf + self.sdf_read_unsigned_int(room_b_srf + SRF_VERTEX_OFFSET);
        room_b_vertex_data += 2;
        let mut room_b_minimap_data = room_b_srf + self.sdf_read_unsigned_int(room_b_srf + SRF_MINIMAP_OFFSET);
        let room_b_num_minimap_triangle = self.sdf_read_unsigned_short(room_b_minimap_data);
        room_b_minimap_data += 2;
        let mut vertex_xyz: [f32; 3] = [0.0; 3];
        let mut check_xy: [f32; 2] = [0.0; 2];
        let mut temp_xyz: [f32; 3] = [0.0; 3];
        let mut dis_xy: [f32; 2] = [0.0; 2];
        let mut triangle_vertex_xy: [[f32; 2]; 3] = [[0.0; 2]; 3];
        let mut triangle_normal_xy: [[f32; 2]; 3] = [[0.0; 2]; 3];

        // Go through each exterior wall vertex of room_a
        for _i in 0..room_a_num_exterior_wall {
            let mut vertex_data = room_a_vertex_data;
            let mut sine = room_a_sine;
            let mut cosine = room_a_cosine;
            let mut x = self.mem.f32(room_a_xy);
            let mut y = self.mem.f32(room_a_xy + 4);
            let mut m = self.sdf_read_unsigned_short(room_a_exterior_wall_data);
            room_a_exterior_wall_data += 3;
            {
                temp_xyz[X] = self.sdf_read_unsigned_short(vertex_data + m as u32 * 6) as i16 as f32 * ONE_OVER_256;
                temp_xyz[Y] = self.sdf_read_unsigned_short(vertex_data + m as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256;
                temp_xyz[Z] = self.sdf_read_unsigned_short(vertex_data + m as u32 * 6 + 4) as i16 as f32 * ONE_OVER_256;
                vertex_xyz[X] = cosine * temp_xyz[X] - sine * temp_xyz[Y] + x;
                vertex_xyz[Y] = sine * temp_xyz[X] + cosine * temp_xyz[Y] + y;
                vertex_xyz[Z] = temp_xyz[Z] + z;
            }
            check_xy[X] = vertex_xyz[X];
            check_xy[Y] = vertex_xyz[Y];

            // Go through each minimap triangle of room_b
            vertex_data = room_b_vertex_data;
            sine = room_b_sine;
            cosine = room_b_cosine;
            x = self.mem.f32(room_b_xy);
            y = self.mem.f32(room_b_xy + 4);
            let mut data = room_b_minimap_data;
            for _j in 0..room_b_num_minimap_triangle {
                // Find location of each vertex of this triangle...
                for k in 0..3u16 {
                    m = self.sdf_read_unsigned_short(data);
                    data += 2;
                    {
                        temp_xyz[X] =
                            self.sdf_read_unsigned_short(vertex_data + m as u32 * 6) as i16 as f32 * ONE_OVER_256;
                        temp_xyz[Y] =
                            self.sdf_read_unsigned_short(vertex_data + m as u32 * 6 + 2) as i16 as f32 * ONE_OVER_256;
                        temp_xyz[Z] =
                            self.sdf_read_unsigned_short(vertex_data + m as u32 * 6 + 4) as i16 as f32 * ONE_OVER_256;
                        vertex_xyz[X] = cosine * temp_xyz[X] - sine * temp_xyz[Y] + x;
                        vertex_xyz[Y] = sine * temp_xyz[X] + cosine * temp_xyz[Y] + y;
                        vertex_xyz[Z] = temp_xyz[Z] + z;
                    }
                    triangle_vertex_xy[k as usize][X] = vertex_xyz[X];
                    triangle_vertex_xy[k as usize][Y] = vertex_xyz[Y];
                }

                // Now find a normal vector for each edge of this triangle...
                for k in 0..3u16 {
                    m = ((k as i32 + 1) % 3) as u16;
                    triangle_normal_xy[k as usize][X] =
                        -(triangle_vertex_xy[m as usize][Y] - triangle_vertex_xy[k as usize][Y]);
                    triangle_normal_xy[k as usize][Y] =
                        triangle_vertex_xy[m as usize][X] - triangle_vertex_xy[k as usize][X];
                }

                // Now check the check vertex against each edge normal...
                let mut positive_count: u8 = 0;
                for k in 0..3u16 {
                    dis_xy[X] = check_xy[X] - triangle_vertex_xy[k as usize][X];
                    dis_xy[Y] = check_xy[Y] - triangle_vertex_xy[k as usize][Y];
                    let dot =
                        dis_xy[X] * triangle_normal_xy[k as usize][X] + dis_xy[Y] * triangle_normal_xy[k as usize][Y];
                    if dot > 0.0 {
                        positive_count += 1;
                    }
                }

                // If all 3 dot products were positive, it means our check vertex lies within the triangle...
                if positive_count == 3 {
                    return true;
                }
            }
        }
        false
    }

    /// This function returns TRUE if the two rooms overlap one another...  Should only
    /// be called during a room add (before doors are assigned and such), so it's easy
    /// to remove the bad room...  Returns FALSE if the two rooms do not overlap...
    /// If they don't overlap, but are close to one another, room_b is added to the
    /// map_multiconnect_list[]...  num_multiconnect should be manually reset...
    pub fn map_rooms_overlap(&mut self, room_a: u16, room_b: u16) -> bool {
        let stack = self.mem.enter();
        let room_a_xy = self.mem.alloca(8); // [f32; 2]
        let room_b_xy = self.mem.alloca(8); // [f32; 2]

        if room_a < MAX_MAP_ROOM && room_b < MAX_MAP_ROOM {
            // Check if they're on the same level...
            let room_a_level = self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 12];
            let room_a_flags = self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 13];
            let room_b_level = self.mem[MAP_ROOM_DATA + room_b as u32 * 40 + 12];
            let room_b_flags = self.mem[MAP_ROOM_DATA + room_b as u32 * 40 + 13];
            if room_a_level == room_b_level
                || (room_a_level as i32 + 1 == room_b_level as i32 && room_a_flags & MAP_ROOM_FLAG_DUAL_LEVEL != 0)
                || (room_b_level as i32 + 1 == room_a_level as i32 && room_b_flags & MAP_ROOM_FLAG_DUAL_LEVEL != 0)
            {
                // They are...  But are they anywhere near one another?
                self.mem
                    .set_f32(room_a_xy, (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 4) as f32 - 32768.0) * 10.0);
                self.mem.set_f32(
                    room_a_xy + 4,
                    (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 6) as f32 - 32768.0) * 10.0,
                );
                self.mem
                    .set_f32(room_b_xy, (self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 4) as f32 - 32768.0) * 10.0);
                self.mem.set_f32(
                    room_b_xy + 4,
                    (self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 6) as f32 - 32768.0) * 10.0,
                );
                let x = self.mem.f32(room_a_xy) - self.mem.f32(room_b_xy);
                let y = self.mem.f32(room_a_xy + 4) - self.mem.f32(room_b_xy + 4);
                let dis = x * x + y * y;
                if dis < OVERLAP_DISTANCE_SQUARED {
                    // They are pretty close to one another...  We'll have to do an elaborate
                    // intersection test...  Check each exterior wall vertex of room against each
                    // minimap triangle of the other.
                    let room_a_srf = self.model_slot_get_ptr(MAP_ROOM_DATA + room_a as u32 * 40);
                    let room_a_rotation = self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 8);
                    let room_b_srf = self.model_slot_get_ptr(MAP_ROOM_DATA + room_b as u32 * 40);
                    let room_b_rotation = self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 8);

                    // Check once a to b...
                    if self.map_rooms_overlap_elaborate(
                        room_a_srf,
                        room_a_xy,
                        room_a_rotation,
                        room_b_srf,
                        room_b_xy,
                        room_b_rotation,
                    ) {
                        self.mem.leave(stack);
                        return true;
                    }

                    // Then check b to a...
                    if self.map_rooms_overlap_elaborate(
                        room_b_srf,
                        room_b_xy,
                        room_b_rotation,
                        room_a_srf,
                        room_a_xy,
                        room_a_rotation,
                    ) {
                        self.mem.leave(stack);
                        return true;
                    }

                    // They didn't overlap, but they were close - so let's put room_b into the
                    // multiconnect list...
                    if self.map.num_multiconnect < MAX_MULTICONNECT {
                        self.map.map_multiconnect_list[self.map.num_multiconnect as usize] = room_b;
                        self.map.num_multiconnect += 1;
                    }
                }
            }
        }
        self.mem.leave(stack);
        false
    }

    /// This function adds a room to the map...  Returns TRUE if it worked, FALSE if it didn't...
    /// Should fail if proposed room would overlap an existing room...  Should automagically
    /// connect to nearby rooms on the same level if multi_connect is TRUE...
    pub fn map_add_room(
        &mut self,
        srf_file: Ptr,
        x: f32,
        y: f32,
        rotation: u16,
        seed: u8,
        twset: u8,
        level: u8,
        flags: u8,
        difficulty: u8,
        area: u8,
        from_room: u16,
        multi_connect: u8,
    ) -> bool {
        if self.map.num_map_room < MAX_MAP_ROOM {
            self.model_slot_set_ptr(MAP_ROOM_DATA + self.map.num_map_room as u32 * 40, srf_file);
            self.mem.set_u16(MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + 4, (x * 0.1 + 32768.0) as i32 as u16);
            self.mem.set_u16(MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + 6, (y * 0.1 + 32768.0) as i32 as u16);
            self.mem.set_u16(MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + 8, rotation);
            self.mem[MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + 10] = seed;
            self.mem[MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + 11] = twset;
            self.mem[MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + 12] = level;
            self.mem[MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + 13] = flags;

            // Do our overlap test to make sure our chosen location is invalid...
            self.map.num_multiconnect = 0;
            for i in 0..self.map.num_map_room {
                if self.map_rooms_overlap(self.map.num_map_room, i) {
                    // Uh, oh...  We've picked a bad spot...  The room has only been partially
                    // added though, so it isn't important to remove it...  We can just return...
                    return false;
                }
            }

            let mut i: u16 = 14;
            while i < 29 {
                // Start as connected to room 65535 - which means not connected...
                // And start used wall list as all 255's...
                self.mem[MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + i as u32] = 255;
                i += 1;
            }
            self.mem[MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + 29] = 0; // Door open'd flags
            self.mem[MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + 30] = difficulty;
            self.mem[MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + 31] = area;
            i = 32;
            while i < 40 {
                self.mem[MAP_ROOM_DATA + self.map.num_map_room as u32 * 40 + i as u32] = 0;
                i += 1;
            }
            i = self.map.num_map_room;
            self.map.num_map_room += 1;
            let mut connected = self.map_connect_rooms(from_room, i);
            if multi_connect != 0 {
                for j in 0..self.map.num_multiconnect {
                    if self.map.map_multiconnect_list[j as usize] != from_room {
                        connected |= self.map_connect_rooms(self.map.map_multiconnect_list[j as usize], i);
                    }
                }
            }
            if !connected {
                // Uh, oh...  We weren't able to connect this room...  Might not be a problem if
                // we specified no connection (like for the first room spawned)
                if from_room < MAX_MAP_ROOM {
                    // Yup, it's a problem...  We'll just unplop this one and nobody'll notice...
                    self.map.num_map_room -= 1;
                    return false;
                }
            }
            return true;
        }
        false
    }

    /// This function removes the last room from the map...
    pub fn map_remove_room(&mut self) {
        if self.map.num_map_room > 0 {
            self.map.num_map_room -= 1;
            for i in 0..self.map.num_map_room {
                for j in 0..5u16 {
                    if self.mem.u16(MAP_ROOM_DATA + i as u32 * 40 + ((j as u32) << 1) + 14) >= self.map.num_map_room {
                        self.mem.set_u16(MAP_ROOM_DATA + i as u32 * 40 + ((j as u32) << 1) + 14, 65535);
                        self.mem.set_u16(MAP_ROOM_DATA + i as u32 * 40 + j as u32 + 24, 255);
                    }
                }
            }
        }
    }

    pub fn map_automap_prime(&mut self, centerx: f32, centery: f32, level: u8, tolerance: f32) {
        self.map.automap_prime_level = level;
        let mut last_level = level;
        last_level -= 1;
        self.map.num_automap_room = 0;
        for i in 0..self.map.num_map_room {
            if self.mem[MAP_ROOM_DATA + i as u32 * 40 + 13] & MAP_ROOM_FLAG_FOUND != 0
                && (self.mem[MAP_ROOM_DATA + i as u32 * 40 + 12] == level
                    || (self.mem[MAP_ROOM_DATA + i as u32 * 40 + 13] & MAP_ROOM_FLAG_DUAL_LEVEL != 0
                        && self.mem[MAP_ROOM_DATA + i as u32 * 40 + 12] == last_level))
            {
                let roomx = (self.mem.u16(MAP_ROOM_DATA + i as u32 * 40 + 4) as f32 - 32768.0) * 10.0;
                let roomy = (self.mem.u16(MAP_ROOM_DATA + i as u32 * 40 + 6) as f32 - 32768.0) * 10.0;
                let dx = roomx - centerx;
                let dy = roomy - centery;
                if dx > -tolerance && dx < tolerance && dy > -tolerance && dy < tolerance {
                    // Room should be drawn, so add it to the list...
                    if self.map.num_automap_room < MAX_AUTOMAP_ROOM {
                        self.map.automap_room_list[self.map.num_automap_room as usize] = i;
                        self.map.num_automap_room += 1;
                    }
                }
            }
        }
    }

    /// This function draws all of the map rooms that were found by the prime function...
    pub fn map_automap_draw(&mut self) {
        let stack = self.mem.enter();
        let room_a_xyz = self.mem.alloca(12); // [f32; 3]
        let room_b_xyz = self.mem.alloca(12); // [f32; 3]
        let room_a_door_xyz = self.mem.alloca(12); // [f32; 3]
        let room_b_door_xyz = self.mem.alloca(12); // [f32; 3]
        let vertex_xy = self.mem.alloca(32); // [[f32; 2]; 4]

        display_texture_off();
        display_zbuffer_off();
        let mut side_xy: [f32; 2] = [0.0; 2];

        // Draw the connections to other rooms first, so they underlay the room drawings...
        for i in 0..self.map.num_automap_room {
            let room_a = self.map.automap_room_list[i as usize];
            let room_a_srf_file = self.model_slot_get_ptr(MAP_ROOM_DATA + room_a as u32 * 40);
            self.mem
                .set_f32(room_a_xyz, (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 4) as f32 - 32768.0) * 10.0);
            self.mem.set_f32(
                room_a_xyz + 4,
                (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 6) as f32 - 32768.0) * 10.0,
            );
            self.mem.set_f32(room_a_xyz + 8, 0.0);
            let room_a_rotation = self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 8);
            for j in 0..5u16 {
                let room_b = self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 14 + ((j as u32) << 1));
                if room_b < self.map.num_map_room
                    && (room_b < room_a
                        || self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 12]
                            != self.mem[MAP_ROOM_DATA + room_b as u32 * 40 + 12]
                        || self.mem[MAP_ROOM_DATA + room_b as u32 * 40 + 13] & MAP_ROOM_FLAG_FOUND == 0)
                {
                    let room_b_srf_file = self.model_slot_get_ptr(MAP_ROOM_DATA + room_b as u32 * 40);
                    self.mem.set_f32(
                        room_b_xyz,
                        (self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 4) as f32 - 32768.0) * 10.0,
                    );
                    self.mem.set_f32(
                        room_b_xyz + 4,
                        (self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 6) as f32 - 32768.0) * 10.0,
                    );
                    self.mem.set_f32(room_b_xyz + 8, 0.0);
                    let room_b_rotation = self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 8);

                    // Find the center of the door wall for room_a...
                    let room_a_wall = self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + (24 + j as u32)] as u16;
                    self.room_find_wall_center(
                        room_a_srf_file,
                        room_a_rotation,
                        room_a_wall,
                        room_a_door_xyz,
                        room_a_xyz,
                        0.0,
                    );
                    self.mem.set_f32(room_a_door_xyz + 8, 0.0);

                    // Now find which wall is used for this door in room_b (which one connects to room_a?)
                    let mut room_b_wall: u16 = 65535;
                    let mut k: u16 = 0;
                    while k < 5 {
                        if self.mem.u16(MAP_ROOM_DATA + room_b as u32 * 40 + 14 + ((k as u32) << 1)) == room_a {
                            room_b_wall = self.mem[MAP_ROOM_DATA + room_b as u32 * 40 + (24 + k as u32)] as u16;
                            k = 5;
                        }
                        k += 1;
                    }

                    // And find the center of the door wall for room_b...
                    self.room_find_wall_center(
                        room_b_srf_file,
                        room_b_rotation,
                        room_b_wall,
                        room_b_door_xyz,
                        room_b_xyz,
                        0.0,
                    );
                    self.mem.set_f32(room_b_door_xyz + 8, 0.0);

                    // We want to draw the door line as a fat line, and we want to use triangles
                    // to do it (since line drawing runs slow on some cards & we want to keep the
                    // scaling consistant)...  So we'll need to find the corners of the rectangle...
                    side_xy[X] = -(self.mem.f32(room_b_door_xyz + 4) - self.mem.f32(room_a_door_xyz + 4));
                    side_xy[Y] = self.mem.f32(room_b_door_xyz) - self.mem.f32(room_a_door_xyz);
                    let distance = 0.15 * (sqrt(side_xy[X] * side_xy[X] + side_xy[Y] * side_xy[Y]) + 0.0000001);
                    side_xy[X] /= distance;
                    side_xy[Y] /= distance;

                    self.mem.set_f32(vertex_xy, self.mem.f32(room_a_door_xyz) - side_xy[X] - side_xy[Y]);
                    self.mem.set_f32(vertex_xy + 4, self.mem.f32(room_a_door_xyz + 4) - side_xy[Y] + side_xy[X]);

                    self.mem.set_f32(vertex_xy + 8, self.mem.f32(room_b_door_xyz) - side_xy[X] + side_xy[Y]);
                    self.mem.set_f32(vertex_xy + 8 + 4, self.mem.f32(room_b_door_xyz + 4) - side_xy[Y] - side_xy[X]);

                    self.mem.set_f32(vertex_xy + 16, self.mem.f32(room_b_door_xyz) + side_xy[X] + side_xy[Y]);
                    self.mem.set_f32(vertex_xy + 16 + 4, self.mem.f32(room_b_door_xyz + 4) + side_xy[Y] - side_xy[X]);

                    self.mem.set_f32(vertex_xy + 24, self.mem.f32(room_a_door_xyz) + side_xy[X] - side_xy[Y]);
                    self.mem.set_f32(vertex_xy + 24 + 4, self.mem.f32(room_a_door_xyz + 4) + side_xy[Y] + side_xy[X]);

                    // Use yellow lines for doors from current room...
                    if room_a == self.map.map_current_room || room_b == self.map.map_current_room {
                        self.display_color(MED_YELLOW);
                    } else {
                        self.display_color(DARK_YELLOW);
                    }

                    display_start_fan();
                    self.display_point(vertex_xy);
                    self.display_point(vertex_xy + 8);
                    self.display_point(vertex_xy + 16);
                    self.display_point(vertex_xy + 24);
                    display_end();
                }
            }
        }

        // Draw the rooms...
        for i in 0..self.map.num_automap_room {
            let room_a = self.map.automap_room_list[i as usize];
            let room_a_srf_file = self.model_slot_get_ptr(MAP_ROOM_DATA + room_a as u32 * 40);
            self.mem
                .set_f32(room_a_xyz, (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 4) as f32 - 32768.0) * 10.0);
            self.mem.set_f32(
                room_a_xyz + 4,
                (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 6) as f32 - 32768.0) * 10.0,
            );
            let room_a_rotation = self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 8);

            // Current room is drawn as bright yellow...
            if room_a == self.map.map_current_room {
                self.room_draw_srf(
                    self.mem.f32(room_a_xyz),
                    self.mem.f32(room_a_xyz + 4),
                    0.0,
                    room_a_srf_file,
                    YELLOW,
                    room_a_rotation,
                    ROOM_MODE_MINIMAP,
                );
            } else {
                self.room_draw_srf(
                    self.mem.f32(room_a_xyz),
                    self.mem.f32(room_a_xyz + 4),
                    0.0,
                    room_a_srf_file,
                    DARK_YELLOW,
                    room_a_rotation,
                    ROOM_MODE_MINIMAP,
                );
            }
        }

        // Draw the room overlays...
        display_texture_on();
        display_blend_trans();
        self.display_color(WHITE);
        for i in 0..self.map.num_automap_room {
            let room_a = self.map.automap_room_list[i as usize];
            if self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 13]
                & (MAP_ROOM_FLAG_DUAL_LEVEL | MAP_ROOM_FLAG_TOWN | MAP_ROOM_FLAG_BOSS | MAP_ROOM_FLAG_VIRTUE)
                != 0
            {
                self.mem.set_f32(
                    room_a_xyz,
                    (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 4) as f32 - 32768.0) * 10.0,
                );
                self.mem.set_f32(
                    room_a_xyz + 4,
                    (self.mem.u16(MAP_ROOM_DATA + room_a as u32 * 40 + 6) as f32 - 32768.0) * 10.0,
                );
                side_xy[X] = -self.display.map_side_xy[Y] * 50.0;
                side_xy[Y] = self.display.map_side_xy[X] * 50.0;

                self.mem.set_f32(vertex_xy, self.mem.f32(room_a_xyz) - side_xy[X] - side_xy[Y]);
                self.mem.set_f32(vertex_xy + 4, self.mem.f32(room_a_xyz + 4) - side_xy[Y] + side_xy[X]);

                self.mem.set_f32(vertex_xy + 8, self.mem.f32(room_a_xyz) - side_xy[X] + side_xy[Y]);
                self.mem.set_f32(vertex_xy + 8 + 4, self.mem.f32(room_a_xyz + 4) - side_xy[Y] - side_xy[X]);

                self.mem.set_f32(vertex_xy + 16, self.mem.f32(room_a_xyz) + side_xy[X] + side_xy[Y]);
                self.mem.set_f32(vertex_xy + 16 + 4, self.mem.f32(room_a_xyz + 4) + side_xy[Y] - side_xy[X]);

                self.mem.set_f32(vertex_xy + 24, self.mem.f32(room_a_xyz) + side_xy[X] - side_xy[Y]);
                self.mem.set_f32(vertex_xy + 24 + 4, self.mem.f32(room_a_xyz + 4) + side_xy[Y] + side_xy[X]);

                if self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 13] & MAP_ROOM_FLAG_DUAL_LEVEL != 0 {
                    display_pick_texture(self.display.texture_automap_stair);
                }
                if self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 13] & MAP_ROOM_FLAG_TOWN != 0 {
                    display_pick_texture(self.display.texture_automap_town);
                }
                if self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 13] & MAP_ROOM_FLAG_BOSS != 0 {
                    display_pick_texture(self.display.texture_automap_boss);
                }
                if self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 13] & MAP_ROOM_FLAG_VIRTUE != 0 {
                    display_pick_texture(self.display.texture_automap_virtue);
                }
                if self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 13] & MAP_ROOM_FLAG_DUAL_LEVEL != 0
                    && self.mem[MAP_ROOM_DATA + room_a as u32 * 40 + 12] < self.map.automap_prime_level
                {
                    // Draw < for stairs by flipping > facing image...
                    display_start_fan();
                    display_texpos_xy(1.0, 0.0);
                    self.display_point(vertex_xy);
                    display_texpos_xy(0.0, 0.0);
                    self.display_point(vertex_xy + 8);
                    display_texpos_xy(0.0, 1.0);
                    self.display_point(vertex_xy + 16);
                    display_texpos_xy(1.0, 1.0);
                    self.display_point(vertex_xy + 24);
                    display_end();
                } else {
                    // Draw the image...
                    display_start_fan();
                    display_texpos_xy(0.0, 0.0);
                    self.display_point(vertex_xy);
                    display_texpos_xy(1.0, 0.0);
                    self.display_point(vertex_xy + 8);
                    display_texpos_xy(1.0, 1.0);
                    self.display_point(vertex_xy + 16);
                    display_texpos_xy(0.0, 1.0);
                    self.display_point(vertex_xy + 24);
                    display_end();
                }
            }
        }

        display_zbuffer_on();
        self.mem.leave(stack);
    }
}
