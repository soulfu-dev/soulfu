// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const NO_LINE_FLAG: u8 = 64;
pub const USED_TEMPORARY: u8 = 2;
pub const USED_PERMANENT: u8 = 1;

pub struct DddState {
    pub global_base_old_vertex_start: Ptr,
    pub global_base_old_tex_vertex_start: Ptr,
    pub global_base_old_texture_start: Ptr,
    pub global_base_old_joint_start: Ptr,
    pub global_base_num_triangle: u16,
    pub global_base_data_size: u32,
}

impl Default for DddState {
    fn default() -> Self {
        Self {
            global_base_old_vertex_start: NULL,
            global_base_old_tex_vertex_start: NULL,
            global_base_old_texture_start: NULL,
            global_base_old_joint_start: NULL,
            global_base_num_triangle: 0,
            global_base_data_size: 0,
        }
    }
}

impl Game {
    /// Read a 4-byte offset from RDY data and convert to pointer relative to base
    pub fn rdy_read_ptr(&mut self, loc: Ptr, base: Ptr) -> Ptr {
        let stack = self.mem.enter();
        let off = self.mem.alloca(4); // u32
        self.mem.copy(off, loc, 4);
        let result = if self.mem.u32(off) != 0 { base + self.mem.u32(off) } else { NULL };
        self.mem.leave(stack);
        result
    }

    /// 64-bit model slot helpers: character model data stores SDF file numbers
    /// instead of raw pointers (which don't fit in 4-byte slots on 64-bit).
    /// Read a file data pointer from a 4-byte model slot entry (stored as file_num+1, 0=NULL)
    pub fn model_slot_get_ptr(&self, slot_entry: Ptr) -> Ptr {
        let val = self.mem.u32(slot_entry);
        if val == 0 {
            return NULL;
        }
        self.sdf_get_file_data(val as i32 - 1)
    }

    /// Write a file data pointer to a 4-byte model slot entry
    pub fn model_slot_set_ptr(&mut self, slot_entry: Ptr, ptr: Ptr) {
        if ptr == NULL {
            self.mem.set_u32(slot_entry, 0);
        } else {
            let num = self.sdf_find_index_by_data(ptr);
            self.mem.set_u32(slot_entry, if num == 65535 { 0 } else { num as u32 + 1 });
        }
    }

    /// Resolve texture entries from a model slot into a pointer array for render_rdy
    /// slot_base points to byte 0 of the 24-byte model slot
    /// tex_out must have space for 5 unsigned char* entries
    pub fn model_slot_resolve_textures(&mut self, slot_base: Ptr, tex_out: Ptr) {
        for _i in 0..4i32 {
            self.mem.set_u32(tex_out + _i as u32 * 4, self.model_slot_get_ptr(slot_base + 4 + _i as u32 * 4));
        }
        // Entry 4 is color (raw unsigned int), store as fake pointer for render_rdy compatibility
        self.mem.set_u32(tex_out + 16, self.mem.u32(slot_base + 20));
    }

    /// This function generates an action list for a given RDY model.  Action list is a
    /// list of the first frame for each defined action, or FFFF if action unnavailable.
    pub fn ddd_generate_model_action_list(&mut self, mut data: Ptr) {
        data += 3;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        let action_list = data;
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;
        // Bone frame table starts after base model table
        {
            let bone_frame_table = data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;

            // Go through each action...
            for i in 0..ACTION_MAX as u16 {
                // Go through each frame looking for first instance...
                self.mem.set_u16(action_list + i as u32 * 2, 65535);
                let mut j: u16 = 0;
                while j < num_bone_frame {
                    let frame_data = self.mem.u32(bone_frame_table + j as u32 * 4);
                    if self.mem[frame_data] as u16 == i {
                        self.mem.set_u16(action_list + i as u32 * 2, j);
                        j = num_bone_frame;
                    }
                    j += 1;
                }
            }
        }
    }

    /// This function removes several bytes from a block of data, and scooches everything after
    /// back to fit...
    pub fn ddd_remove_data(
        &mut self,
        data_block_start: Ptr,
        data_size: u32,
        data_to_remove: Ptr,
        bytes_to_remove: u16,
    ) {
        let bytes_to_move = (data_block_start + data_size - data_to_remove) as i32 - bytes_to_remove as i32;
        if bytes_to_move > 0 {
            self.mem.copy(data_to_remove, data_to_remove + bytes_to_remove as u32, bytes_to_move as u32);
        }
        self.mem.fill(data_block_start + data_size - bytes_to_remove as u32, 0, bytes_to_remove as u32);
    }

    /// This combines two vertices into one, and deletes any associated triangle.
    pub fn ddd_simplify_two_vertices(
        &mut self,
        num_vertex_spot: Ptr,
        num_tex_vertex_spot: Ptr,
        mut vertex_to_keep: u16,
        mut vertex_to_remove: u16,
        mut tex_vertex_to_keep: u16,
        mut tex_vertex_to_remove: u16,
        data: Ptr,
        data_size: u32,
        num_texture: u8,
    ) {
        // Figure out which one to keep...
        if vertex_to_keep > vertex_to_remove {
            // Swap 'em, so the lower indexed vertex is kept...
            std::mem::swap(&mut vertex_to_keep, &mut vertex_to_remove);
        }

        // Do the same for tex vertices...
        if tex_vertex_to_keep > tex_vertex_to_remove {
            // Swap 'em, so the lower indexed tex_vertex is kept...
            std::mem::swap(&mut tex_vertex_to_keep, &mut tex_vertex_to_remove);
        }

        // Go through triangles...  Delete any that contains both of the vertices...  Renumber any
        // instance of the removed vertex...  Handle tex vertices too.
        let mut triangle_data =
            data + ((self.mem.u16(num_vertex_spot) as u32) << 5) + ((self.mem.u16(num_tex_vertex_spot) as u32) << 3);
        for _i in 0..num_texture as u16 {
            triangle_data += 1;
            if self.mem[triangle_data - 1] != 0 {
                // Mode
                let strip_data_start = triangle_data;
                let mut num_triangle = self.mem.u16(triangle_data);
                triangle_data += 2;
                let mut j: u16 = 0;
                while j < num_triangle {
                    triangle_data += 2; // Skip number of points in strip
                    let mut matches: u16 = 0;
                    for _k in 0..3u16 {
                        if self.mem.u16(triangle_data) == vertex_to_remove {
                            self.mem.set_u16(triangle_data, vertex_to_keep);
                        }
                        if self.mem.u16(triangle_data) == vertex_to_keep {
                            matches += 1;
                        }
                        if self.mem.u16(triangle_data) > vertex_to_remove {
                            self.mem.set_u16(triangle_data, self.mem.u16(triangle_data) - 1);
                        }
                        triangle_data += 2;
                        if tex_vertex_to_keep != tex_vertex_to_remove {
                            if self.mem.u16(triangle_data) == tex_vertex_to_remove {
                                self.mem.set_u16(triangle_data, tex_vertex_to_keep);
                            }
                            if self.mem.u16(triangle_data) > tex_vertex_to_remove {
                                self.mem.set_u16(triangle_data, self.mem.u16(triangle_data) - 1);
                            }
                        }
                        triangle_data += 2;
                    }
                    // Delete the triangle if need be...
                    if matches > 1 {
                        if num_triangle > 1 {
                            // Just remove the triangle...
                            self.ddd_remove_data(data, data_size, triangle_data - 14, 14);
                            num_triangle -= 1;
                            self.mem.set_u16(strip_data_start, num_triangle);
                            triangle_data -= 14;
                            j -= 1;
                        } else {
                            // Remove the entire texture...
                            self.ddd_remove_data(data, data_size, strip_data_start - 1, 18);
                            self.mem[strip_data_start - 1] = 0;
                            triangle_data = strip_data_start - 2;
                        }
                    }
                    j += 1;
                }
                triangle_data += 2; // Skip number of fans
            }
        }

        // Average the positions of the points...
        let mut first_xyz = data + ((vertex_to_keep as u32) << 5);
        let mut second_xyz = data + ((vertex_to_remove as u32) << 5);
        self.mem.set_f32(first_xyz, (self.mem.f32(first_xyz) + self.mem.f32(second_xyz)) * 0.5);
        self.mem.set_f32(first_xyz + 4, (self.mem.f32(first_xyz + 4) + self.mem.f32(second_xyz + 4)) * 0.5);
        self.mem.set_f32(first_xyz + 8, (self.mem.f32(first_xyz + 8) + self.mem.f32(second_xyz + 8)) * 0.5);
        // Increase the weight, making it harder to remove in the future...
        self.mem.set_f32(first_xyz + 24, self.mem.f32(first_xyz + 24) + 0.5);
        if tex_vertex_to_keep != tex_vertex_to_remove {
            first_xyz = data + ((self.mem.u16(num_vertex_spot) as u32) << 5) + ((tex_vertex_to_keep as u32) << 3);
            second_xyz = data + ((self.mem.u16(num_vertex_spot) as u32) << 5) + ((tex_vertex_to_remove as u32) << 3);
            self.mem.set_f32(first_xyz, (self.mem.f32(first_xyz) + self.mem.f32(second_xyz)) * 0.5);
            self.mem.set_f32(first_xyz + 4, (self.mem.f32(first_xyz + 4) + self.mem.f32(second_xyz + 4)) * 0.5);
        }

        // Now delete the vertex and the texture vertex...  Higher numbered references should have
        // been renumbered...
        self.mem.set_u16(num_vertex_spot, self.mem.u16(num_vertex_spot) - 1);
        self.ddd_remove_data(data, data_size, data + ((vertex_to_remove as u32) << 5), 32);
        if tex_vertex_to_keep != tex_vertex_to_remove {
            self.mem.set_u16(num_tex_vertex_spot, self.mem.u16(num_tex_vertex_spot) - 1);
            self.ddd_remove_data(
                data,
                data_size,
                data + ((self.mem.u16(num_vertex_spot) as u32) << 5) + ((tex_vertex_to_remove as u32) << 3),
                8,
            );
        }
    }

    /// This function determines the best pair of vertices to get rid of, then gets rid of
    /// 'em.
    pub fn ddd_simplify_once(
        &mut self,
        num_vertex_spot: Ptr,
        num_tex_vertex_spot: Ptr,
        data: Ptr,
        data_size: u32,
        num_texture: u8,
    ) -> bool {
        let mut best_size: f32 = 999999.0;
        let mut triangle_data =
            data + ((self.mem.u16(num_vertex_spot) as u32) << 5) + ((self.mem.u16(num_tex_vertex_spot) as u32) << 3);
        let mut best_vertex: [u16; 2] = [0; 2];
        let mut best_tex_vertex: [u16; 2] = [0; 2];
        let mut triangle_vertex: [u16; 3] = [0; 3];
        let mut triangle_tex_vertex: [u16; 3] = [0; 3];
        let mut side_xyz: [f32; 3] = [0.0; 3];
        for _i in 0..num_texture as u16 {
            triangle_data += 1;
            if self.mem[triangle_data - 1] != 0 {
                // Mode
                let num_triangle = self.mem.u16(triangle_data);
                triangle_data += 2;
                for _j in 0..num_triangle {
                    triangle_data += 2; // Skip number of points in strip...  Assumed to be 3...
                    for k in 0..3u16 {
                        triangle_vertex[k as usize] = self.mem.u16(triangle_data);
                        triangle_data += 2;
                        triangle_tex_vertex[k as usize] = self.mem.u16(triangle_data);
                        triangle_data += 2;
                    }
                    let vertexa_xyz = data + ((triangle_vertex[0] as u32) << 5);
                    let vertexb_xyz = data + ((triangle_vertex[1] as u32) << 5);
                    let vertexc_xyz = data + ((triangle_vertex[2] as u32) << 5);
                    // Find the shortest edge of triangle...  Side AB
                    side_xyz[X] = self.mem.f32(vertexb_xyz) - self.mem.f32(vertexa_xyz);
                    side_xyz[Y] = self.mem.f32(vertexb_xyz + 4) - self.mem.f32(vertexa_xyz + 4);
                    side_xyz[Z] = self.mem.f32(vertexb_xyz + 8) - self.mem.f32(vertexa_xyz + 8);
                    let mut size = side_xyz[X] * side_xyz[X] + side_xyz[Y] * side_xyz[Y] + side_xyz[Z] * side_xyz[Z];
                    size *= self.mem.f32(vertexb_xyz + 24) + self.mem.f32(vertexa_xyz + 24); // Factor vertex weight into it...
                    if size < best_size {
                        best_vertex[0] = triangle_vertex[0];
                        best_vertex[1] = triangle_vertex[1];
                        best_tex_vertex[0] = triangle_tex_vertex[0];
                        best_tex_vertex[1] = triangle_tex_vertex[1];
                        best_size = size;
                    }
                    // Find the shortest edge of triangle...  Side BC
                    side_xyz[X] = self.mem.f32(vertexc_xyz) - self.mem.f32(vertexb_xyz);
                    side_xyz[Y] = self.mem.f32(vertexc_xyz + 4) - self.mem.f32(vertexb_xyz + 4);
                    side_xyz[Z] = self.mem.f32(vertexc_xyz + 8) - self.mem.f32(vertexb_xyz + 8);
                    size = side_xyz[X] * side_xyz[X] + side_xyz[Y] * side_xyz[Y] + side_xyz[Z] * side_xyz[Z];
                    size *= self.mem.f32(vertexc_xyz + 24) + self.mem.f32(vertexb_xyz + 24); // Factor vertex weight into it...
                    if size < best_size {
                        best_vertex[0] = triangle_vertex[1];
                        best_vertex[1] = triangle_vertex[2];
                        best_tex_vertex[0] = triangle_tex_vertex[1];
                        best_tex_vertex[1] = triangle_tex_vertex[2];
                        best_size = size;
                    }
                    // Find the shortest edge of triangle...  Side CA
                    side_xyz[X] = self.mem.f32(vertexa_xyz) - self.mem.f32(vertexc_xyz);
                    side_xyz[Y] = self.mem.f32(vertexa_xyz + 4) - self.mem.f32(vertexc_xyz + 4);
                    side_xyz[Z] = self.mem.f32(vertexa_xyz + 8) - self.mem.f32(vertexc_xyz + 8);
                    size = side_xyz[X] * side_xyz[X] + side_xyz[Y] * side_xyz[Y] + side_xyz[Z] * side_xyz[Z];
                    size *= self.mem.f32(vertexa_xyz + 24) + self.mem.f32(vertexc_xyz + 24); // Factor vertex weight into it...
                    if size < best_size {
                        best_vertex[0] = triangle_vertex[2];
                        best_vertex[1] = triangle_vertex[0];
                        best_tex_vertex[0] = triangle_tex_vertex[2];
                        best_tex_vertex[1] = triangle_tex_vertex[0];
                        best_size = size;
                    }
                }
                triangle_data += 2; // Skip number of fans
            }
        }

        // Did we find a triangle to axe?
        if best_size < 999990.0 {
            self.ddd_simplify_two_vertices(
                num_vertex_spot,
                num_tex_vertex_spot,
                best_vertex[0],
                best_vertex[1],
                best_tex_vertex[0],
                best_tex_vertex[1],
                data,
                data_size,
                num_texture,
            );
            return true;
        }
        false
    }

    /// Given a block of vertex/texture vertex/texture data, this function spits out a simpler
    /// version of that data (depending on detail percent).  The values at num_vertex_spot and
    /// num_tex_vertex_spot are changed by the function to show the new number of vertices and
    /// texture vertices.
    pub fn ddd_simplify_geometry(
        &mut self,
        num_vertex_spot: Ptr,
        num_tex_vertex_spot: Ptr,
        data: Ptr,
        percent: u8,
        data_size: u32,
        num_texture: u8,
    ) {
        let stack = self.mem.enter();
        let end_xyz = self.mem.alloca(12); // [f32; 3]
        let side_xyz = self.mem.alloca(12); // [f32; 3]
        let front_xyz = self.mem.alloca(12); // [f32; 3]

        // Clear out the extra vertex data we've been given...
        let mut vertex_data = data;
        let mut i: u16 = 0;
        while i < self.mem.u16(num_vertex_spot) {
            self.mem.set_f32(vertex_data + 12, 0.0); // Normal X
            self.mem.set_f32(vertex_data + 16, 0.0); // Normal Y
            self.mem.set_f32(vertex_data + 20, 0.0); // Normal Z
            self.mem.set_f32(vertex_data + 24, 0.0); // Weight
            self.mem.set_u16(vertex_data + 28, 0); // Neighbor count
            self.mem.set_u16(vertex_data + 30, i); // Original vertex
            vertex_data += 32;
            i += 1;
        }

        // Figure out normal and neighbor count for each vertex...
        vertex_data = data;
        let mut triangle_data =
            data + ((self.mem.u16(num_vertex_spot) as u32) << 5) + ((self.mem.u16(num_tex_vertex_spot) as u32) << 3);
        let mut triangle_vertex: [u16; 3] = [0; 3];
        let mut start_xyz: [f32; 3] = [0.0; 3];
        for _i in 0..num_texture as u16 {
            triangle_data += 1;
            if self.mem[triangle_data - 1] != 0 {
                // Mode
                let num_triangle = self.mem.u16(triangle_data);
                triangle_data += 2;
                for _j in 0..num_triangle {
                    triangle_data += 2; // Skip number of points in strip, assume to be 3
                    for k in 0..3u16 {
                        triangle_vertex[k as usize] = self.mem.u16(triangle_data);
                        triangle_data += 4;
                        // Increase the neighbor count for each vertex...
                        self.mem.set_u16(
                            vertex_data + 28 + ((triangle_vertex[k as usize] as u32) << 5),
                            self.mem.u16(vertex_data + 28 + ((triangle_vertex[k as usize] as u32) << 5)) + 1,
                        );
                    }
                    // Figure out the normal of the triangle
                    start_xyz[X] = self.mem.f32(vertex_data + ((triangle_vertex[0] as u32) << 6));
                    start_xyz[Y] = self.mem.f32(vertex_data + 4 + ((triangle_vertex[0] as u32) << 6));
                    start_xyz[Z] = self.mem.f32(vertex_data + 8 + ((triangle_vertex[0] as u32) << 6));
                    self.mem.set_f32(end_xyz, self.mem.f32(vertex_data + ((triangle_vertex[1] as u32) << 6)));
                    self.mem.set_f32(end_xyz + 4, self.mem.f32(vertex_data + 4 + ((triangle_vertex[1] as u32) << 6)));
                    self.mem.set_f32(end_xyz + 8, self.mem.f32(vertex_data + 8 + ((triangle_vertex[1] as u32) << 6)));
                    self.mem.set_f32(end_xyz, self.mem.f32(end_xyz) - start_xyz[X]);
                    self.mem.set_f32(end_xyz + 4, self.mem.f32(end_xyz + 4) - start_xyz[Y]);
                    self.mem.set_f32(end_xyz + 8, self.mem.f32(end_xyz + 8) - start_xyz[Z]);
                    self.mem.set_f32(side_xyz, self.mem.f32(vertex_data + ((triangle_vertex[2] as u32) << 6)));
                    self.mem.set_f32(side_xyz + 4, self.mem.f32(vertex_data + 4 + ((triangle_vertex[2] as u32) << 6)));
                    self.mem.set_f32(side_xyz + 8, self.mem.f32(vertex_data + 8 + ((triangle_vertex[2] as u32) << 6)));
                    self.mem.set_f32(side_xyz, self.mem.f32(side_xyz) - start_xyz[X]);
                    self.mem.set_f32(side_xyz + 4, self.mem.f32(side_xyz + 4) - start_xyz[Y]);
                    self.mem.set_f32(side_xyz + 8, self.mem.f32(side_xyz + 8) - start_xyz[Z]);
                    self.cross_product(end_xyz, side_xyz, front_xyz);
                    // Normalize the normal
                    let length = self.vector_length(front_xyz);
                    if length > 0.01 {
                        self.mem.set_f32(front_xyz, self.mem.f32(front_xyz) / length);
                        self.mem.set_f32(front_xyz + 4, self.mem.f32(front_xyz + 4) / length);
                        self.mem.set_f32(front_xyz + 8, self.mem.f32(front_xyz + 8) / length);
                    }
                    // Add the normal to each of the vertices
                    for k in 0..3u16 {
                        self.mem.set_f32(
                            vertex_data + 12 + ((triangle_vertex[k as usize] as u32) << 5),
                            self.mem.f32(vertex_data + 12 + ((triangle_vertex[k as usize] as u32) << 5))
                                + self.mem.f32(front_xyz),
                        );
                        self.mem.set_f32(
                            vertex_data + 16 + ((triangle_vertex[k as usize] as u32) << 5),
                            self.mem.f32(vertex_data + 16 + ((triangle_vertex[k as usize] as u32) << 5))
                                + self.mem.f32(front_xyz + 4),
                        );
                        self.mem.set_f32(
                            vertex_data + 20 + ((triangle_vertex[k as usize] as u32) << 5),
                            self.mem.f32(vertex_data + 20 + ((triangle_vertex[k as usize] as u32) << 5))
                                + self.mem.f32(front_xyz + 8),
                        );
                    }
                }
                triangle_data += 2; // Skip number of fans
            }
        }

        // Calculate vertex weights...
        i = 0;
        while i < self.mem.u16(num_vertex_spot) {
            let normal_xyz = vertex_data + 12 + ((i as u32) << 5);
            let length = self.vector_length(normal_xyz);
            if self.mem.u16(vertex_data + 28 + ((i as u32) << 5)) > 0 {
                // Weight is the similarity of normals...
                self.mem.set_f32(
                    vertex_data + 24 + ((i as u32) << 5),
                    1.0 - 0.5 * (length / self.mem.u16(vertex_data + 28 + ((i as u32) << 5)) as f32),
                );
            }
            i += 1;
        }

        // Start removing vertices...
        let mut num_vertex_wanted = ((self.mem.u16(num_vertex_spot) as i32 * percent as i32) >> 8) as u16;
        if num_vertex_wanted < 16 {
            // So eyes and other little details come through okay...
            num_vertex_wanted = 16;
        }
        let mut can_remove_more = true;
        while can_remove_more && self.mem.u16(num_vertex_spot) > num_vertex_wanted {
            can_remove_more =
                self.ddd_simplify_once(num_vertex_spot, num_tex_vertex_spot, data, data_size, num_texture);
        }
        self.mem.leave(stack);
    }

    /// Optimization (read hack) to ddd_simplify_geometry that allows a lower detail level's
    /// simplification process to start with the last detail level's data...
    pub fn ddd_continue_simplify(
        &mut self,
        num_vertex_spot: Ptr,
        num_tex_vertex_spot: Ptr,
        data: Ptr,
        percent: u8,
        data_size: u32,
        num_texture: u8,
        num_vertex: u16,
    ) {
        // Start removing vertices...
        let mut num_vertex_wanted = ((num_vertex as i32 * percent as i32) >> 8) as u16;
        if num_vertex_wanted < 8 {
            // So eyes and other little details come through okay...
            num_vertex_wanted = 8;
        }
        let mut can_remove_more = true;
        while can_remove_more && self.mem.u16(num_vertex_spot) > num_vertex_wanted {
            can_remove_more =
                self.ddd_simplify_once(num_vertex_spot, num_tex_vertex_spot, data, data_size, num_texture);
        }
    }

    /// This function adds a line between two vertices (if there isn't already one between 'em).
    /// The check points are points on nearby triangles that are used to determine if the line
    /// is visible or not (visible if both check points are on same side of line, when seen
    /// from camera position).
    /// If called once for a given vertex pair, the line is assumed to be always on (if force_line is TRUE)...
    /// If called twice, the two check points are used to figure if the line is on or not...
    pub fn add_cartoon_line(&mut self, vertex_a: u16, vertex_b: u16, check: u16, force_line: bool, cartoon_data: Ptr) {
        let mut num_cartoon_line = self.mem.u16(cartoon_data) as i32;
        let mut data = cartoon_data + 2;
        let mut found = false;
        let mut i: u16 = 0;
        while (i as i32) < num_cartoon_line {
            if (self.mem.u16(data) == vertex_a || self.mem.u16(data) == vertex_b)
                && (self.mem.u16(data + 2) == vertex_a || self.mem.u16(data + 2) == vertex_b)
                && self.mem.u16(data + 4) != check
            {
                found = true;
                i = num_cartoon_line as u16;
                // Fill in the second check point...
                self.mem.set_u16(data + 6, check);
            }
            data += 8;
            i += 1;
        }
        if !found {
            // Line doesn't exist yet, so add it...
            self.mem.set_u16(data, vertex_a);
            data += 2;
            self.mem.set_u16(data, vertex_b);
            data += 2;
            self.mem.set_u16(data, check);
            data += 2;
            if force_line {
                self.mem.set_u16(data, check);
            } else {
                self.mem.set_u16(data, 65535); // Go back and remove these entries later...
            }
            num_cartoon_line += 1;
            self.mem.set_u16(cartoon_data, num_cartoon_line as u16);
        }
    }

    /// This function deletes any cartoon line with 65535 as its second check point...
    /// Bare edges of culled textures...
    pub fn remove_cartoon_lines(&mut self, cartoon_data: Ptr) {
        let mut num_cartoon_line = self.mem.u16(cartoon_data) as i32;
        let mut data = cartoon_data + 2;
        let mut i: u16 = 0;
        while (i as i32) < num_cartoon_line {
            if self.mem.u16(data + 6) == 65535 {
                // We should delete this one...  Bump all others back...
                let mut copy_data = data;
                let mut j = i + 1;
                while (j as i32) < num_cartoon_line {
                    self.mem.set_u16(copy_data, self.mem.u16(copy_data + 8));
                    self.mem.set_u16(copy_data + 2, self.mem.u16(copy_data + 10));
                    self.mem.set_u16(copy_data + 4, self.mem.u16(copy_data + 12));
                    self.mem.set_u16(copy_data + 6, self.mem.u16(copy_data + 14));
                    copy_data += 8;
                    j += 1;
                }

                // Remember that it's been deleted...
                num_cartoon_line -= 1;
                self.mem.set_u16(cartoon_data, num_cartoon_line as u16);
                i -= 1;
            } else {
                data += 8;
            }
            i += 1;
        }
    }

    /// This function adds a strip for the strip_fan_geometry function...  Returns next primitive
    /// position...  Checks all 3 directions for largest strip possible, and uses that one...
    pub fn ddd_create_strip(
        &mut self,
        helper_data: Ptr,
        mut new_data: Ptr,
        mut main_triangle: u16,
        num_triangle: u16,
    ) -> Ptr {
        let texture = self.mem[helper_data + 30 + ((main_triangle as u32) << 5)];
        let new_data_start = new_data;
        let mut look_triangle: u16;
        let mut last_triangle: [u16; 3] = [0; 3];
        let mut num_found_triangle: [u16; 3] = [0; 3];
        let mut vertex: [u16; 3] = [0; 3];
        let mut tex_vertex: [u16; 3] = [0; 3];
        let mut starting_vertex: [u16; 3] = [0; 3];
        let mut vertex_edge: [u16; 2] = [0; 2];
        let mut tex_vertex_edge: [u16; 2] = [0; 2];
        let mut j: u16;
        let mut temp_data: Ptr;
        let mut set_count: u16;
        let mut keep_looking: bool;
        // Check all 3 directions for strip size...  Direction depends on the starting vertex...
        for i in 0..3u16 {
            // Clear out all temporary used flags
            temp_data = helper_data;
            for _j in 0..num_triangle {
                self.mem[temp_data + 15] &= USED_PERMANENT;
                temp_data += 16;
            }

            // Figure out which vertices are in the triangle...
            for j in 0..3u16 {
                let k = ((i as i32 + j as i32) % 3) as u16;
                vertex[j as usize] = self.mem.u16(helper_data + ((main_triangle as u32) << 5) + ((k as u32) << 1) + 18);
                tex_vertex[j as usize] =
                    self.mem.u16(helper_data + ((main_triangle as u32) << 5) + ((k as u32) << 1) + 24);
            }
            self.mem[helper_data + ((main_triangle as u32) << 5) + 31] |= USED_TEMPORARY;
            num_found_triangle[i as usize] = 1;

            // Go forwards...  Connected triangle should have points 1 and 2...
            starting_vertex[i as usize] = vertex[0];
            look_triangle = main_triangle;
            vertex_edge[0] = vertex[1];
            vertex_edge[1] = vertex[2];
            tex_vertex_edge[0] = tex_vertex[1];
            tex_vertex_edge[1] = tex_vertex[2];
            keep_looking = true;
            while keep_looking {
                // Find a neighbor who uses both vertices in the edge, and make it our current triangle...
                let mut looking_for_neighbor = true;
                j = 0;
                while looking_for_neighbor && j < self.mem.u16(helper_data + ((look_triangle as u32) << 5)) && j < 8 {
                    let test_triangle =
                        self.mem.u16(helper_data + ((look_triangle as u32) << 5) + 2 + ((j as u32) << 1));
                    if self.mem[helper_data + ((test_triangle as u32) << 5) + 31] == 0
                        && self.mem[helper_data + ((test_triangle as u32) << 5) + 30] == texture
                    {
                        // Hasn't been used yet and is of the proper texture...  Does it contain both of the vertices?
                        if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 18) == vertex_edge[0]
                            || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 20) == vertex_edge[0]
                            || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 22) == vertex_edge[0]
                        {
                            // Contains the first vertex...  How bout the second?
                            if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 18) == vertex_edge[1]
                                || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 20) == vertex_edge[1]
                                || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 22) == vertex_edge[1]
                            {
                                // Contains both vertices...  How bout tex vertices?
                                if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 24) == tex_vertex_edge[0]
                                    || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 26)
                                        == tex_vertex_edge[0]
                                    || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 28)
                                        == tex_vertex_edge[0]
                                {
                                    // First okay...  Second?
                                    if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 24)
                                        == tex_vertex_edge[1]
                                        || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 26)
                                            == tex_vertex_edge[1]
                                        || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 28)
                                            == tex_vertex_edge[1]
                                    {
                                        // Use it as our next triangle...
                                        look_triangle = test_triangle;
                                        looking_for_neighbor = false;
                                    }
                                }
                            }
                        }
                    }
                    j += 1;
                }
                if looking_for_neighbor {
                    // Didn't find a valid neighbor...  Must be all done in this direction...
                    keep_looking = false;
                } else {
                    num_found_triangle[i as usize] += 1;
                    self.mem[helper_data + ((look_triangle as u32) << 5) + 31] = USED_TEMPORARY;

                    // Figure out next pair of vertices...
                    j = 0;
                    while j < 3 {
                        if self.mem.u16(helper_data + 18 + ((j as u32) << 1) + ((look_triangle as u32) << 5))
                            != vertex_edge[0]
                            && self.mem.u16(helper_data + 18 + ((j as u32) << 1) + ((look_triangle as u32) << 5))
                                != vertex_edge[1]
                        {
                            vertex_edge[0] = vertex_edge[1];
                            vertex_edge[1] =
                                self.mem.u16(helper_data + 18 + ((j as u32) << 1) + ((look_triangle as u32) << 5));
                            tex_vertex_edge[0] = tex_vertex_edge[1];
                            tex_vertex_edge[1] =
                                self.mem.u16(helper_data + 24 + ((j as u32) << 1) + ((look_triangle as u32) << 5));
                            j = 3;
                        }
                        j += 1;
                    }
                }
            }

            // Go backwards...  Count in sets of two...  Must have points 0 and 1....
            look_triangle = main_triangle;
            vertex_edge[0] = vertex[1];
            vertex_edge[1] = vertex[0];
            tex_vertex_edge[0] = tex_vertex[1];
            tex_vertex_edge[1] = tex_vertex[0];
            set_count = 0;
            keep_looking = true;
            while keep_looking {
                // Find a neighbor who uses both vertices in the edge, and make it our current triangle...
                let mut looking_for_neighbor = true;
                j = 0;
                while looking_for_neighbor && j < self.mem.u16(helper_data + ((look_triangle as u32) << 5)) && j < 8 {
                    let test_triangle =
                        self.mem.u16(helper_data + ((look_triangle as u32) << 5) + 2 + ((j as u32) << 1));
                    if self.mem[helper_data + ((test_triangle as u32) << 5) + 31] == 0
                        && self.mem[helper_data + ((test_triangle as u32) << 5) + 30] == texture
                    {
                        // Hasn't been used yet and is of the proper texture...  Does it contain both of the vertices?
                        if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 18) == vertex_edge[0]
                            || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 20) == vertex_edge[0]
                            || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 22) == vertex_edge[0]
                        {
                            // Contains the first vertex...  How bout the second?
                            if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 18) == vertex_edge[1]
                                || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 20) == vertex_edge[1]
                                || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 22) == vertex_edge[1]
                            {
                                // Contains both vertices...  How bout tex vertices?
                                if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 24) == tex_vertex_edge[0]
                                    || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 26)
                                        == tex_vertex_edge[0]
                                    || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 28)
                                        == tex_vertex_edge[0]
                                {
                                    // First okay...  Second?
                                    if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 24)
                                        == tex_vertex_edge[1]
                                        || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 26)
                                            == tex_vertex_edge[1]
                                        || self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 28)
                                            == tex_vertex_edge[1]
                                    {
                                        // If this one ends up being our last triangle, we'll need to remember a starting vertex...
                                        if set_count == 1 && look_triangle != main_triangle {
                                            if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 18)
                                                != vertex_edge[0]
                                                && self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 18)
                                                    != vertex_edge[1]
                                            {
                                                starting_vertex[i as usize] =
                                                    self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 18);
                                            } else if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 20)
                                                != vertex_edge[0]
                                                && self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 20)
                                                    != vertex_edge[1]
                                            {
                                                starting_vertex[i as usize] =
                                                    self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 20);
                                            } else if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 22)
                                                != vertex_edge[0]
                                                && self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 22)
                                                    != vertex_edge[1]
                                            {
                                                starting_vertex[i as usize] =
                                                    self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 22);
                                            }
                                        }

                                        // Contains both vertices...  Use it as our next triangle...
                                        last_triangle[i as usize] = look_triangle;
                                        look_triangle = test_triangle;
                                        looking_for_neighbor = false;
                                        set_count = (set_count + 1) & 1;
                                    }
                                }
                            }
                        }
                    }
                    j += 1;
                }
                if looking_for_neighbor {
                    // Didn't find a valid neighbor...  Must be all done in this direction...
                    keep_looking = false;
                } else {
                    num_found_triangle[i as usize] += 1;
                    self.mem[helper_data + ((look_triangle as u32) << 5) + 31] = USED_TEMPORARY;

                    // Figure out next pair of vertices...
                    j = 0;
                    while j < 3 {
                        if self.mem.u16(helper_data + 18 + ((j as u32) << 1) + ((look_triangle as u32) << 5))
                            != vertex_edge[0]
                            && self.mem.u16(helper_data + 18 + ((j as u32) << 1) + ((look_triangle as u32) << 5))
                                != vertex_edge[1]
                        {
                            vertex_edge[0] = vertex_edge[1];
                            vertex_edge[1] =
                                self.mem.u16(helper_data + 18 + ((j as u32) << 1) + ((look_triangle as u32) << 5));
                            tex_vertex_edge[0] = tex_vertex_edge[1];
                            tex_vertex_edge[1] =
                                self.mem.u16(helper_data + 24 + ((j as u32) << 1) + ((look_triangle as u32) << 5));
                            j = 3;
                        }
                        j += 1;
                    }
                }
            }
            // Going backwards 2 at a time...
            if set_count == 0 {
                last_triangle[i as usize] = look_triangle;
            }
            num_found_triangle[i as usize] -= set_count;
        }

        // Figure out which triangle to start from (depending on whichever direction had the longest strip)
        let mut i: u16 = 0;
        if num_found_triangle[1] > num_found_triangle[i as usize] {
            i = 1;
        }
        if num_found_triangle[2] > num_found_triangle[i as usize] {
            i = 2;
        }
        main_triangle = last_triangle[i as usize];

        // Find the starting edge...
        j = 0;
        while j < 3 {
            if self.mem.u16(helper_data + ((main_triangle as u32) << 5) + ((j as u32) << 1) + 18)
                == starting_vertex[i as usize]
            {
                tex_vertex[0] = self.mem.u16(helper_data + ((main_triangle as u32) << 5) + ((j as u32) << 1) + 24);
                j = ((j as i32 + 1) % 3) as u16;
                vertex_edge[0] = self.mem.u16(helper_data + ((main_triangle as u32) << 5) + ((j as u32) << 1) + 18);
                tex_vertex[1] = self.mem.u16(helper_data + ((main_triangle as u32) << 5) + ((j as u32) << 1) + 24);
                j = ((j as i32 + 1) % 3) as u16;
                vertex_edge[1] = self.mem.u16(helper_data + ((main_triangle as u32) << 5) + ((j as u32) << 1) + 18);
                tex_vertex[2] = self.mem.u16(helper_data + ((main_triangle as u32) << 5) + ((j as u32) << 1) + 24);
                j = 3;
            }
            j += 1;
        }

        // Clear out all temporary used flags
        temp_data = helper_data;
        for _j in 0..num_triangle {
            self.mem[temp_data + 31] &= USED_PERMANENT;
            temp_data += 32;
        }
        self.mem[helper_data + ((main_triangle as u32) << 5) + 31] = USED_PERMANENT;
        self.mem[new_data] = b'S';
        new_data += 1;
        self.mem[new_data] = texture;
        new_data += 3;
        let mut num_found_vertex: u16 = 3;
        self.mem.set_u16(new_data, starting_vertex[i as usize]);
        new_data += 2;
        self.mem.set_u16(new_data, tex_vertex[0]);
        new_data += 2;
        self.mem.set_u16(new_data, vertex_edge[0]);
        new_data += 2;
        self.mem.set_u16(new_data, tex_vertex[1]);
        new_data += 2;
        self.mem.set_u16(new_data, vertex_edge[1]);
        new_data += 2;
        self.mem.set_u16(new_data, tex_vertex[2]);
        new_data += 2;
        tex_vertex_edge[0] = tex_vertex[1];
        tex_vertex_edge[1] = tex_vertex[2];

        // Go through triangles again, this time with a known starting triangle and vertex...
        // Write output vertices as we go...
        look_triangle = main_triangle;
        set_count = 0;
        keep_looking = true;
        let mut second: u16;
        while keep_looking {
            // Find a neighbor who uses both vertices in the edge, and make it our current triangle...
            let mut looking_for_neighbor = true;
            j = 0;
            while looking_for_neighbor && j < self.mem.u16(helper_data + ((look_triangle as u32) << 5)) && j < 8 {
                let test_triangle = self.mem.u16(helper_data + ((look_triangle as u32) << 5) + 2 + ((j as u32) << 1));
                if self.mem[helper_data + ((test_triangle as u32) << 5) + 31] == 0
                    && self.mem[helper_data + ((test_triangle as u32) << 5) + 30] == texture
                {
                    // Hasn't been used yet and is of the proper texture...  Does it contain both of the vertices?
                    // !!!BAD!!!
                    // !!!BAD!!!  Order test...
                    // !!!BAD!!!
                    let mut order: u16 = 5;
                    if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 18) == vertex_edge[0] {
                        order = 0;
                    } else if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 20) == vertex_edge[0] {
                        order = 1;
                    } else if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 22) == vertex_edge[0] {
                        order = 2;
                    }
                    if order < 3 {
                        if set_count != 0 {
                            second = ((order as i32 + 1) % 3) as u16;
                        } else {
                            second = ((order as i32 + 2) % 3) as u16;
                        }
                        if self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 18 + ((second as u32) << 1))
                            == vertex_edge[1]
                            && self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 24 + ((order as u32) << 1))
                                == tex_vertex_edge[0]
                            && self.mem.u16(helper_data + ((test_triangle as u32) << 5) + 24 + ((second as u32) << 1))
                                == tex_vertex_edge[1]
                        {
                            // Contains all vertices...  Use it as our next triangle...
                            look_triangle = test_triangle;
                            looking_for_neighbor = false;
                            set_count = (set_count + 1) & 1;
                        }
                    }
                }
                j += 1;
            }
            if looking_for_neighbor {
                // Didn't find a valid neighbor...  Must be all done in this direction...
                keep_looking = false;
            } else {
                self.mem[helper_data + ((look_triangle as u32) << 5) + 31] = USED_PERMANENT;

                // Figure out next pair of vertices...  And which one to add to output
                j = 0;
                while j < 3 {
                    if self.mem.u16(helper_data + 18 + ((j as u32) << 1) + ((look_triangle as u32) << 5))
                        != vertex_edge[0]
                        && self.mem.u16(helper_data + 18 + ((j as u32) << 1) + ((look_triangle as u32) << 5))
                            != vertex_edge[1]
                    {
                        vertex_edge[0] = vertex_edge[1];
                        vertex_edge[1] =
                            self.mem.u16(helper_data + 18 + ((j as u32) << 1) + ((look_triangle as u32) << 5));
                        self.mem.set_u16(new_data, vertex_edge[1]);
                        new_data += 2;
                        tex_vertex_edge[0] = tex_vertex_edge[1];
                        tex_vertex_edge[1] =
                            self.mem.u16(helper_data + 24 + ((j as u32) << 1) + ((look_triangle as u32) << 5));
                        self.mem.set_u16(new_data, tex_vertex_edge[1]);
                        new_data += 2;
                        num_found_vertex += 1;
                        j = 3;
                    }
                    j += 1;
                }
            }
        }
        self.mem.set_u16(new_data_start + 2, num_found_vertex);

        self.mem[new_data] = 0; // To prevent a random 'S' from bein' there...  Can cause trouble...
        new_data
    }

    /// This function converts a list of triangles into a list of strips and fans...  Also
    /// generates connection info, which is useful for other things (cartoon lines)...  No longer
    /// handles fan generation, as it generally wasn't as efficient as just having strips...
    pub fn ddd_strip_fan_geometry(
        &mut self,
        num_vertex: u16,
        num_tex_vertex: u16,
        mut old_data: Ptr,
        helper_data: Ptr,
        mut new_data: Ptr,
        num_texture: u8,
    ) {
        // Skip over useless stuff...
        old_data += ((num_vertex as u32) << 5) + ((num_tex_vertex as u32) << 3);

        // Count the number of triangles
        let mut num_triangle: u16 = 0;
        let mut data = old_data;
        for _i in 0..num_texture as u16 {
            let mode = self.mem[data];
            data += 1;
            if mode != 0 {
                let num_primitive = self.mem.u16(data);
                data += 2;
                num_triangle += num_primitive;
                data += num_primitive as u32 * 14;
                data += 2; // Skip number of fans (should be 0)
            }
        }

        // Start building triangle connection table...
        data = helper_data;
        for _i in 0..num_triangle {
            self.mem.set_u16(data, 0);
            data += 2; // 0  Number of neighboring triangles
            self.mem.set_u16(data, 65535);
            data += 2; // 2  Neighbor 0
            self.mem.set_u16(data, 65535);
            data += 2; // 4  Neighbor 1
            self.mem.set_u16(data, 65535);
            data += 2; // 6  Neighbor 2
            self.mem.set_u16(data, 65535);
            data += 2; // 8  Neighbor 3
            self.mem.set_u16(data, 65535);
            data += 2; // 10  Neighbor 4
            self.mem.set_u16(data, 65535);
            data += 2; // 12  Neighbor 5
            self.mem.set_u16(data, 65535);
            data += 2; // 14  Neighbor 6
            self.mem.set_u16(data, 65535);
            data += 2; // 16  Neighbor 7
            self.mem.set_u16(data, 0);
            data += 2; // 18  Vertex 0
            self.mem.set_u16(data, 0);
            data += 2; // 20  Vertex 1
            self.mem.set_u16(data, 0);
            data += 2; // 22  Vertex 2
            self.mem.set_u16(data, 0);
            data += 2; // 24  Tex Vertex 0
            self.mem.set_u16(data, 0);
            data += 2; // 26  Tex Vertex 1
            self.mem.set_u16(data, 0);
            data += 2; // 28  Tex Vertex 2
            self.mem[data] = 0;
            data += 1; // 30  Texture triangle is in
            self.mem[data] = 0;
            data += 1; // 31  Triangle used somewhere
        }
        self.ddd.global_base_num_triangle = num_triangle;
        // Fill in the table with triangle data...
        data = old_data;
        let mut triangle: u16 = 0;
        let mut vertex: [u16; 3] = [0; 3];
        for i in 0..num_texture as u16 {
            let mode = self.mem[data];
            data += 1;
            if mode != 0 {
                let num_primitive = self.mem.u16(data);
                data += 2;
                let first_triangle = triangle;
                for _j in 0..num_primitive {
                    data += 2; // Skip number of vertices (should be 3)
                    for k in 0..3u16 {
                        vertex[k as usize] = self.mem.u16(data);
                        data += 2;
                        self.mem.set_u16(
                            helper_data + ((triangle as u32) << 5) + 18 + ((k as u32) << 1),
                            vertex[k as usize],
                        ); // Vertex
                        self.mem.set_u16(
                            helper_data + ((triangle as u32) << 5) + 24 + ((k as u32) << 1),
                            self.mem.u16(data),
                        );
                        data += 2; // Tex vertex
                    }
                    // Remember which texture it falls under...
                    self.mem[helper_data + ((triangle as u32) << 5) + 30] = i as u8;
                    // Look for any triangle that shares 2 vertices...  Count as a neighbor...
                    let mut k = first_triangle;
                    while k < triangle {
                        let mut match_: u8 = 0;
                        for m in 0..3u16 {
                            if self.mem.u16(helper_data + ((k as u32) << 5) + 18 + ((m as u32) << 1)) == vertex[0]
                                || self.mem.u16(helper_data + ((k as u32) << 5) + 18 + ((m as u32) << 1)) == vertex[1]
                                || self.mem.u16(helper_data + ((k as u32) << 5) + 18 + ((m as u32) << 1)) == vertex[2]
                            {
                                match_ += 1;
                            }
                        }
                        if match_ > 1 {
                            // Triangles are neighbors...
                            // Record in the lower indexed, if possible...
                            if self.mem.u16(helper_data + ((k as u32) << 5)) < 8 {
                                let m = self.mem.u16(helper_data + ((k as u32) << 5));
                                self.mem.set_u16(helper_data + ((k as u32) << 5) + 2 + ((m as u32) << 1), triangle);
                                self.mem.set_u16(
                                    helper_data + ((k as u32) << 5),
                                    self.mem.u16(helper_data + ((k as u32) << 5)) + 1,
                                );
                            }
                            // Record in the current, if possible...
                            if self.mem.u16(helper_data + ((triangle as u32) << 5)) < 8 {
                                let m = self.mem.u16(helper_data + ((triangle as u32) << 5));
                                self.mem.set_u16(helper_data + ((triangle as u32) << 5) + 2 + ((m as u32) << 1), k);
                                self.mem.set_u16(
                                    helper_data + ((triangle as u32) << 5),
                                    self.mem.u16(helper_data + ((triangle as u32) << 5)) + 1,
                                );
                            }
                        }
                        k += 1;
                    }
                    triangle += 1;
                }
                data += 2; // Skip number of fans (should be 0)
            }
        }
        if DEVTOOL {
            // Turn the triangles into single triangle strips...  Round and about way of doing things...
            data = helper_data;
            for _i in 0..num_triangle {
                self.mem[new_data] = b'S';
                new_data += 1;
                self.mem[new_data] = self.mem[data + 30];
                new_data += 1;
                self.mem.set_u16(new_data, 3);
                new_data += 2;
                self.mem.set_u16(new_data, self.mem.u16(data + 18));
                new_data += 2;
                self.mem.set_u16(new_data, self.mem.u16(data + 24));
                new_data += 2;
                self.mem.set_u16(new_data, self.mem.u16(data + 20));
                new_data += 2;
                self.mem.set_u16(new_data, self.mem.u16(data + 26));
                new_data += 2;
                self.mem.set_u16(new_data, self.mem.u16(data + 22));
                new_data += 2;
                self.mem.set_u16(new_data, self.mem.u16(data + 28));
                new_data += 2;
                data += 32;
            }
        } else {
            // Turn the triangles into strips...  Used to do fans too, but took out...
            data = helper_data;
            for i in 0..num_triangle {
                while self.mem[data + 31] & USED_PERMANENT == 0 {
                    new_data = self.ddd_create_strip(helper_data, new_data, i, num_triangle);
                }
                data += 32;
            }
        }

        self.mem[new_data] = 0;
        // The new_data should look something like this now...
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
    }

    /// This function helps out decode_ddd...
    pub fn ddd_decode_base_model(
        &mut self,
        olddata_spot: Ptr,
        newdata_spot: Ptr,
        mut newindex_spot: Ptr,
        newdata_start: Ptr,
        detail_level: u8,
        scale: f32,
    ) {
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!  DETAIL LEVEL 0 SHOULD BE FULL QUALITY!!!!  ALWAYS!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // Get the file positions from the main function...
        let mut olddata = self.mem.u32(olddata_spot);
        let mut newdata = self.mem.u32(newdata_spot);

        // Read the base model header...
        let num_vertex = self.sdf_read_unsigned_short(olddata);
        olddata += 4;
        let num_joint = self.sdf_read_unsigned_short(olddata);
        olddata += 2;
        let num_bone = self.sdf_read_unsigned_short(olddata);
        olddata += 2;
        let mut tempdata: Ptr;

        if detail_level == 0 {
            self.mem.set_u16(GLOBAL_BASE_NUM_VERTEX, self.sdf_read_unsigned_short(olddata - 8));
            self.mem.set_u16(GLOBAL_BASE_NUM_TEX_VERTEX, self.sdf_read_unsigned_short(olddata - 6));

            // Copy the vertex coordinates, tex_vertex coordinates, and triangle lists into a big chunk of data...
            // This is for the simplify routine...
            self.ddd.global_base_old_vertex_start = olddata;
            tempdata = self.common.subbuffer;
            for i in 0..self.mem.u16(GLOBAL_BASE_NUM_VERTEX) {
                let x = self.sdf_read_unsigned_short(olddata) as i16 as f32 * scale;
                olddata += 2;
                let y = self.sdf_read_unsigned_short(olddata) as i16 as f32 * scale;
                olddata += 2;
                let z = self.sdf_read_unsigned_short(olddata) as i16 as f32 * scale;
                olddata += 2;
                self.mem.set_f32(tempdata, x);
                tempdata += 4;
                self.mem.set_f32(tempdata, y);
                tempdata += 4;
                self.mem.set_f32(tempdata, z);
                tempdata += 4;
                olddata += 3; // Skip extra junk for now
                tempdata += 18; // Extra room for normal (12), weight (4), and neighbor count (2)
                                // Fill in original vertex (2)
                self.mem.set_u16(tempdata, i);
                tempdata += 2;
            }
            self.ddd.global_base_old_tex_vertex_start = olddata;
            for _i in 0..self.mem.u16(GLOBAL_BASE_NUM_TEX_VERTEX) {
                let x = self.sdf_read_unsigned_short(olddata) as i16 as f32 / 256.0;
                olddata += 2;
                let y = self.sdf_read_unsigned_short(olddata) as i16 as f32 / 256.0;
                olddata += 2;
                self.mem.set_f32(tempdata, x);
                tempdata += 4;
                self.mem.set_f32(tempdata, y);
                tempdata += 4;
            }
            self.ddd.global_base_old_texture_start = olddata;
            for _i in 0..MAX_DDD_TEXTURE {
                self.mem[tempdata] = self.mem[olddata];
                tempdata += 1;
                if self.mem[olddata] != 0 {
                    // Mode
                    olddata += 3; // Skip mode, flags, alpha
                    let num_triangle = self.sdf_read_unsigned_short(olddata);
                    olddata += 2;
                    self.mem.set_u16(tempdata, num_triangle);
                    tempdata += 2; // Number of strips
                    for _j in 0..num_triangle {
                        self.mem.set_u16(tempdata, 3);
                        tempdata += 2; // Number of points in strip
                        for _k in 0..3u16 {
                            let vertex = self.sdf_read_unsigned_short(olddata);
                            olddata += 2;
                            let tex_vertex = self.sdf_read_unsigned_short(olddata);
                            olddata += 2;
                            self.mem.set_u16(tempdata, vertex);
                            tempdata += 2;
                            self.mem.set_u16(tempdata, tex_vertex);
                            tempdata += 2;
                        }
                    }
                    self.mem.set_u16(tempdata, 0);
                    tempdata += 2; // Number of fans
                } else {
                    olddata += 1;
                }
            }
            self.ddd.global_base_old_joint_start = olddata;
            self.ddd.global_base_data_size = tempdata - self.common.subbuffer;
        }

        // Simplify the geometry, according to the detail level...
        // Number of vertices and tex_vertices may change in simplification...  Number of triangles too...
        if detail_level == 1 {
            // Prime the simplifier...
            self.ddd_simplify_geometry(
                GLOBAL_BASE_NUM_VERTEX,
                GLOBAL_BASE_NUM_TEX_VERTEX,
                self.common.subbuffer,
                255 - detail_level * 6,
                self.ddd.global_base_data_size,
                MAX_DDD_TEXTURE as u8,
            );
        }
        if detail_level > 1 {
            // Continue simplification, reusing data from last run...
            self.ddd_continue_simplify(
                GLOBAL_BASE_NUM_VERTEX,
                GLOBAL_BASE_NUM_TEX_VERTEX,
                self.common.subbuffer,
                255 - detail_level * 6,
                self.ddd.global_base_data_size,
                MAX_DDD_TEXTURE as u8,
                num_vertex,
            );
        }

        // Optimize triangle mesh into strips and fans...  Fans are no longer supported...
        self.ddd_strip_fan_geometry(
            self.mem.u16(GLOBAL_BASE_NUM_VERTEX),
            self.mem.u16(GLOBAL_BASE_NUM_TEX_VERTEX),
            self.common.subbuffer,
            self.common.thirdbuffer,
            self.common.fourthbuffer,
            MAX_DDD_TEXTURE as u8,
        );
        // Third buffer should now hold connection information for triangles...  32 bytes each...
        // Fourth buffer should now hold final triangle data
        // Write the header for the new, simplified base model...
        self.mem.set_u32(newindex_spot, newdata - newdata_start);
        newindex_spot += 4;
        self.mem.set_u16(newdata, self.mem.u16(GLOBAL_BASE_NUM_VERTEX));
        newdata += 2;
        self.mem.set_u16(newdata, self.mem.u16(GLOBAL_BASE_NUM_TEX_VERTEX));
        newdata += 2;
        self.mem.set_u16(newdata, num_joint);
        newdata += 2;
        self.mem.set_u16(newdata, num_bone);
        newdata += 2;

        // Write the new, simplified vertex data
        tempdata = self.common.subbuffer;
        for _i in 0..self.mem.u16(GLOBAL_BASE_NUM_VERTEX) {
            let x = self.mem.f32(tempdata);
            tempdata += 4;
            let y = self.mem.f32(tempdata);
            tempdata += 4;
            let z = self.mem.f32(tempdata);
            tempdata += 4;
            self.mem.set_f32(newdata, x);
            newdata += 4;
            self.mem.set_f32(newdata, y);
            newdata += 4;
            self.mem.set_f32(newdata, z);
            newdata += 4;
            // Ignore normal, weight, and neighbor count
            tempdata += 18;
            // Use the original vertex to get bone bindings and weight...
            let original_vertex = self.mem.u16(tempdata);
            tempdata += 2;
            olddata = self.ddd.global_base_old_vertex_start + original_vertex as u32 * 9 + 6;
            self.mem[newdata] = self.mem[olddata];
            newdata += 1;
            olddata += 1; // Bone binding 0
            self.mem[newdata] = self.mem[olddata];
            newdata += 1;
            olddata += 1; // Bone binding 1
            self.mem[newdata] = self.mem[olddata];
            newdata += 1; // Bone Weighting

            // Bone and normal scalars calculated later...
            for _j in 0..12u16 {
                self.mem.set_f32(newdata, 0.0);
                newdata += 4;
            }

            // Pad vertex data, so each is 64 bytes long...  Also used for hide flag in modeler...
            self.mem[newdata] = 0;
            newdata += 1;
        }

        // Write the new, simplified texture vertex data
        self.mem.set_u32(newindex_spot, newdata - newdata_start);
        newindex_spot += 4;
        for _i in 0..self.mem.u16(GLOBAL_BASE_NUM_TEX_VERTEX) {
            let x = self.mem.f32(tempdata);
            tempdata += 4;
            let y = self.mem.f32(tempdata);
            tempdata += 4;
            self.mem.set_f32(newdata, x);
            newdata += 4;
            self.mem.set_f32(newdata, y);
            newdata += 4;
        }

        // Write the new, simplified texture/strip/fan data
        self.mem.set_u32(newindex_spot, newdata - newdata_start);
        newindex_spot += 4;
        olddata = self.ddd.global_base_old_texture_start;
        let triangle_data_start = newdata;
        let mut flags: u8 = 0;
        let mut alpha: u8 = 0;
        for i in 0..MAX_DDD_TEXTURE {
            // Was this texture on or off?
            if self.mem[olddata] != 0 {
                // Texture used to be on...  Get it's info...
                // On...  Write texture header...
                olddata += 1;
                flags = self.mem[olddata];
                olddata += 1;
                alpha = self.mem[olddata];
                olddata += 1;
                olddata += self.sdf_read_unsigned_short(olddata) as u32 * 12;
                olddata += 2;
            } else {
                // Was off...  Should still be...
                olddata += 1;
            }

            // Is it currently on?
            let mode = self.mem[tempdata];
            tempdata += 1;
            self.mem[newdata] = mode;
            newdata += 1; // Mode
            if mode != 0 {
                // On...  Write texture header...
                self.mem[newdata] = flags;
                newdata += 1; // Flags
                self.mem[newdata] = alpha;
                newdata += 1; // Alpha

                // Skip ignored stuff in tempdata...  Just so we don't mess up...
                let mut num_triangle = self.mem.u16(tempdata);
                tempdata += 2;
                for _j in 0..num_triangle {
                    let num_points_in_prim = self.mem.u16(tempdata);
                    tempdata += 2; // Number of points in strip
                    for _k in 0..num_points_in_prim {
                        tempdata += 4;
                    }
                }
                tempdata += 2; // Skip fans...

                // Fill in striperized data...  Fans taken out...
                // First skip through data until we get to our desired texture...
                let mut strip_fan_data = self.common.fourthbuffer;
                if i > 0 {
                    while self.mem[strip_fan_data] != 0 && (self.mem[strip_fan_data + 1] as u16) < i {
                        strip_fan_data += 2;
                        let b = self.mem.u16(strip_fan_data); // vertex_count
                        strip_fan_data += 2;
                        strip_fan_data += (b as u32) << 2;
                    }
                }

                // Now count all of the strips in the texture...
                num_triangle = 0;
                let strip_fan_data_start = strip_fan_data;
                while self.mem[strip_fan_data] != 0 && self.mem[strip_fan_data + 1] as u16 == i {
                    num_triangle += 1;
                    strip_fan_data += 2;
                    let b = self.mem.u16(strip_fan_data); // vertex_count
                    strip_fan_data += 2;
                    strip_fan_data += (b as u32) << 2;
                }

                // Now go back through and copy the data...
                self.mem.set_u16(newdata, num_triangle);
                newdata += 2;
                strip_fan_data = strip_fan_data_start;
                for _j in 0..num_triangle {
                    strip_fan_data += 2;
                    let b = self.mem.u16(strip_fan_data); // vertex_count
                    self.mem.copy(newdata, strip_fan_data, ((b as u32) << 2) + 2);
                    newdata += ((b as u32) << 2) + 2;
                    strip_fan_data += ((b as u32) << 2) + 2;
                }

                // Put fans down as 0, since they've been removed...
                self.mem.set_u16(newdata, 0);
                newdata += 2;
            }
        }

        // Copy the old joint data
        self.mem.set_u32(newindex_spot, newdata - newdata_start);
        newindex_spot += 4;
        olddata = self.ddd.global_base_old_joint_start;
        for _i in 0..num_joint {
            self.mem.set_f32(newdata, self.mem[olddata] as f32 * JOINT_COLLISION_SCALE);
            newdata += 4;
            olddata += 1;
        }

        // Copy the old bone data
        self.mem.set_u32(newindex_spot, newdata - newdata_start);
        for _i in 0..num_bone {
            self.mem[newdata] = self.mem[olddata];
            newdata += 1;
            olddata += 1;
            let k = self.sdf_read_unsigned_short(olddata);
            olddata += 2;
            let b = self.sdf_read_unsigned_short(olddata);
            olddata += 2;
            self.mem.set_u16(newdata, k);
            newdata += 2;
            self.mem.set_u16(newdata, b);
            newdata += 2;
            newdata += 4; // Reserve room for the bone length
        }

        // Generate the cartoon line data...  Start by assuming there aren't any...
        self.mem.set_u16(newdata, 0);

        // Old cartoon line code that finds triangle edges...  Now used for volumetric shadows...
        // For each texture...
        tempdata = triangle_data_start;
        let mut triangle_vertex: [u16; 3] = [0; 3];
        for _i in 0..MAX_DDD_TEXTURE {
            // If texture is on...
            let mode = self.mem[tempdata];
            tempdata += 1;
            if mode != 0 {
                // Does this texture have a silhouette?
                let silhouette_flag = self.mem[tempdata] & NO_LINE_FLAG == 0;
                tempdata += 1;
                tempdata += 1;

                // For strips and fans...
                for _b in 0..2u16 {
                    // For each triangle strip or fan...
                    let num_prim = self.mem.u16(tempdata);
                    tempdata += 2;
                    for _j in 0..num_prim {
                        let num_points_in_prim = self.mem.u16(tempdata);
                        tempdata += 2;
                        for k in 0..num_points_in_prim {
                            triangle_vertex[(k % 3) as usize] = self.mem.u16(tempdata);
                            tempdata += 4;

                            // Add each edge of triangle
                            if silhouette_flag && k > 1 {
                                if k & 1 != 0 {
                                    self.add_cartoon_line(
                                        triangle_vertex[2],
                                        triangle_vertex[1],
                                        triangle_vertex[0],
                                        false,
                                        newdata,
                                    );
                                    self.add_cartoon_line(
                                        triangle_vertex[1],
                                        triangle_vertex[0],
                                        triangle_vertex[2],
                                        false,
                                        newdata,
                                    );
                                    self.add_cartoon_line(
                                        triangle_vertex[0],
                                        triangle_vertex[2],
                                        triangle_vertex[1],
                                        false,
                                        newdata,
                                    );
                                } else {
                                    self.add_cartoon_line(
                                        triangle_vertex[0],
                                        triangle_vertex[1],
                                        triangle_vertex[2],
                                        false,
                                        newdata,
                                    );
                                    self.add_cartoon_line(
                                        triangle_vertex[1],
                                        triangle_vertex[2],
                                        triangle_vertex[0],
                                        false,
                                        newdata,
                                    );
                                    self.add_cartoon_line(
                                        triangle_vertex[2],
                                        triangle_vertex[0],
                                        triangle_vertex[1],
                                        false,
                                        newdata,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        self.remove_cartoon_lines(newdata);
        // Skip over cartoon data...
        newdata += (self.mem.u16(newdata) as u32) << 3;
        newdata += 2;

        // Update the file positions in the main function...
        if detail_level == DETAIL_LEVEL_MAX as u8 - 1 {
            // Done with this base model...
            self.mem.set_u32(olddata_spot, olddata);
        }
        self.mem.set_u32(newdata_spot, newdata);
    }

    /// This function helps out decode_ddd...
    pub fn ddd_decode_bone_frame(
        &mut self,
        olddata_spot: Ptr,
        newdata_spot: Ptr,
        newindex_spot: Ptr,
        newdata_start: Ptr,
        scale: f32,
    ) {
        let stack = self.mem.enter();
        let front_xyz = self.mem.alloca(12); // [f32; 3]
        let bone_xyz = self.mem.alloca(12); // [f32; 3]
        let side_xyz = self.mem.alloca(12); // [f32; 3]

        // Get the file positions from the main function...
        let mut olddata = self.mem.u32(olddata_spot);
        let mut newdata = self.mem.u32(newdata_spot);
        self.mem.set_u32(newindex_spot, newdata - newdata_start);

        // Read the bone frame header...
        let action_name = self.mem[olddata];
        olddata += 1;
        self.mem[newdata] = action_name;
        newdata += 1;
        let action_flags = self.mem[olddata];
        olddata += 1;
        self.mem[newdata] = action_flags;
        newdata += 1;
        let base_model = self.mem[olddata];
        olddata += 1;
        self.mem[newdata] = base_model;
        newdata += 1;
        let mut offset = self.sdf_read_unsigned_short(olddata) as i16;
        olddata += 2;
        self.mem.set_f32(newdata, offset as f32 / 256.0);
        newdata += 4;
        offset = self.sdf_read_unsigned_short(olddata) as i16;
        olddata += 2;
        self.mem.set_f32(newdata, offset as f32 / 256.0);
        newdata += 4;

        // Figure out how many bones and joints by looking at the base model...
        let mut base_model_start = newdata_start + 6 + 256 + MAX_DDD_SHADOW_TEXTURE + base_model as u32 * 20;
        base_model_start = self.rdy_read_ptr(base_model_start, newdata_start);
        base_model_start += 4;
        let num_joint = self.mem.u16(base_model_start);
        base_model_start += 2;
        let num_bone = self.mem.u16(base_model_start);

        let mut bone_data = newdata_start + 6 + 256 + MAX_DDD_SHADOW_TEXTURE + base_model as u32 * 20 + 16;
        bone_data = self.rdy_read_ptr(bone_data, newdata_start);

        // Copy the bone info
        let joint_position_data = olddata + num_bone as u32 * 6;
        for i in 0..num_bone {
            // Forward normal
            let mut x = self.sdf_read_unsigned_short(olddata) as i16 as f32;
            olddata += 2;
            let mut y = self.sdf_read_unsigned_short(olddata) as i16 as f32;
            olddata += 2;
            let mut z = self.sdf_read_unsigned_short(olddata) as i16 as f32;
            olddata += 2;
            let mut distance = sqrt(x * x + y * y + z * z);
            if distance > 0.001 {
                x /= distance;
                y /= distance;
                z /= distance;
            } else {
                x = 1.0;
                y = 0.0;
                z = 0.0;
            }
            self.mem.set_f32(newdata, x);
            newdata += 4;
            self.mem.set_f32(newdata, y);
            newdata += 4;
            self.mem.set_f32(newdata, z);
            newdata += 4;
            self.mem.set_f32(front_xyz, x);
            self.mem.set_f32(front_xyz + 4, y);
            self.mem.set_f32(front_xyz + 8, z);

            // Bone vector
            let mut joint = self.mem.u16(bone_data + i as u32 * 9 + 3);
            self.mem.set_f32(
                bone_xyz,
                self.sdf_read_unsigned_short(joint_position_data + joint as u32 * 6) as i16 as f32 * scale,
            );
            self.mem.set_f32(
                bone_xyz + 4,
                self.sdf_read_unsigned_short(joint_position_data + joint as u32 * 6 + 2) as i16 as f32 * scale,
            );
            self.mem.set_f32(
                bone_xyz + 8,
                self.sdf_read_unsigned_short(joint_position_data + joint as u32 * 6 + 4) as i16 as f32 * scale,
            );
            joint = self.mem.u16(bone_data + i as u32 * 9 + 1);
            self.mem.set_f32(
                bone_xyz,
                self.mem.f32(bone_xyz)
                    - (self.sdf_read_unsigned_short(joint_position_data + joint as u32 * 6) as i16 as f32 * scale),
            );
            self.mem.set_f32(
                bone_xyz + 4,
                self.mem.f32(bone_xyz + 4)
                    - (self.sdf_read_unsigned_short(joint_position_data + joint as u32 * 6 + 2) as i16 as f32 * scale),
            );
            self.mem.set_f32(
                bone_xyz + 8,
                self.mem.f32(bone_xyz + 8)
                    - (self.sdf_read_unsigned_short(joint_position_data + joint as u32 * 6 + 4) as i16 as f32 * scale),
            );

            // Calculate side normal
            self.cross_product(front_xyz, bone_xyz, side_xyz);
            distance = self.vector_length(side_xyz);
            if distance > 0.001 {
                x = self.mem.f32(side_xyz) / distance;
                y = self.mem.f32(side_xyz + 4) / distance;
                z = self.mem.f32(side_xyz + 8) / distance;
            } else {
                x = 0.0;
                y = 1.0;
                z = 0.0;
            }

            self.mem.set_f32(newdata, x);
            newdata += 4;
            self.mem.set_f32(newdata, y);
            newdata += 4;
            self.mem.set_f32(newdata, z);
            newdata += 4;
        }
        // Copy the joint info
        for _i in 0..num_joint {
            let x = self.sdf_read_unsigned_short(olddata) as i16 as f32 * scale;
            olddata += 2;
            let y = self.sdf_read_unsigned_short(olddata) as i16 as f32 * scale;
            olddata += 2;
            let z = self.sdf_read_unsigned_short(olddata) as i16 as f32 * scale;
            olddata += 2;
            self.mem.set_f32(newdata, x);
            newdata += 4;
            self.mem.set_f32(newdata, y);
            newdata += 4;
            self.mem.set_f32(newdata, z);
            newdata += 4;
        }
        // Copy the shadow info
        for _i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
            let alpha = self.mem[olddata];
            olddata += 1;
            self.mem[newdata] = alpha;
            newdata += 1;
            if alpha > 0 {
                for _j in 0..4u16 {
                    let x = self.sdf_read_unsigned_short(olddata) as i16 as f32 * scale;
                    olddata += 2;
                    let y = self.sdf_read_unsigned_short(olddata) as i16 as f32 * scale;
                    olddata += 2;
                    self.mem.set_f32(newdata, x);
                    newdata += 4;
                    self.mem.set_f32(newdata, y);
                    newdata += 4;
                }
            }
        }

        // Update the file positions in the main function...
        self.mem.set_u32(olddata_spot, olddata);
        self.mem.set_u32(newdata_spot, newdata);
        self.mem.leave(stack);
    }

    /// This function decompresses a ddd file that has been stored in memory.  Index is a
    /// pointer to the start of the file's index in sdf_index, and can be gotten from
    /// sdf_find_index.  If the function works okay, it should create a new RDY file in the
    /// index and return TRUE.  It might also delete the original compressed file to save
    /// space, but that's a compile time option.  If it fails it should return FALSE, or
    /// it might decide to crash.
    pub fn decode_ddd(&mut self, mut index: Ptr, filename: Ptr) -> bool {
        let stack = self.mem.enter();
        let data = self.mem.alloca(4); // Ptr
        let newdata = self.mem.alloca(4); // Ptr
        let linkname = self.mem.alloca(16); // [u8; 16]

        // Find the location of the file data, and its size...
        self.mem.set_u32(data, self.sdf_index_get_data(index));
        // Make sure we have room in the index for a new file
        if self.datafile.sdf_extra_files <= 0 {
            log!("ERROR:  No room left to add file, program must be restarted");
            self.mem.leave(stack);
            return false;
        }

        // Read the DDD header...  Write the RDY header to the mainbuffer...
        self.mem.set_u32(newdata, self.common.mainbuffer);
        let scale = self.sdf_read_unsigned_short(self.mem.u32(data)) as f32 / DDD_SCALE_WEIGHT;
        self.mem.set_u32(data, self.mem.u32(data) + 2);
        // RDY doesn't need scale info...
        let flags = self.sdf_read_unsigned_short(self.mem.u32(data));
        self.mem.set_u32(data, self.mem.u32(data) + 2);
        let mut external_bone_frame = false;
        if flags & DDD_EXTERNAL_BONE_FRAMES != 0 {
            external_bone_frame = true;
        }
        self.mem.set_u16(self.mem.u32(newdata), flags);
        self.mem.set_u32(newdata, self.mem.u32(newdata) + 2);
        self.mem.set_u32(data, self.mem.u32(data) + 1);
        let at = self.mem.u32(newdata);
        self.mem[at] = DETAIL_LEVEL_MAX as u8;
        self.mem.set_u32(newdata, self.mem.u32(newdata) + 1);
        let num_base_model = self.mem[self.mem.u32(data)];
        self.mem.set_u32(data, self.mem.u32(data) + 1);
        let at = self.mem.u32(newdata);
        self.mem[at] = num_base_model;
        self.mem.set_u32(newdata, self.mem.u32(newdata) + 1);
        let mut num_bone_frame = self.sdf_read_unsigned_short(self.mem.u32(data));
        self.mem.set_u32(data, self.mem.u32(data) + 2);
        self.mem.set_u16(self.mem.u32(newdata), num_bone_frame);
        self.mem.set_u32(newdata, self.mem.u32(newdata) + 2);
        // Starting frames for each action...
        for _i in 0..ACTION_MAX as i32 {
            // Not stored in file...
            self.mem.set_u16(self.mem.u32(newdata), 65535);
            self.mem.set_u32(newdata, self.mem.u32(newdata) + 2);
        }
        // Shadow texture indices
        for _i in 0..MAX_DDD_SHADOW_TEXTURE as i32 {
            let at = self.mem.u32(newdata);
            self.mem[at] = self.mem[self.mem.u32(data)];
            self.mem.set_u32(data, self.mem.u32(data) + 1);
            self.mem.set_u32(newdata, self.mem.u32(newdata) + 1);
        }
        // External bone frame filename (skipped for now)
        if external_bone_frame {
            // Actually...  Let's figger out how many frames are in our link'd file...
            let temp = self.mem[self.mem.u32(data) + 8];
            let at = self.mem.u32(data) + 8;
            self.mem[at] = 0;
            self.mem.set_str(linkname, &self.mem.str(self.mem.u32(data)).to_string());
            let at = self.mem.u32(data) + 8;
            self.mem[at] = temp;
            let mut link_data = self.sdf_find_filetype(linkname, SDF_FILE_IS_DDD);
            num_bone_frame = 0;
            if link_data != NULL {
                link_data = self.sdf_index_get_data(link_data);
                link_data += 6;
                num_bone_frame = self.sdf_read_unsigned_short(link_data);
            }

            // Write the number of bone frames...
            self.mem.set_u16(self.mem.u32(newdata) - MAX_DDD_SHADOW_TEXTURE - 256 - 2, num_bone_frame);

            self.mem.set_u32(data, self.mem.u32(data) + 8);
        }
        // Offsets...  Fill in later...
        let new_base_model_offset_start = self.mem.u32(newdata);
        for _i in 0..DETAIL_LEVEL_MAX as i32 {
            for _j in 0..num_base_model as i32 {
                self.mem.set_u32(self.mem.u32(newdata), 0);
                self.mem.set_u32(newdata, self.mem.u32(newdata) + 4);
                self.mem.set_u32(self.mem.u32(newdata), 0);
                self.mem.set_u32(newdata, self.mem.u32(newdata) + 4);
                self.mem.set_u32(self.mem.u32(newdata), 0);
                self.mem.set_u32(newdata, self.mem.u32(newdata) + 4);
                self.mem.set_u32(self.mem.u32(newdata), 0);
                self.mem.set_u32(newdata, self.mem.u32(newdata) + 4);
                self.mem.set_u32(self.mem.u32(newdata), 0);
                self.mem.set_u32(newdata, self.mem.u32(newdata) + 4);
            }
        }
        let mut new_bone_frame_offset_start = self.mem.u32(newdata);
        for _i in 0..num_bone_frame as i32 {
            self.mem.set_u32(self.mem.u32(newdata), 0);
            self.mem.set_u32(newdata, self.mem.u32(newdata) + 4);
        }

        // Done with header, now decode base models...  For each detail level...
        for i in 0..num_base_model as i32 {
            for j in 0..DETAIL_LEVEL_MAX as i32 {
                self.ddd_decode_base_model(
                    data,
                    newdata,
                    new_base_model_offset_start + (5 * i as u32 + 5 * num_base_model as u32 * j as u32) * 4,
                    self.common.mainbuffer,
                    j as u8,
                    scale,
                );
            }
        }

        // Decode bone frames...  Fills in pointer block...  Filled in later for external linking...
        if !external_bone_frame {
            for _i in 0..num_bone_frame as i32 {
                self.ddd_decode_bone_frame(data, newdata, new_bone_frame_offset_start, self.common.mainbuffer, scale);
                new_bone_frame_offset_start += 4;
            }
        }

        // Allocate memory for the new file...
        let newsize = self.mem.u32(newdata) - self.common.mainbuffer;
        let mut actualsize = newsize;
        if DEVTOOL {
            // Allocate extra memory for the modeler...
            if newsize < self.datafile.sdf_dev_size[SDF_FILE_IS_RDY as usize] as u32 {
                actualsize = self.datafile.sdf_dev_size[SDF_FILE_IS_RDY as usize] as u32;
            }
        }
        {
            let t1 = newdata;
            let t2 = self.mem.malloc(actualsize);
            self.mem.set_u32(t1, t2);
        }
        if self.mem.u32(newdata) != NULL {
            // Do we create a new index?
            index = self.sdf_get_new_index();

            // Write the index...
            self.sdf_index_set_data(index, self.mem.u32(newdata));
            self.sdf_write_unsigned_int(index + 4, newsize);
            self.mem[index + 4] = SDF_FILE_IS_RDY | SDF_FLAG_WAS_UPDATED;
            for j in 0..8i32 {
                self.mem[index + 8 + j as u32] = 0;
            }
            self.mem.copy(index + 8, filename, self.mem.strlen(filename) as u32);
        } else {
            log!("ERROR:  Not enough memory to decompress");
            self.mem.leave(stack);
            return false;
        }

        // Copy the mainbuffer data into the new file...
        self.mem.copy(self.mem.u32(newdata), self.common.mainbuffer, newsize);

        // Go back through and turn bone frame offsets into absolute pointers...
        // Base model offsets stay as offsets (converted at read time via rdy_read_ptr)
        self.mem.set_u32(data, self.mem.u32(newdata));
        self.mem.set_u32(data, self.mem.u32(data) + 266);
        self.mem.set_u32(data, self.mem.u32(data) + num_base_model as u32 * DETAIL_LEVEL_MAX * 20); // Skip base model offset table
        if !external_bone_frame {
            for _i in 0..num_bone_frame as i32 {
                let off = self.mem.u32(self.mem.u32(data));
                self.mem.set_u32(self.mem.u32(data), self.mem.u32(newdata) + off);
                self.mem.set_u32(data, self.mem.u32(data) + 4);
            }
        }

        self.mem.leave(stack);
        true
    }

    /// This function generates action lists for all of the RDY models, and also fills in
    /// frame pointers for externally linked files.  Should be called directly after all of
    /// the DDD files are decoded, and also after any file transfer.  Also does lots of math
    /// to pregenerate normals for each vertex of each base model of each detail level of each
    /// RDY file...
    pub fn ddd_magic_update_thing(&mut self, mask: u8) {
        let stack = self.mem.enter();
        let filename = self.mem.alloca(16); // [u8; 16]
        let linkname = self.mem.alloca(16); // [u8; 16]
        let mut filetype: u8;

        // For each file in index...
        for i in 0..self.datafile.sdf_num_files {
            let index = self.datafile.sdf_index + ((i as u32) << 4);

            // Let me choose if I want all files or just updated ones...
            if self.mem[index + 4] & mask != 0 {
                // If the file is an RDY file...
                filetype = self.sdf_get_filename(i, filename);
                if filetype & 15 == SDF_FILE_IS_RDY {
                    // Set up frame pointers if the file is externally linked...
                    let mut data = self.sdf_get_file_data(i);
                    let start_data = data;
                    let flags = self.mem.u16(data);
                    if flags & DDD_EXTERNAL_BONE_FRAMES != 0 {
                        // Find the name of the referenced file...
                        let mut ddd_data = self.sdf_find_filetype(filename, SDF_FILE_IS_DDD);
                        if ddd_data != NULL {
                            ddd_data = self.sdf_index_get_data(ddd_data);
                            let temp = self.mem[ddd_data + 20];
                            self.mem[ddd_data + 20] = 0;
                            self.mem.set_str(linkname, &self.mem.str(ddd_data + 12).to_string());
                            self.mem[ddd_data + 20] = temp;
                            let mut link_data = self.sdf_find_filetype(linkname, SDF_FILE_IS_RDY);
                            if link_data != NULL {
                                // Copy the frame list from one file to the other...
                                link_data = self.sdf_index_get_data(link_data);
                                let num_bone_frame = self.mem.u16(data + 4);
                                data += self.mem[data + 3] as u32 * DETAIL_LEVEL_MAX * 20;
                                data += 6;
                                data += 256;
                                data += MAX_DDD_SHADOW_TEXTURE;
                                link_data += self.mem[link_data + 3] as u32 * DETAIL_LEVEL_MAX * 20;
                                link_data += 6;
                                link_data += 256;
                                link_data += MAX_DDD_SHADOW_TEXTURE;
                                self.mem.copy(data, link_data, num_bone_frame as u32 * BONE_FRAME_ENTRY_SIZE);
                            } else {
                                log!(
                                    "ERROR:  Couldn't link {}.RDY to {}.RDY...  File doesn't exist...",
                                    self.mem.str(filename),
                                    self.mem.str(linkname)
                                );
                            }
                        } else {
                            log!("ERROR:  Couldn't find {}.DDD...  Weird...", self.mem.str(filename));
                        }
                    }

                    // Figure out the action list...
                    self.ddd_generate_model_action_list(start_data);

                    // Figure out the starting normals
                    let num_base_model = self.mem[start_data + 3] as u16;
                    for detail_level in 0..DETAIL_LEVEL_MAX as u8 {
                        // Assume that the first several frames are used for boning models...
                        for frame in 0..num_base_model {
                            self.render_pregenerate_normals(start_data, frame, detail_level);
                        }
                    }
                }
            }
        }
        self.mem.leave(stack);
    }
}
