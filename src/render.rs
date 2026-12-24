// SoulFu - 3D Rogue-like dungeon crawler
// Copyright (C) 2007 Aaron Bishop
// Free software under the GNU General Public License, version 3 or later.  See main.rs.

use crate::prelude::*;

pub const MOVE_MODE_MOVE: u8 = 0;
pub const MOVE_MODE_SCALE: u8 = 1;
pub const MOVE_MODE_ROTATE: u8 = 2;
pub const MOVE_MODE_BRIDGE_PLOP: u8 = 3;
pub const BORDER_DRAG: u8 = 1;
pub const BORDER_SELECT: u8 = 2;
pub const BORDER_POINT_PICK: u8 = 3;
pub const BORDER_CROSS_HAIRS: u8 = 4;
pub const BORDER_MOVE: u8 = 5;
pub const BORDER_SPECIAL_SELECT_ALL: u8 = 20;
pub const BORDER_SPECIAL_SELECT_INVERT: u8 = 21;
pub const BORDER_SPECIAL_SELECT_CONNECTED: u8 = 22;
pub const MAX_SHADOW_TEXTURE: i32 = 256;
pub const MAX_JOINT: u16 = 256;
pub const MAX_VERTEX: u16 = 16384;
pub const MAX_TEX_VERTEX: u16 = 16384;
pub const MAX_BASE_TO_CRUNCH: u16 = 256;
pub const MAX_SELECT: u16 = 8192;
pub const VIEW_TOP_XY: u8 = 0;
pub const VIEW_SIDE_YZ: u8 = 1;
pub const VIEW_FRONT_XZ: u8 = 2;
pub const VIEW_3D_XYZ: u8 = 3;
pub const DIVIDE_BY_255: f32 = 0.003921568627450980392156862745098;
pub const SHADOW_Z_CORRECTION: f32 = 0.100;
pub const SHADOW_MESH_SIZE: u16 = 5;

pub struct RenderState {
    pub global_render_light_color_rgb: [u8; 3],
    pub global_render_light_offset_xy: [f32; 2],
    pub global_bump_char: u16,
    pub global_bump_abort: bool,
    pub global_billboard_active: u8,
    pub shadow_texture: [u32; 256],
    pub do_anchor_swap: bool,
    pub triangle_lines: u8,
    pub select_num: u16,
    pub select_list: [u16; 8192],
    pub select_index: u16,
    pub select_flag: [u16; 8192],
    pub old_front_xyz: [[f32; 3]; 256],
    pub old_side_xyz: [[f32; 3]; 256],
    pub selection_box_on: bool,
    pub selection_close_type: u8,
    pub selection_box_tl: [f32; 2],
    pub selection_box_br: [f32; 2],
    pub selection_box_min: [f32; 2],
    pub selection_box_max: [f32; 2],
    pub select_move_on: bool,
    pub select_pick_on: bool,
    pub selection_view: u8,
    pub rotation_view: u8,
    pub selection_move: u8,
    pub script_window_w: f32,
    pub script_window_h: f32,
    pub global_gnomify_working_direction_xyz: [f32; 3],
    pub global_rdy_show_joint_numbers: bool,
    pub global_rdy_detail_level: u8,
    /// Yicky thing for helping models in scripts
    pub global_num_bone: u16,
    /// Yicky thing for helping models in scripts
    pub global_bone_data: Ptr,
    pub eye_quad_xy: [[f32; 2]; 4],
    pub eye_frame_quad: [u8; 32],
    pub shadow_mesh_tex_xy: [[[f32; 2]; 5]; 5],
    pub last_triangle_added_data: Ptr,
    pub num_copy_vertex: i32,
    pub num_copy_tex_vertex: i32,
    pub num_copy_triangle: [i32; 4],
    pub render_marked_frame: u16,
    pub original_vertex_angle: [u16; 8192],
    pub global_autoshadow_vertex: u8,
}

impl Default for RenderState {
    fn default() -> Self {
        Self {
            global_render_light_color_rgb: [0; 3],
            global_render_light_offset_xy: [0.0; 2],
            global_bump_char: 0,
            global_bump_abort: false,
            global_billboard_active: 1,
            shadow_texture: [0; 256],
            do_anchor_swap: false,
            triangle_lines: 0,
            select_num: 0,
            select_list: [0; 8192],
            select_index: 0,
            select_flag: [0; 8192],
            old_front_xyz: [[0.0; 3]; 256],
            old_side_xyz: [[0.0; 3]; 256],
            selection_box_on: false,
            selection_close_type: 0,
            selection_box_tl: [0.0; 2],
            selection_box_br: [0.0; 2],
            selection_box_min: [0.0; 2],
            selection_box_max: [0.0; 2],
            select_move_on: false,
            select_pick_on: false,
            selection_view: 0,
            rotation_view: 0,
            selection_move: 0,
            script_window_w: 0.0,
            script_window_h: 0.0,
            global_gnomify_working_direction_xyz: [0.0; 3],
            global_rdy_show_joint_numbers: true,
            global_rdy_detail_level: 0,
            global_num_bone: 0,
            global_bone_data: NULL,
            eye_quad_xy: [[0.0, 0.0], [0.0, 0.5], [0.5, 0.0], [0.5, 0.5]],
            eye_frame_quad: [
                0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 2, 2, 2, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
            shadow_mesh_tex_xy: [[[0.0; 2]; 5]; 5],
            last_triangle_added_data: NULL,
            num_copy_vertex: 0,
            num_copy_tex_vertex: 0,
            num_copy_triangle: [0; 4],
            render_marked_frame: 0,
            original_vertex_angle: [0; 8192],
            global_autoshadow_vertex: 255,
        }
    }
}

impl Game {
    /// This function generates new bone frame data for a given model (skipping first 11 values).
    /// This info is translated and rotated to a world coordinate system, which can be fed into
    /// render_bone_frame() to calculate vertex positions.  Write tells us where to put the new
    /// stuff.  Matrix is a 12 value array like this...
    /// [RightX][RightY][RightZ]  (entries 0 to 2)
    /// [FrontX][FrontY][FrontZ]  (entries 3 to 5)
    /// [ Up X ][ Up Y ][ Up Z ]  (entries 6 to 8)
    /// [OffstX][OffstY][OffstZ]  (entries 9 to 11)
    /// Function returns next place to write data...
    pub fn render_generate_model_world_data(
        &mut self,
        mut data: Ptr,
        mut frame: u16,
        matrix: Ptr,
        mut write: Ptr,
    ) -> Ptr {
        let data_start = data;

        data += 3;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        if frame >= num_bone_frame {
            frame = 0;
        }
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut base_model = self.mem[frame_data + 2];
        frame_data += 11;
        data += base_model as u32 * 20;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);

        base_model_data += 4;
        let num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let mut num_bone = self.mem.u16(base_model_data);
        let mut joint_position_data = frame_data;

        // Calculate new bone normals...  Just rotate, no translation...
        num_bone <<= 1;
        for _i in 0..num_bone {
            self.mem.set_f32(
                write,
                self.mem.f32(joint_position_data) * self.mem.f32(matrix)
                    + self.mem.f32(joint_position_data + 4) * self.mem.f32(matrix + 12)
                    + self.mem.f32(joint_position_data + 8) * self.mem.f32(matrix + 24),
            );
            write += 4;
            self.mem.set_f32(
                write,
                self.mem.f32(joint_position_data) * self.mem.f32(matrix + 4)
                    + self.mem.f32(joint_position_data + 4) * self.mem.f32(matrix + 16)
                    + self.mem.f32(joint_position_data + 8) * self.mem.f32(matrix + 28),
            );
            write += 4;
            self.mem.set_f32(
                write,
                self.mem.f32(joint_position_data) * self.mem.f32(matrix + 8)
                    + self.mem.f32(joint_position_data + 4) * self.mem.f32(matrix + 20)
                    + self.mem.f32(joint_position_data + 8) * self.mem.f32(matrix + 32),
            );
            write += 4;
            joint_position_data += 12;
        }
        // Calculate new joint positions...  Translation and rotation...
        for _i in 0..num_joint {
            self.mem.set_f32(
                write,
                self.mem.f32(joint_position_data) * self.mem.f32(matrix)
                    + self.mem.f32(joint_position_data + 4) * self.mem.f32(matrix + 12)
                    + self.mem.f32(joint_position_data + 8) * self.mem.f32(matrix + 24)
                    + self.mem.f32(matrix + 36),
            );
            write += 4;
            self.mem.set_f32(
                write,
                self.mem.f32(joint_position_data) * self.mem.f32(matrix + 4)
                    + self.mem.f32(joint_position_data + 4) * self.mem.f32(matrix + 16)
                    + self.mem.f32(joint_position_data + 8) * self.mem.f32(matrix + 28)
                    + self.mem.f32(matrix + 40),
            );
            write += 4;
            self.mem.set_f32(
                write,
                self.mem.f32(joint_position_data) * self.mem.f32(matrix + 8)
                    + self.mem.f32(joint_position_data + 4) * self.mem.f32(matrix + 20)
                    + self.mem.f32(joint_position_data + 8) * self.mem.f32(matrix + 32)
                    + self.mem.f32(matrix + 44),
            );
            write += 4;
            joint_position_data += 12;
        }
        // Calculate shadow information...
        frame_data = joint_position_data;
        for _i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
            base_model = self.mem[frame_data]; // really shadow alpha, not base_model
            self.mem[write] = base_model;
            write += 1;
            frame_data += 1;
            if base_model != 0 {
                // Rotate and translate each shadow coordinate...
                for _j in 0..4u16 {
                    self.mem.set_f32(
                        write,
                        self.mem.f32(frame_data) * self.mem.f32(matrix)
                            + self.mem.f32(frame_data + 4) * self.mem.f32(matrix + 12)
                            + self.mem.f32(matrix + 36),
                    );
                    write += 4;
                    self.mem.set_f32(
                        write,
                        self.mem.f32(frame_data) * self.mem.f32(matrix + 4)
                            + self.mem.f32(frame_data + 4) * self.mem.f32(matrix + 16)
                            + self.mem.f32(matrix + 40),
                    );
                    write += 4;
                    frame_data += 8;
                }
            }
        }
        // We should now be able to feed render_bone_frame() our old write value...
        write
    }

    /// This function moves all of the joints, except exempt_joint, to make the bone lengths
    /// match the initial bone lengths.  My shoddy little inverse kinematics routine.
    pub fn render_fix_model_to_bone_length(&mut self, mut data: Ptr, frame: u16, exempt_joint: u16) {
        let stack = self.mem.enter();
        let end_xyz = self.mem.alloca(12); // [f32; 3]
        let data_start = data;

        data += 2;
        data += 1;
        let detail_level: u8 = 0;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            self.mem.leave(stack);
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        data += 12;
        let joint_size_data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let bone_data = self.rdy_read_ptr(data, data_start);

        base_model_data += 4;
        let num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let num_bone = self.mem.u16(base_model_data);
        if num_joint >= MAX_JOINT {
            self.mem.leave(stack);
            return;
        }
        let mut start_xyz: [f32; 3] = [0.0; 3];
        let mut joint: [u16; 2] = [0; 2];
        let mut joint_weight: [f32; 2] = [0.0; 2];
        let mut joint_movement_xyz: [[f32; 3]; 256] = [[0.0; 3]; 256];

        // Figure out bone movement...  Done interatively...
        for _i in 0..20u16 {
            // Clear joint movement vectors
            for j in 0..num_joint {
                joint_movement_xyz[j as usize][X] = 0.0;
                joint_movement_xyz[j as usize][Y] = 0.0;
                joint_movement_xyz[j as usize][Z] = 0.0;
            }

            // Fill in joint movement vectors
            for j in 0..num_bone {
                // Figure out bone/joint coordinates
                joint[0] = self.mem.u16(bone_data + 1 + j as u32 * 9);
                joint[1] = self.mem.u16(bone_data + 3 + j as u32 * 9);
                let desired_length = self.mem.f32(bone_data + 5 + j as u32 * 9);

                start_xyz[X] = self.mem.f32(frame_data + 11 + num_bone as u32 * 24 + joint[0] as u32 * 12);
                start_xyz[Y] = self.mem.f32(frame_data + 11 + 4 + num_bone as u32 * 24 + joint[0] as u32 * 12);
                start_xyz[Z] = self.mem.f32(frame_data + 11 + 8 + num_bone as u32 * 24 + joint[0] as u32 * 12);

                self.mem.set_f32(end_xyz, self.mem.f32(frame_data + 11 + num_bone as u32 * 24 + joint[1] as u32 * 12));
                self.mem.set_f32(
                    end_xyz + 4,
                    self.mem.f32(frame_data + 11 + 4 + num_bone as u32 * 24 + joint[1] as u32 * 12),
                );
                self.mem.set_f32(
                    end_xyz + 8,
                    self.mem.f32(frame_data + 11 + 8 + num_bone as u32 * 24 + joint[1] as u32 * 12),
                );

                // Vector from bone start to bone end to find length...
                self.mem.set_f32(end_xyz, self.mem.f32(end_xyz) - start_xyz[X]);
                self.mem.set_f32(end_xyz + 4, self.mem.f32(end_xyz + 4) - start_xyz[Y]);
                self.mem.set_f32(end_xyz + 8, self.mem.f32(end_xyz + 8) - start_xyz[Z]);
                let mut length = self.vector_length(end_xyz);
                if length < 0.001 {
                    length = 0.001;
                }

                // Figure out the movement...
                length = (length - desired_length) / length;
                self.mem.set_f32(end_xyz, self.mem.f32(end_xyz) * length);
                self.mem.set_f32(end_xyz + 4, self.mem.f32(end_xyz + 4) * length);
                self.mem.set_f32(end_xyz + 8, self.mem.f32(end_xyz + 8) * length);
                if exempt_joint == joint[0] {
                    // Only joint[1] should move
                    joint_movement_xyz[joint[1] as usize][X] = -self.mem.f32(end_xyz);
                    joint_movement_xyz[joint[1] as usize][Y] = -self.mem.f32(end_xyz + 4);
                    joint_movement_xyz[joint[1] as usize][Z] = -self.mem.f32(end_xyz + 8);
                } else if exempt_joint == joint[1] {
                    // Only joint[0] should move
                    joint_movement_xyz[joint[0] as usize][X] = self.mem.f32(end_xyz);
                    joint_movement_xyz[joint[0] as usize][Y] = self.mem.f32(end_xyz + 4);
                    joint_movement_xyz[joint[0] as usize][Z] = self.mem.f32(end_xyz + 8);
                } else {
                    // Split movement according to weight
                    joint_weight[0] = self.mem.f32(joint_size_data + joint[0] as u32 * 4);
                    joint_weight[1] = self.mem.f32(joint_size_data + joint[1] as u32 * 4);
                    if joint_weight[0] < JOINT_COLLISION_SCALE {
                        joint_weight[0] = JOINT_COLLISION_SCALE;
                    }
                    if joint_weight[1] < JOINT_COLLISION_SCALE {
                        joint_weight[1] = JOINT_COLLISION_SCALE;
                    }
                    let total_weight = joint_weight[0] + joint_weight[1];

                    joint_movement_xyz[joint[0] as usize][X] += self.mem.f32(end_xyz) * joint_weight[1] / total_weight;
                    joint_movement_xyz[joint[0] as usize][Y] +=
                        self.mem.f32(end_xyz + 4) * joint_weight[1] / total_weight;
                    joint_movement_xyz[joint[0] as usize][Z] +=
                        self.mem.f32(end_xyz + 8) * joint_weight[1] / total_weight;

                    joint_movement_xyz[joint[1] as usize][X] -= self.mem.f32(end_xyz) * joint_weight[0] / total_weight;
                    joint_movement_xyz[joint[1] as usize][Y] -=
                        self.mem.f32(end_xyz + 4) * joint_weight[0] / total_weight;
                    joint_movement_xyz[joint[1] as usize][Z] -=
                        self.mem.f32(end_xyz + 8) * joint_weight[0] / total_weight;
                }
            }

            // Apply the movement for each joint...
            for j in 0..num_joint {
                self.mem.set_f32(
                    frame_data + 11 + num_bone as u32 * 24 + j as u32 * 12,
                    self.mem.f32(frame_data + 11 + num_bone as u32 * 24 + j as u32 * 12)
                        + (joint_movement_xyz[j as usize][X] * 0.50),
                );
                self.mem.set_f32(
                    frame_data + 11 + num_bone as u32 * 24 + 4 + j as u32 * 12,
                    self.mem.f32(frame_data + 11 + num_bone as u32 * 24 + 4 + j as u32 * 12)
                        + (joint_movement_xyz[j as usize][Y] * 0.50),
                );
                self.mem.set_f32(
                    frame_data + 11 + num_bone as u32 * 24 + 8 + j as u32 * 12,
                    self.mem.f32(frame_data + 11 + num_bone as u32 * 24 + 8 + j as u32 * 12)
                        + (joint_movement_xyz[j as usize][Z] * 0.50),
                );
            }
        }
        self.mem.leave(stack);
    }

    /// This function generates the length of a given bone.  Bone length...
    pub fn render_crunch_bone(&mut self, mut data: Ptr, frame: u16, bone: u16, detail_level: u8) {
        let stack = self.mem.enter();
        let end_xyz = self.mem.alloca(12); // [f32; 3]
        let data_start = data;

        data += 2;
        let num_detail_level = self.mem[data];
        data += 1;
        if detail_level >= num_detail_level {
            self.mem.leave(stack);
            return;
        }
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            self.mem.leave(stack);
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        data += 16;
        let bone_data = self.rdy_read_ptr(data, data_start);

        base_model_data += 6;
        let num_bone = self.mem.u16(base_model_data);
        if bone >= num_bone {
            self.mem.leave(stack);
            return;
        }

        // Figure out bone/joint coordinates
        let bone_name = self.mem[bone_data + bone as u32 * 9];
        let mut start_xyz: [f32; 3] = [0.0; 3];

        let mut joint: [u16; 2] = [0; 2];
        let length: f32 = if bone_name == 0 {
            joint[0] = self.mem.u16(bone_data + 1 + bone as u32 * 9);
            joint[1] = self.mem.u16(bone_data + 3 + bone as u32 * 9);

            start_xyz[X] = self.mem.f32(frame_data + 11 + num_bone as u32 * 24 + joint[0] as u32 * 12);
            start_xyz[Y] = self.mem.f32(frame_data + 11 + 4 + num_bone as u32 * 24 + joint[0] as u32 * 12);
            start_xyz[Z] = self.mem.f32(frame_data + 11 + 8 + num_bone as u32 * 24 + joint[0] as u32 * 12);

            self.mem.set_f32(end_xyz, self.mem.f32(frame_data + 11 + num_bone as u32 * 24 + joint[1] as u32 * 12));
            self.mem
                .set_f32(end_xyz + 4, self.mem.f32(frame_data + 11 + 4 + num_bone as u32 * 24 + joint[1] as u32 * 12));
            self.mem
                .set_f32(end_xyz + 8, self.mem.f32(frame_data + 11 + 8 + num_bone as u32 * 24 + joint[1] as u32 * 12));

            // Vector from bone start to bone end to find length...
            self.mem.set_f32(end_xyz, self.mem.f32(end_xyz) - start_xyz[X]);
            self.mem.set_f32(end_xyz + 4, self.mem.f32(end_xyz + 4) - start_xyz[Y]);
            self.mem.set_f32(end_xyz + 8, self.mem.f32(end_xyz + 8) - start_xyz[Z]);
            self.vector_length(end_xyz)
        } else {
            1.0
        };

        // Write length to RDY data
        self.mem.set_f32(bone_data + 5 + bone as u32 * 9, length);
        self.mem.leave(stack);
    }

    /// This function generates the bone-offset coordinates for a given vertex.
    pub fn render_crunch_vertex(
        &mut self,
        mut data: Ptr,
        frame: u16,
        vertex: u16,
        recalc_weight: bool,
        detail_level: u8,
    ) {
        let data_start = data;

        data += 2;
        let num_detail_level = self.mem[data];
        data += 1;
        if detail_level >= num_detail_level {
            return;
        }
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        data += 16;
        let bone_data = self.rdy_read_ptr(data, data_start);

        let num_vertex = self.mem.u16(base_model_data);
        base_model_data += 6;
        if vertex >= num_vertex {
            return;
        }
        let num_bone = self.mem.u16(base_model_data);
        base_model_data += 2;

        // Skip ahead to the current vertex's data
        let vertex_data = base_model_data + ((vertex as u32) << 6);
        let mut point_xyz: [f32; 3] = [0.0; 3];
        point_xyz[X] = self.mem.f32(vertex_data);
        point_xyz[Y] = self.mem.f32(vertex_data + 4);
        point_xyz[Z] = self.mem.f32(vertex_data + 8);
        let mut bone_binding: [u8; 2] = [0; 2];
        bone_binding[0] = self.mem[vertex_data + 12];
        bone_binding[1] = self.mem[vertex_data + 13];
        let mut start_xyz: [f32; 3] = [0.0; 3];
        let mut end_xyz: [f32; 3] = [0.0; 3];
        let mut height_xyz: [f32; 3] = [0.0; 3];
        let mut front_xyz: [f32; 3] = [0.0; 3];
        let mut side_xyz: [f32; 3] = [0.0; 3];
        let mut height: f32 = 0.0;
        let mut front: f32 = 0.0;
        let mut side: f32 = 0.0;
        let mut joint: [u16; 2] = [0; 2];
        let mut weight: [f32; 2] = [0.0; 2];

        // Crunch for each bone
        for i in 0..2u16 {
            // Figure out bone/joint coordinates
            joint[0] = self.mem.u16(bone_data + 1 + bone_binding[i as usize] as u32 * 9);
            joint[1] = self.mem.u16(bone_data + 3 + bone_binding[i as usize] as u32 * 9);
            start_xyz[X] = self.mem.f32(frame_data + 11 + num_bone as u32 * 24 + joint[0] as u32 * 12);
            start_xyz[Y] = self.mem.f32(frame_data + 11 + 4 + num_bone as u32 * 24 + joint[0] as u32 * 12);
            start_xyz[Z] = self.mem.f32(frame_data + 11 + 8 + num_bone as u32 * 24 + joint[0] as u32 * 12);

            end_xyz[X] = self.mem.f32(frame_data + 11 + num_bone as u32 * 24 + joint[1] as u32 * 12);
            end_xyz[Y] = self.mem.f32(frame_data + 11 + 4 + num_bone as u32 * 24 + joint[1] as u32 * 12);
            end_xyz[Z] = self.mem.f32(frame_data + 11 + 8 + num_bone as u32 * 24 + joint[1] as u32 * 12);

            front_xyz[X] = self.mem.f32(frame_data + 11 + bone_binding[i as usize] as u32 * 24);
            front_xyz[Y] = self.mem.f32(frame_data + 11 + 4 + bone_binding[i as usize] as u32 * 24);
            front_xyz[Z] = self.mem.f32(frame_data + 11 + 8 + bone_binding[i as usize] as u32 * 24);

            side_xyz[X] = self.mem.f32(frame_data + 11 + 12 + bone_binding[i as usize] as u32 * 24);
            side_xyz[Y] = self.mem.f32(frame_data + 11 + 16 + bone_binding[i as usize] as u32 * 24);
            side_xyz[Z] = self.mem.f32(frame_data + 11 + 20 + bone_binding[i as usize] as u32 * 24);

            // Vector from bone start to bone end
            end_xyz[X] -= start_xyz[X];
            end_xyz[Y] -= start_xyz[Y];
            end_xyz[Z] -= start_xyz[Z];

            // Vector from bone start to point
            height_xyz[X] = point_xyz[X] - start_xyz[X];
            height_xyz[Y] = point_xyz[Y] - start_xyz[Y];
            height_xyz[Z] = point_xyz[Z] - start_xyz[Z];

            // Calculate height value
            let length = end_xyz[X] * end_xyz[X] + end_xyz[Y] * end_xyz[Y] + end_xyz[Z] * end_xyz[Z];
            height = end_xyz[X] * height_xyz[X] + end_xyz[Y] * height_xyz[Y] + end_xyz[Z] * height_xyz[Z];
            if length > 0.0 {
                height /= length;
            } else {
                height = 0.0;
            }
            // Calculate the weight for this bone
            if recalc_weight {
                if height < 1.5 && height > -0.5 {
                    weight[i as usize] = 0.5 - height;
                    weight[i as usize] = weight[i as usize].abs();
                    weight[i as usize] = 1.0 - weight[i as usize];
                } else {
                    weight[i as usize] = 0.0;
                }
            }

            // Calculate the height position
            height_xyz[X] = start_xyz[X] + end_xyz[X] * height;
            height_xyz[Y] = start_xyz[Y] + end_xyz[Y] * height;
            height_xyz[Z] = start_xyz[Z] + end_xyz[Z] * height;
            // Calculate vector from height position (along bone) to point
            height_xyz[X] = point_xyz[X] - height_xyz[X];
            height_xyz[Y] = point_xyz[Y] - height_xyz[Y];
            height_xyz[Z] = point_xyz[Z] - height_xyz[Z];
            // Calculate front and side values
            front = front_xyz[X] * height_xyz[X] + front_xyz[Y] * height_xyz[Y] + front_xyz[Z] * height_xyz[Z];
            side = side_xyz[X] * height_xyz[X] + side_xyz[Y] * height_xyz[Y] + side_xyz[Z] * height_xyz[Z];
            // Write the values for the current vertex/bone
            self.mem.set_f32(vertex_data + 27 + ((i as u32) << 2), height);
            self.mem.set_f32(vertex_data + 35 + ((i as u32) << 2), front);
            self.mem.set_f32(vertex_data + 43 + ((i as u32) << 2), side);
        }
        if recalc_weight {
            if weight[0] > 0.98 || weight[1] < 0.02 {
                // Single bone
                self.mem[vertex_data + 14] = self.mem[vertex_data + 14] & 128 | 127;
                // Force full weight, but save anchor bit...  !!!ANCHOR!!!
            } else if weight[1] > 0.98 || weight[0] < 0.02 {
                // Single bone...  Copy second into first...
                self.mem[vertex_data + 14] = self.mem[vertex_data + 14] & 128 | 127; // Force full weight, but save anchor bit...  !!!ANCHOR!!!
                self.mem[vertex_data + 12] = self.mem[vertex_data + 13];
                self.mem.set_f32(vertex_data + 27, height);
                self.mem.set_f32(vertex_data + 35, front);
                self.mem.set_f32(vertex_data + 43, side);
            } else {
                weight[0] = 127.0 * 0.5 * (weight[0] + (1.0 - weight[1]));
                self.mem[vertex_data + 14] = self.mem[vertex_data + 14] & 128 | weight[0] as i32 as u8 & 127;
                // Save anchor bit...  !!!ANCHOR!!!
            }
        }
    }

    /// This function crunches all of the vertices and bones in an RDY file, which needs to be done
    /// before the bone animation system can be put into effect.
    pub fn render_crunch_rdy(&mut self, mut data: Ptr) {
        let data_start = data;
        let mut base_crunched: [bool; 256] = [false; 256];

        // Keep track of which we've crunched
        for i in 0..MAX_BASE_TO_CRUNCH {
            base_crunched[i as usize] = false;
        }

        let start_data = data;
        data += 2;
        let num_detail_level = self.mem[data];
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        for frame in 0..num_bone_frame {
            // Go to the current base model
            let frame_data = self
                .mem
                .u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
            let base_model = self.mem[frame_data + 2];
            if !base_crunched[base_model as usize] {
                // The bone structure is held in the first frame in which a base model is used
                base_crunched[base_model as usize] = true;
                for detail_level in 0..num_detail_level {
                    let mut base_model_data =
                        data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
                    base_model_data = self.rdy_read_ptr(base_model_data, data_start);
                    let num_vertex = self.mem.u16(base_model_data);
                    base_model_data += 6;
                    let num_bone = self.mem.u16(base_model_data);

                    // Do the crunching
                    for i in 0..num_vertex {
                        self.render_crunch_vertex(start_data, frame, i, false, detail_level);
                    }
                    for i in 0..num_bone {
                        self.render_crunch_bone(start_data, frame, i, detail_level);
                    }
                }
            }
        }
    }

    /// This function crunches all of the vertex data for all of the RDY files...
    /// Mask lets me say if I don't really want all of the files...  Seems to do
    /// bad things if crunched multiple times (?)...
    pub fn render_crunch_all(&mut self, mask: u8) {
        let stack = self.mem.enter();
        let filename = self.mem.alloca(9); // [u8; 9]

        // Go through each file in the index
        log!("INFO:   Crunching RDY files...");
        let mut filetype: u8;
        for i in 0..self.datafile.sdf_num_files {
            let index = self.datafile.sdf_index + ((i as u32) << 4);

            // Check the type of file to decompress, then hand off to a subroutine...
            if self.mem[index + 4] & mask != 0 {
                filetype = self.sdf_get_filename(i, filename);
                if filetype == SDF_FILE_IS_RDY {
                    let file_start = self.sdf_index_get_data(index);
                    self.render_crunch_rdy(file_start);
                }
            }
        }
        self.mem.leave(stack);
    }

    /// Adds an item to the selection list...
    pub fn select_add(&mut self, item: u16, item_xyz: Ptr) {
        if self.render.select_num < MAX_SELECT {
            self.render.select_list[self.render.select_num as usize] = item;
            self.mem.set_f32(SELECT_XYZ + self.render.select_num as u32 * 12, self.mem.f32(item_xyz));
            self.mem.set_f32(SELECT_XYZ + self.render.select_num as u32 * 12 + 4, self.mem.f32(item_xyz + 4));
            self.mem.set_f32(SELECT_XYZ + self.render.select_num as u32 * 12 + 8, self.mem.f32(item_xyz + 8));
            self.mem.set_u32(SELECT_DATA + self.render.select_num as u32 * 4, item_xyz);
            self.render.select_num += 1;
        }
    }

    /// Returns TRUE if the given item has already been added to the selection list.
    /// Also sets select_index to the index of that item.
    pub fn select_inlist(&mut self, item: u16) -> bool {
        for i in 0..self.render.select_num {
            if self.render.select_list[i as usize] == item {
                self.render.select_index = i;
                return true;
            }
        }
        self.render.select_index = 0;
        false
    }

    /// Removes an item from the selection list
    pub fn select_remove(&mut self, mut item: u16) {
        if item < self.render.select_num {
            while (item as i32) < self.render.select_num as i32 - 1 {
                self.render.select_list[item as usize] = self.render.select_list[item as usize + 1];
                self.mem.set_f32(SELECT_XYZ + item as u32 * 12, self.mem.f32(SELECT_XYZ + item as u32 * 12 + 12));
                self.mem
                    .set_f32(SELECT_XYZ + item as u32 * 12 + 4, self.mem.f32(SELECT_XYZ + item as u32 * 12 + 12 + 4));
                self.mem
                    .set_f32(SELECT_XYZ + item as u32 * 12 + 8, self.mem.f32(SELECT_XYZ + item as u32 * 12 + 12 + 8));
                self.mem.set_u32(SELECT_DATA + item as u32 * 4, self.mem.u32(SELECT_DATA + item as u32 * 4 + 4));
                item += 1;
            }
            self.render.select_num -= 1;
        }
    }

    /// Reloads xyz values from actual data
    pub fn select_update_xyz(&mut self) {
        for i in 0..self.render.select_num {
            self.mem.set_f32(SELECT_XYZ + i as u32 * 12, self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4)));
            self.mem
                .set_f32(SELECT_XYZ + i as u32 * 12 + 4, self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4) + 4));
            self.mem
                .set_f32(SELECT_XYZ + i as u32 * 12 + 8, self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4) + 8));
        }
    }

    /// Reloads xy values from actual data
    pub fn select_update_xy(&mut self) {
        for i in 0..self.render.select_num {
            self.mem.set_f32(SELECT_XYZ + i as u32 * 12, self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4)));
            self.mem
                .set_f32(SELECT_XYZ + i as u32 * 12 + 4, self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4) + 4));
        }
    }

    /// This function flags the selected vertices as being hidden, or unhides all vertices,
    /// depending on the value of do_hide...  Joints and other data may not be selected, only
    /// vertices...
    pub fn hide_vertices(&mut self, mut data: Ptr, frame: u16, do_hide: u8) {
        let data_start = data;

        if do_hide != 0 {
            // Hide 'em...
            for i in 0..self.render.select_num {
                let at = self.mem.u32(SELECT_DATA + i as u32 * 4) + 63;
                self.mem[at] = 1;
            }
            {
                self.render.select_num = 0;
            }
        } else {
            // Unhide 'em
            data += 3;
            let num_base_model = self.mem[data];
            data += 3;
            data += 256;
            data += MAX_DDD_SHADOW_TEXTURE;

            // Go to the current base model
            let frame_data = self
                .mem
                .u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
            let base_model = self.mem[frame_data + 2];
            data += base_model as u32 * 20;
            let mut base_model_data = self.rdy_read_ptr(data, data_start);
            let num_vertex = self.mem.u16(base_model_data);
            base_model_data += 8;

            for _i in 0..num_vertex {
                self.mem[base_model_data + 63] = 0;
                base_model_data += 64;
            }
        }
    }

    /// This function rotates every bone that has both joints selected around its central
    /// axis.  Rotation of 0 means no rotation.  It makes a backup of the old rotation
    /// components, so the function can be undone, if undo_rotation is TRUE.
    pub fn render_rotate_bones(&mut self, mut data: Ptr, frame: u16, rotation: i8, undo_rotation: bool) {
        let data_start = data;

        data += 2;
        data += 1;
        let detail_level: u8 = 0;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        data += 16;
        let mut bone_data = self.rdy_read_ptr(data, data_start);

        base_model_data += 4;
        base_model_data += 2;
        let num_bone = self.mem.u16(base_model_data);
        frame_data += 11;

        if !undo_rotation {
            // Go through each bone, looking for selected joints...
            let frotation = rotation as f32 * 2.0 * PI / 256.0;
            let frotsin = sin(frotation);
            let frotcos = cos(frotation);
            for i in 0..num_bone {
                // Save the old data for an undo...
                self.render.old_front_xyz[i as usize][X] = self.mem.f32(frame_data);
                frame_data += 4;
                self.render.old_front_xyz[i as usize][Y] = self.mem.f32(frame_data);
                frame_data += 4;
                self.render.old_front_xyz[i as usize][Z] = self.mem.f32(frame_data);
                frame_data += 4;
                self.render.old_side_xyz[i as usize][X] = self.mem.f32(frame_data);
                frame_data += 4;
                self.render.old_side_xyz[i as usize][Y] = self.mem.f32(frame_data);
                frame_data += 4;
                self.render.old_side_xyz[i as usize][Z] = self.mem.f32(frame_data);
                frame_data += 4;

                // Is this a selected bone?
                if self.select_inlist(self.mem.u16(bone_data + 1)) && self.select_inlist(self.mem.u16(bone_data + 3)) {
                    // Generate new bone normals...
                    frame_data -= 24;
                    self.mem.set_f32(
                        frame_data,
                        self.render.old_front_xyz[i as usize][X] * frotcos
                            + self.render.old_side_xyz[i as usize][X] * frotsin,
                    );
                    frame_data += 4;
                    self.mem.set_f32(
                        frame_data,
                        self.render.old_front_xyz[i as usize][Y] * frotcos
                            + self.render.old_side_xyz[i as usize][Y] * frotsin,
                    );
                    frame_data += 4;
                    self.mem.set_f32(
                        frame_data,
                        self.render.old_front_xyz[i as usize][Z] * frotcos
                            + self.render.old_side_xyz[i as usize][Z] * frotsin,
                    );
                    frame_data += 4;
                    self.mem.set_f32(
                        frame_data,
                        -self.render.old_front_xyz[i as usize][X] * frotsin
                            + self.render.old_side_xyz[i as usize][X] * frotcos,
                    );
                    frame_data += 4;
                    self.mem.set_f32(
                        frame_data,
                        -self.render.old_front_xyz[i as usize][Y] * frotsin
                            + self.render.old_side_xyz[i as usize][Y] * frotcos,
                    );
                    frame_data += 4;
                    self.mem.set_f32(
                        frame_data,
                        -self.render.old_front_xyz[i as usize][Z] * frotsin
                            + self.render.old_side_xyz[i as usize][Z] * frotcos,
                    );
                    frame_data += 4;
                }
                bone_data += 9;
            }
        } else {
            // Go through each bone, restoring the old data...
            for i in 0..num_bone {
                // Save the old data for an undo...
                self.mem.set_f32(frame_data, self.render.old_front_xyz[i as usize][X]);
                frame_data += 4;
                self.mem.set_f32(frame_data, self.render.old_front_xyz[i as usize][Y]);
                frame_data += 4;
                self.mem.set_f32(frame_data, self.render.old_front_xyz[i as usize][Z]);
                frame_data += 4;
                self.mem.set_f32(frame_data, self.render.old_side_xyz[i as usize][X]);
                frame_data += 4;
                self.mem.set_f32(frame_data, self.render.old_side_xyz[i as usize][Y]);
                frame_data += 4;
                self.mem.set_f32(frame_data, self.render.old_side_xyz[i as usize][Z]);
                frame_data += 4;
            }
        }
    }

    /// This function draws the selection box
    /// Check size...
    pub fn render_box(&mut self) {
        // Check size...
        self.render.selection_box_br[X] =
            self.render.selection_box_br[X].max(self.render.selection_box_min[X]).min(self.render.selection_box_max[X]);
        self.render.selection_box_br[Y] =
            self.render.selection_box_br[Y].max(self.render.selection_box_min[Y]).min(self.render.selection_box_max[Y]);

        // Draw it
        display_texture_off();
        self.display_color(YELLOW);

        display_start_line();
        display_vertex_xyz(self.render.selection_box_tl[X], self.render.selection_box_tl[Y], 0.0);
        display_vertex_xyz(self.render.selection_box_br[X], self.render.selection_box_tl[Y], 0.0);
        display_end();

        display_start_line();
        display_vertex_xyz(self.render.selection_box_br[X], self.render.selection_box_tl[Y], 0.0);
        display_vertex_xyz(self.render.selection_box_br[X], self.render.selection_box_br[Y], 0.0);
        display_end();

        display_start_line();
        display_vertex_xyz(self.render.selection_box_br[X], self.render.selection_box_br[Y], 0.0);
        display_vertex_xyz(self.render.selection_box_tl[X], self.render.selection_box_br[Y], 0.0);
        display_end();

        display_start_line();
        display_vertex_xyz(self.render.selection_box_tl[X], self.render.selection_box_br[Y], 0.0);
        display_vertex_xyz(self.render.selection_box_tl[X], self.render.selection_box_tl[Y], 0.0);
        display_end();

        display_texture_on();
    }

    /// This function gets the model coordinates of an onscreen point, based on the current
    /// model matrix.  Only works in ortho mode.
    pub fn render_get_point_xyz(&mut self, mut x: f32, mut y: f32) -> Option<(f32, f32, f32)> {
        let stack = self.mem.enter();
        let temp_matrix = self.mem.alloca(64); // [f32; 16]
        let mut x_spot = Default::default();
        let mut y_spot = Default::default();
        let mut z_spot = Default::default();

        if x > self.script.script_window_x
            && y > self.script.script_window_y
            && x < self.script.script_window_x + self.render.script_window_w
            && y < self.script.script_window_y + self.render.script_window_h
        {
            self.gl_get_matrix(gl::MODELVIEW_MATRIX, temp_matrix);
            x -= self.script.script_window_x;
            y -= self.script.script_window_y;
            x /= self.render.script_window_w;
            y /= self.render.script_window_h;
            x = (x - 0.5) * 4.0; // Assume -2 to 2 ortho
            y = (y - 0.5) * -4.0; // Assume -2 to 2 ortho
            if self.render.selection_view == VIEW_TOP_XY {
                x = (x - self.mem.f32(temp_matrix + 48)) / self.mem.f32(temp_matrix);
                y = (y - self.mem.f32(temp_matrix + 52)) / self.mem.f32(temp_matrix + 20);
                x_spot = x;
                y_spot = y;
                z_spot = 0.0;
            }
            if self.render.selection_view == VIEW_SIDE_YZ {
                x = (self.mem.f32(temp_matrix + 48) - x) / self.mem.f32(temp_matrix + 36);
                y = (y - self.mem.f32(temp_matrix + 52)) / self.mem.f32(temp_matrix + 8);
                x_spot = 0.0;
                y_spot = x;
                z_spot = y;
            }
            if self.render.selection_view == VIEW_FRONT_XZ {
                x = (x - self.mem.f32(temp_matrix + 48)) / self.mem.f32(temp_matrix);
                y = (y - self.mem.f32(temp_matrix + 52)) / self.mem.f32(temp_matrix + 24);
                x_spot = x;
                y_spot = 0.0;
                z_spot = y;
            }
            self.mem.leave(stack);
            return Some((x_spot, y_spot, z_spot));
        }
        self.mem.leave(stack);
        None
    }

    /// This function moves vertices and joints and stuff around in an RDY model
    pub fn render_model_move(&mut self) {
        let mut rotate_matrix: [f32; 9] = [0.0; 9];

        // Move, Rotate, or Scale selected vertices...
        if self.render.selection_move == MOVE_MODE_ROTATE {
            // Build the rotation matrix...
            let mut x = self.mem.f32(SELECT_OFFSET_XYZ) - self.mem.f32(SELECT_CENTER_XYZ);
            let mut y = self.mem.f32(SELECT_OFFSET_XYZ + 4) - self.mem.f32(SELECT_CENTER_XYZ + 4);
            let mut z = self.mem.f32(SELECT_OFFSET_XYZ + 8) - self.mem.f32(SELECT_CENTER_XYZ + 8);
            if self.render.rotation_view == VIEW_TOP_XY {
                z = 0.0;
            } else if self.render.rotation_view == VIEW_FRONT_XZ {
                y = 0.0;
            } else if self.render.rotation_view == VIEW_SIDE_YZ {
                x = 0.0;
            }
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
                z /= distance;
                if self.render.rotation_view == VIEW_TOP_XY {
                    // Rotation in XY plane (top)
                    rotate_matrix[0] = y;
                    rotate_matrix[3] = x;
                    rotate_matrix[1] = -x;
                    rotate_matrix[4] = y;
                    self.mem.set_str(
                        DEBUG_STRING,
                        &format!("Rotation = {:.6}", f64::atan2(-(x as f64), y as f64) * 57.29577502),
                    );
                } else if self.render.rotation_view == VIEW_FRONT_XZ {
                    // Rotation in XZ plane (front)
                    rotate_matrix[0] = -z;
                    rotate_matrix[6] = -x;
                    rotate_matrix[2] = x;
                    rotate_matrix[8] = -z;
                    self.mem.set_str(
                        DEBUG_STRING,
                        &format!("Rotation = {:.6}", -f64::atan2(x as f64, -(z as f64)) * 57.29577502),
                    );
                } else if self.render.rotation_view == VIEW_SIDE_YZ {
                    // Rotation in YZ plane (side)
                    rotate_matrix[4] = -z;
                    rotate_matrix[7] = -y;
                    rotate_matrix[5] = y;
                    rotate_matrix[8] = -z;
                    self.mem.set_str(
                        DEBUG_STRING,
                        &format!("Rotation = {:.6}", f64::atan2(y as f64, -(z as f64)) * 57.29577502),
                    );
                }
            } else {
                return;
            }
        }

        if self.input.key_down[SCANCODE_LSHIFT] || self.input.key_down[SCANCODE_RSHIFT] {
            if self.render.rotation_view == VIEW_TOP_XY {
                self.mem.set_f32(SELECT_OFFSET_XYZ + 4, self.mem.f32(SELECT_CENTER_XYZ + 4));
                self.mem.set_str(
                    NAME_STRING,
                    &format!("Offset X == {:.6}", self.mem.f32(SELECT_OFFSET_XYZ) - self.mem.f32(SELECT_CENTER_XYZ)),
                );
            } else if self.render.rotation_view == VIEW_FRONT_XZ {
                self.mem.set_f32(SELECT_OFFSET_XYZ, self.mem.f32(SELECT_CENTER_XYZ));
                self.mem.set_str(
                    NAME_STRING,
                    &format!(
                        "Offset Z == {:.6}",
                        self.mem.f32(SELECT_OFFSET_XYZ + 8) - self.mem.f32(SELECT_CENTER_XYZ + 8)
                    ),
                );
            } else if self.render.rotation_view == VIEW_SIDE_YZ {
                self.mem.set_f32(SELECT_OFFSET_XYZ + 8, self.mem.f32(SELECT_CENTER_XYZ + 8));
                self.mem.set_str(
                    NAME_STRING,
                    &format!(
                        "Offset Y == {:.6}",
                        self.mem.f32(SELECT_OFFSET_XYZ + 4) - self.mem.f32(SELECT_CENTER_XYZ + 4)
                    ),
                );
            }
        }

        for index in 0..self.render.select_num {
            let mut x = self.mem.f32(SELECT_XYZ + index as u32 * 12);
            let mut y = self.mem.f32(SELECT_XYZ + index as u32 * 12 + 4);
            let mut z = self.mem.f32(SELECT_XYZ + index as u32 * 12 + 8);

            if self.render.selection_move == MOVE_MODE_MOVE {
                // Translation
                x += self.mem.f32(SELECT_OFFSET_XYZ) - self.mem.f32(SELECT_CENTER_XYZ);
                y += self.mem.f32(SELECT_OFFSET_XYZ + 4) - self.mem.f32(SELECT_CENTER_XYZ + 4);
                z += self.mem.f32(SELECT_OFFSET_XYZ + 8) - self.mem.f32(SELECT_CENTER_XYZ + 8);
            } else if self.render.selection_move == MOVE_MODE_SCALE {
                // Scaling
                x = (x - self.mem.f32(SELECT_CENTER_XYZ))
                    * (1.0 + self.mem.f32(SELECT_OFFSET_XYZ) - self.mem.f32(SELECT_CENTER_XYZ))
                    + self.mem.f32(SELECT_CENTER_XYZ);
                y = (y - self.mem.f32(SELECT_CENTER_XYZ + 4))
                    * (1.0 + self.mem.f32(SELECT_OFFSET_XYZ + 4) - self.mem.f32(SELECT_CENTER_XYZ + 4))
                    + self.mem.f32(SELECT_CENTER_XYZ + 4);
                z = (z - self.mem.f32(SELECT_CENTER_XYZ + 8))
                    * (1.0 + self.mem.f32(SELECT_OFFSET_XYZ + 8) - self.mem.f32(SELECT_CENTER_XYZ + 8))
                    + self.mem.f32(SELECT_CENTER_XYZ + 8);
            } else if self.render.selection_move == MOVE_MODE_ROTATE {
                // Rotation
                x -= self.mem.f32(SELECT_CENTER_XYZ);
                y -= self.mem.f32(SELECT_CENTER_XYZ + 4);
                z -= self.mem.f32(SELECT_CENTER_XYZ + 8);
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + index as u32 * 4),
                    x * rotate_matrix[0] + y * rotate_matrix[3] + z * rotate_matrix[6],
                );
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + index as u32 * 4) + 4,
                    x * rotate_matrix[1] + y * rotate_matrix[4] + z * rotate_matrix[7],
                );
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + index as u32 * 4) + 8,
                    x * rotate_matrix[2] + y * rotate_matrix[5] + z * rotate_matrix[8],
                );
                x = self.mem.f32(self.mem.u32(SELECT_DATA + index as u32 * 4));
                y = self.mem.f32(self.mem.u32(SELECT_DATA + index as u32 * 4) + 4);
                z = self.mem.f32(self.mem.u32(SELECT_DATA + index as u32 * 4) + 8);
                x += self.mem.f32(SELECT_CENTER_XYZ);
                y += self.mem.f32(SELECT_CENTER_XYZ + 4);
                z += self.mem.f32(SELECT_CENTER_XYZ + 8);
            }

            // Save
            self.mem.set_f32(self.mem.u32(SELECT_DATA + index as u32 * 4), x);
            self.mem.set_f32(self.mem.u32(SELECT_DATA + index as u32 * 4) + 4, y);
            self.mem.set_f32(self.mem.u32(SELECT_DATA + index as u32 * 4) + 8, z);
        }
    }

    /// This function moves tex vertices around in an RDY model
    pub fn render_tex_move(&mut self, limit: bool) {
        let mut rotate_matrix: [f32; 9] = [0.0; 9];

        // Move, Rotate, or Scale selected vertices...
        if self.render.selection_move == MOVE_MODE_ROTATE {
            // Build the rotation matrix...
            let mut x = self.mem.f32(SELECT_OFFSET_XYZ) - self.mem.f32(SELECT_CENTER_XYZ);
            let mut y = self.mem.f32(SELECT_OFFSET_XYZ + 4) - self.mem.f32(SELECT_CENTER_XYZ + 4);
            let distance = sqrt(x * x + y * y);
            if distance > 0.0001 {
                // Rotation in XY plane (top)
                x /= distance;
                y /= distance;
                rotate_matrix[0] = y;
                rotate_matrix[3] = x;
                rotate_matrix[1] = -x;
                rotate_matrix[4] = y;
            } else {
                return;
            }
        }

        for index in 0..self.render.select_num {
            let mut x = self.mem.f32(SELECT_XYZ + index as u32 * 12);
            let mut y = self.mem.f32(SELECT_XYZ + index as u32 * 12 + 4);

            if self.render.selection_move == MOVE_MODE_MOVE {
                // Translation
                x += self.mem.f32(SELECT_OFFSET_XYZ) - self.mem.f32(SELECT_CENTER_XYZ);
                y += self.mem.f32(SELECT_OFFSET_XYZ + 4) - self.mem.f32(SELECT_CENTER_XYZ + 4);
            } else if self.render.selection_move == MOVE_MODE_SCALE {
                // Scaling
                x -= self.mem.f32(SELECT_CENTER_XYZ);
                y -= self.mem.f32(SELECT_CENTER_XYZ + 4);
                if limit {
                    x *= 1.0 + (self.mem.f32(SELECT_OFFSET_XYZ) - self.mem.f32(SELECT_CENTER_XYZ)) * 4.0;
                    y *= 1.0 + (self.mem.f32(SELECT_OFFSET_XYZ + 4) - self.mem.f32(SELECT_CENTER_XYZ + 4)) * 4.0;
                } else {
                    x *= 1.0 + (self.mem.f32(SELECT_OFFSET_XYZ) - self.mem.f32(SELECT_CENTER_XYZ));
                    y *= 1.0 + (self.mem.f32(SELECT_OFFSET_XYZ + 4) - self.mem.f32(SELECT_CENTER_XYZ + 4));
                }
                x += self.mem.f32(SELECT_CENTER_XYZ);
                y += self.mem.f32(SELECT_CENTER_XYZ + 4);
            } else if self.render.selection_move == MOVE_MODE_ROTATE {
                // Rotation
                x -= self.mem.f32(SELECT_CENTER_XYZ);
                y -= self.mem.f32(SELECT_CENTER_XYZ + 4);
                self.mem
                    .set_f32(self.mem.u32(SELECT_DATA + index as u32 * 4), x * rotate_matrix[0] + y * rotate_matrix[3]);
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + index as u32 * 4) + 4,
                    x * rotate_matrix[1] + y * rotate_matrix[4],
                );
                x = self.mem.f32(self.mem.u32(SELECT_DATA + index as u32 * 4));
                y = self.mem.f32(self.mem.u32(SELECT_DATA + index as u32 * 4) + 4);
                x += self.mem.f32(SELECT_CENTER_XYZ);
                y += self.mem.f32(SELECT_CENTER_XYZ + 4);
            }

            // Save
            if limit {
                if x > 1.0 {
                    x = 1.0;
                }
                if x < 0.0 {
                    x = 0.0;
                }
                if y > 1.0 {
                    y = 1.0;
                }
                if y < 0.0 {
                    y = 0.0;
                }
            }
            self.mem.set_f32(self.mem.u32(SELECT_DATA + index as u32 * 4), x);
            self.mem.set_f32(self.mem.u32(SELECT_DATA + index as u32 * 4) + 4, y);
        }
    }

    /// This function fills in the shadow_texture table
    pub fn setup_shadow(&mut self) {
        // Clear out the table
        log!("INFO:   Setting up the shadow texture...");
        for i in 0..MAX_SHADOW_TEXTURE {
            self.render.shadow_texture[i as usize] = 0;
        }

        // Fill in the table
        let mut i: i32 = 0;
        if self.sdf_open("SHADOW.TXT") {
            while self.sdf_read_line() && i < MAX_SHADOW_TEXTURE {
                // Check for a file...
                if self.src_read_token(TOKEN_BUFFER) {
                    if self.mem[TOKEN_BUFFER] == b'-' || self.mem[TOKEN_BUFFER] == b'=' {
                        self.src_read_token(TOKEN_BUFFER + 1);
                    }
                    let mut data = self.sdf_find_index(TOKEN_BUFFER);
                    let mut value: u32 = 0;
                    if data != NULL {
                        data = self.sdf_index_get_data(data);
                        value = self.mem.u32(data + 2);
                    }
                    self.render.shadow_texture[i as usize] = value;
                    i += 1;
                }
            }
        }
    }

    /// This function generates vertex positions and normals, based on bone positions.
    /// Current_frame_data starts with bone information (skips first 11 values of RDY bone frame)...
    pub fn render_bone_frame(&mut self, mut base_model_data: Ptr, bone_data: Ptr, current_frame_data: Ptr) {
        let stack = self.mem.enter();
        let height_xyz = self.mem.alloca(12); // [f32; 3]
        let cross_xyz = self.mem.alloca(12); // [f32; 3]

        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!  Optimize this!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!
        let num_vertex = self.mem.u16(base_model_data);
        base_model_data += 6;
        let num_bone = self.mem.u16(base_model_data);
        base_model_data += 2;
        let joint_data = current_frame_data + ((num_bone as u32) << 3) + ((num_bone as u32) << 4);
        let mut height: f32;
        let mut front: f32;
        let mut side: f32;
        let mut bone_binding: [u8; 2] = [0; 2];
        for _i in 0..num_vertex {
            let vertex_xyz = base_model_data;
            base_model_data += 12;
            bone_binding[0] = self.mem[base_model_data];
            base_model_data += 1;
            bone_binding[1] = self.mem[base_model_data];
            base_model_data += 1;
            let mut bone_weight = self.mem[base_model_data];
            base_model_data += 1;
            let normal_xyz = base_model_data;
            base_model_data += 12;

            self.mem.set_f32(vertex_xyz, 0.0);
            self.mem.set_f32(vertex_xyz + 4, 0.0);
            self.mem.set_f32(vertex_xyz + 8, 0.0);
            let mut scalars = base_model_data;

            if bone_weight & 128 != 0 && (!DEVTOOL || self.render.global_billboard_active != 0) {
                // Anchor flag is set...  Do billboard style vertex coordinates...  !!!ANCHOR!!!
                bone_weight <<= 1; // Get rid of anchor flag...  !!!ANCHOR!!!

                self.mem.set_f32(normal_xyz, 1.0);
                self.mem.set_f32(normal_xyz + 4, 0.0);
                self.mem.set_f32(normal_xyz + 8, 0.0);

                for j in 0..2u8 {
                    let mut joint = self.mem.u16(
                        bone_data + ((bone_binding[j as usize] as u32) << 3) + bone_binding[j as usize] as u32 + 1,
                    );
                    let start_xyz = joint_data + ((joint as u32) << 1) * 4 + joint as u32 * 4;
                    joint = self.mem.u16(
                        bone_data + ((bone_binding[j as usize] as u32) << 3) + bone_binding[j as usize] as u32 + 3,
                    );
                    let end_xyz = joint_data + ((joint as u32) << 1) * 4 + joint as u32 * 4;
                    self.mem.set_f32(height_xyz, self.mem.f32(end_xyz) - self.mem.f32(start_xyz));
                    self.mem.set_f32(height_xyz + 4, self.mem.f32(end_xyz + 4) - self.mem.f32(start_xyz + 4));
                    self.mem.set_f32(height_xyz + 8, self.mem.f32(end_xyz + 8) - self.mem.f32(start_xyz + 8));
                    height = self.mem.f32(scalars);
                    front = self.mem.f32(scalars + 16);
                    scalars += 4;

                    // Normalize the vector...
                    self.cross_product(CAMERA_FORE_XYZ, height_xyz, cross_xyz);
                    side = self.mem.f32(
                        bone_data + ((bone_binding[j as usize] as u32) << 3) + bone_binding[j as usize] as u32 + 5,
                    );
                    side -= 0.5
                        * (self.mem.f32(CAMERA_FORE_XYZ) * self.mem.f32(height_xyz)
                            + self.mem.f32(CAMERA_FORE_XYZ + 4) * self.mem.f32(height_xyz + 4)
                            + self.mem.f32(CAMERA_FORE_XYZ + 8) * self.mem.f32(height_xyz + 8));
                    self.mem.set_f32(cross_xyz, self.mem.f32(cross_xyz) / side);
                    self.mem.set_f32(cross_xyz + 4, self.mem.f32(cross_xyz + 4) / side);
                    self.mem.set_f32(cross_xyz + 8, self.mem.f32(cross_xyz + 8) / side);

                    self.mem.set_f32(
                        vertex_xyz,
                        self.mem.f32(vertex_xyz)
                            + ((self.mem.f32(start_xyz)
                                + self.mem.f32(height_xyz) * height
                                + self.mem.f32(cross_xyz) * front)
                                * bone_weight as f32),
                    );
                    self.mem.set_f32(
                        vertex_xyz + 4,
                        self.mem.f32(vertex_xyz + 4)
                            + ((self.mem.f32(start_xyz + 4)
                                + self.mem.f32(height_xyz + 4) * height
                                + self.mem.f32(cross_xyz + 4) * front)
                                * bone_weight as f32),
                    );
                    self.mem.set_f32(
                        vertex_xyz + 8,
                        self.mem.f32(vertex_xyz + 8)
                            + ((self.mem.f32(start_xyz + 8)
                                + self.mem.f32(height_xyz + 8) * height
                                + self.mem.f32(cross_xyz + 8) * front)
                                * bone_weight as f32),
                    );
                    bone_weight = 255 - bone_weight;
                }
                // Divide by 255 to correct for bone_weight
                self.mem.set_f32(vertex_xyz, self.mem.f32(vertex_xyz) * DIVIDE_BY_255);
                self.mem.set_f32(vertex_xyz + 4, self.mem.f32(vertex_xyz + 4) * DIVIDE_BY_255);
                self.mem.set_f32(vertex_xyz + 8, self.mem.f32(vertex_xyz + 8) * DIVIDE_BY_255);
                base_model_data += 37;
            } else {
                // Anchor flag is not set...  Do normal vertex coordinates...
                bone_weight <<= 1; // Get rid of anchor flag...  !!!ANCHOR!!!
                for j in 0..2u8 {
                    let front_xyz = current_frame_data
                        + ((bone_binding[j as usize] as u32) << 4)
                        + ((bone_binding[j as usize] as u32) << 3);
                    let side_xyz = front_xyz + 12;
                    let mut joint = self.mem.u16(
                        bone_data + ((bone_binding[j as usize] as u32) << 3) + bone_binding[j as usize] as u32 + 1,
                    );
                    let start_xyz = joint_data + ((joint as u32) << 1) * 4 + joint as u32 * 4;
                    joint = self.mem.u16(
                        bone_data + ((bone_binding[j as usize] as u32) << 3) + bone_binding[j as usize] as u32 + 3,
                    );
                    let end_xyz = joint_data + ((joint as u32) << 1) * 4 + joint as u32 * 4;
                    self.mem.set_f32(height_xyz, self.mem.f32(end_xyz) - self.mem.f32(start_xyz));
                    self.mem.set_f32(height_xyz + 4, self.mem.f32(end_xyz + 4) - self.mem.f32(start_xyz + 4));
                    self.mem.set_f32(height_xyz + 8, self.mem.f32(end_xyz + 8) - self.mem.f32(start_xyz + 8));
                    if j == 0 {
                        height = self.mem.f32(scalars + 24);
                        front = self.mem.f32(scalars + 28);
                        side = self.mem.f32(scalars + 32);
                        self.mem.set_f32(
                            normal_xyz,
                            self.mem.f32(height_xyz) * height
                                + self.mem.f32(front_xyz) * front
                                + self.mem.f32(side_xyz) * side,
                        );
                        self.mem.set_f32(
                            normal_xyz + 4,
                            self.mem.f32(height_xyz + 4) * height
                                + self.mem.f32(front_xyz + 4) * front
                                + self.mem.f32(side_xyz + 4) * side,
                        );
                        self.mem.set_f32(
                            normal_xyz + 8,
                            self.mem.f32(height_xyz + 8) * height
                                + self.mem.f32(front_xyz + 8) * front
                                + self.mem.f32(side_xyz + 8) * side,
                        );
                    }

                    height = self.mem.f32(scalars);
                    front = self.mem.f32(scalars + 8);
                    side = self.mem.f32(scalars + 16);
                    scalars += 4;

                    self.mem.set_f32(
                        vertex_xyz,
                        self.mem.f32(vertex_xyz)
                            + ((self.mem.f32(start_xyz)
                                + self.mem.f32(height_xyz) * height
                                + self.mem.f32(front_xyz) * front
                                + self.mem.f32(side_xyz) * side)
                                * bone_weight as f32),
                    );
                    self.mem.set_f32(
                        vertex_xyz + 4,
                        self.mem.f32(vertex_xyz + 4)
                            + ((self.mem.f32(start_xyz + 4)
                                + self.mem.f32(height_xyz + 4) * height
                                + self.mem.f32(front_xyz + 4) * front
                                + self.mem.f32(side_xyz + 4) * side)
                                * bone_weight as f32),
                    );
                    self.mem.set_f32(
                        vertex_xyz + 8,
                        self.mem.f32(vertex_xyz + 8)
                            + ((self.mem.f32(start_xyz + 8)
                                + self.mem.f32(height_xyz + 8) * height
                                + self.mem.f32(front_xyz + 8) * front
                                + self.mem.f32(side_xyz + 8) * side)
                                * bone_weight as f32),
                    );
                    bone_weight = 255 - bone_weight;
                }
                // Divide by 255 to correct for bone_weight
                self.mem.set_f32(vertex_xyz, self.mem.f32(vertex_xyz) * DIVIDE_BY_255);
                self.mem.set_f32(vertex_xyz + 4, self.mem.f32(vertex_xyz + 4) * DIVIDE_BY_255);
                self.mem.set_f32(vertex_xyz + 8, self.mem.f32(vertex_xyz + 8) * DIVIDE_BY_255);
                base_model_data += 37;
            }
        }
        self.mem.leave(stack);
    }

    /// This function regenerates bone normals, for when the joints move around...
    pub fn render_generate_bone_normals(&mut self, mut data: Ptr, frame: u16) {
        let stack = self.mem.enter();
        let bone_xyz = self.mem.alloca(12); // [f32; 3]
        let new_front_xyz = self.mem.alloca(12); // [f32; 3]
        let new_side_xyz = self.mem.alloca(12); // [f32; 3]
        let data_start = data;

        data += 3;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            self.mem.leave(stack);
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;

        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut bone_data = self.rdy_read_ptr(data, data_start);
        let num_bone = self.mem.u16(bone_data + 6);
        bone_data = self.rdy_read_ptr(data + 16, data_start);

        let mut normal_data = frame_data + 11;
        let joint_position_data_start = normal_data + ((num_bone as u32) << 4) + ((num_bone as u32) << 3);
        let mut joint: [u16; 2] = [0; 2];
        // Make it not rotate in weird planes...
        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!  Should only keep for main bones being moved...  Others may float around...  Maybe???
        // !!!BAD!!!
        // !!!BAD!!!
        for _i in 0..num_bone {
            // Front and side normals
            let front_xyz = normal_data;
            normal_data += 12;
            let side_xyz = normal_data;
            normal_data += 12;

            // Get the current bone vector...  Normalize it...
            joint[0] = self.mem.u16(bone_data + 1);
            joint[1] = self.mem.u16(bone_data + 3);
            bone_data += 9;
            let mut joint_position_data =
                joint_position_data_start + ((joint[1] as u32) << 3) + ((joint[1] as u32) << 2);
            self.mem.set_f32(bone_xyz, self.mem.f32(joint_position_data));
            self.mem.set_f32(bone_xyz + 4, self.mem.f32(joint_position_data + 4));
            self.mem.set_f32(bone_xyz + 8, self.mem.f32(joint_position_data + 8));
            joint_position_data = joint_position_data_start + ((joint[0] as u32) << 3) + ((joint[0] as u32) << 2);
            self.mem.set_f32(bone_xyz, self.mem.f32(bone_xyz) - self.mem.f32(joint_position_data));
            self.mem.set_f32(bone_xyz + 4, self.mem.f32(bone_xyz + 4) - self.mem.f32(joint_position_data + 4));
            self.mem.set_f32(bone_xyz + 8, self.mem.f32(bone_xyz + 8) - self.mem.f32(joint_position_data + 8));

            // Calculate new front normal by crossing side and bone
            self.cross_product(bone_xyz, side_xyz, new_front_xyz);
            let mut distance = self.vector_length(new_front_xyz);
            if distance > 0.00001 {
                self.mem.set_f32(new_front_xyz, self.mem.f32(new_front_xyz) / distance);
                self.mem.set_f32(new_front_xyz + 4, self.mem.f32(new_front_xyz + 4) / distance);
                self.mem.set_f32(new_front_xyz + 8, self.mem.f32(new_front_xyz + 8) / distance);
            } else {
                self.mem.set_f32(new_front_xyz + 4, 1.0);
            }

            // Calculate new side normal by crossing front and bone
            self.cross_product(bone_xyz, new_front_xyz, new_side_xyz);
            distance = self.vector_length(new_side_xyz);
            if distance > 0.00001 {
                self.mem.set_f32(new_side_xyz, self.mem.f32(new_side_xyz) / distance);
                self.mem.set_f32(new_side_xyz + 4, self.mem.f32(new_side_xyz + 4) / distance);
                self.mem.set_f32(new_side_xyz + 8, self.mem.f32(new_side_xyz + 8) / distance);
            } else {
                self.mem.set_f32(new_side_xyz, 1.0);
            }

            // Only apply changes if past a certain threshold...
            distance = f64::abs((self.mem.f32(side_xyz) - self.mem.f32(new_side_xyz)) as f64) as f32;
            distance += f64::abs((self.mem.f32(side_xyz + 4) - self.mem.f32(new_side_xyz + 4)) as f64) as f32;
            distance += f64::abs((self.mem.f32(side_xyz + 8) - self.mem.f32(new_side_xyz + 8)) as f64) as f32;
            distance += f64::abs((self.mem.f32(front_xyz) - self.mem.f32(new_front_xyz)) as f64) as f32;
            distance += f64::abs((self.mem.f32(front_xyz + 4) - self.mem.f32(new_front_xyz + 4)) as f64) as f32;
            distance += f64::abs((self.mem.f32(front_xyz + 8) - self.mem.f32(new_front_xyz + 8)) as f64) as f32;
            if distance > 0.01 {
                self.mem.set_f32(side_xyz, -self.mem.f32(new_side_xyz));
                self.mem.set_f32(side_xyz + 4, -self.mem.f32(new_side_xyz + 4));
                self.mem.set_f32(side_xyz + 8, -self.mem.f32(new_side_xyz + 8));
                self.mem.set_f32(front_xyz, self.mem.f32(new_front_xyz));
                self.mem.set_f32(front_xyz + 4, self.mem.f32(new_front_xyz + 4));
                self.mem.set_f32(front_xyz + 8, self.mem.f32(new_front_xyz + 8));
            }
        }
        self.mem.leave(stack);
    }

    /// This function adds a new texture vertex to a model file.  If coordinates_xy is NULL,
    /// it deletes tex_vertex_to_delete, instead of adding one.  Returns TRUE if it worked,
    /// FALSE otherwise.  If tex_vertex_replacement is != MAX_TEX_VERTEX, and we're deleting,
    /// then a new tex_vertex is substituted for the old one...
    pub fn render_insert_tex_vertex(
        &mut self,
        mut data: Ptr,
        frame: u16,
        coordinates_xy: Ptr,
        tex_vertex_to_delete: u16,
        tex_vertex_replacement: u16,
    ) -> bool {
        let data_start = data;

        let flags = self.mem.u16(data);
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return false;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let tex_vertex_data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let mut texture_data = self.rdy_read_ptr(data, data_start);

        base_model_data += 2;
        let mut num_tex_vertex = self.mem.u16(base_model_data);
        let mut amount_to_add: i16 = 0;
        if coordinates_xy != NULL {
            // Insert a texture vertex
            if self.sdf_insert_data(tex_vertex_data + ((num_tex_vertex as u32) << 3), NULL, 8) {
                // Added the tex vertex successfully...  Write coordinates
                self.mem.set_f32(tex_vertex_data + ((num_tex_vertex as u32) << 3), self.mem.f32(coordinates_xy));
                self.mem
                    .set_f32(tex_vertex_data + 4 + ((num_tex_vertex as u32) << 3), self.mem.f32(coordinates_xy + 4));

                // Select the new vertex
                self.select_add(num_tex_vertex, tex_vertex_data + ((num_tex_vertex as u32) << 3));

                // Update number of tex vertices for this base model
                num_tex_vertex += 1;
                self.mem.set_u16(base_model_data, num_tex_vertex);
                amount_to_add = 8;
            }
        } else {
            // Delete a tex vertex
            if tex_vertex_to_delete < num_tex_vertex && num_tex_vertex > 1 {
                // Make sure the tex vertex isn't in use
                let texture_data_start = texture_data;
                for _i in 0..MAX_DDD_TEXTURE {
                    let texture_mode = self.mem[texture_data];
                    texture_data += 1;
                    if texture_mode != 0 {
                        texture_data += 2;

                        // Strips...
                        let mut num_primitive = self.mem.u16(texture_data);
                        texture_data += 2;
                        for _j in 0..num_primitive {
                            let num_primitive_vertex = self.mem.u16(texture_data);
                            texture_data += 2;
                            for _k in 0..num_primitive_vertex {
                                texture_data += 2;
                                if tex_vertex_to_delete == self.mem.u16(texture_data) {
                                    if tex_vertex_replacement == MAX_TEX_VERTEX {
                                        return false;
                                    } else {
                                        // Replace the tex vertex with a lower one...
                                        self.mem.set_u16(texture_data, tex_vertex_replacement);
                                    }
                                }
                                texture_data += 2;
                            }
                        }

                        // Fans...  Shouldn't be any in DEVTOOL mode...
                        num_primitive = self.mem.u16(texture_data);
                        texture_data += 2;
                        for _j in 0..num_primitive {
                            let num_primitive_vertex = self.mem.u16(texture_data);
                            texture_data += 2;
                            for _k in 0..num_primitive_vertex {
                                texture_data += 4;
                            }
                        }
                    }
                }
                // Delete the texture vertex
                if self.sdf_insert_data(tex_vertex_data + ((tex_vertex_to_delete as u32) << 3), NULL, -8) {
                    // Renumber higher tex vertices
                    texture_data = texture_data_start - 8;
                    for _i in 0..MAX_DDD_TEXTURE {
                        let texture_mode = self.mem[texture_data];
                        texture_data += 1;
                        if texture_mode != 0 {
                            texture_data += 2;

                            // Strips...
                            let mut num_primitive = self.mem.u16(texture_data);
                            texture_data += 2;
                            for _j in 0..num_primitive {
                                let num_primitive_vertex = self.mem.u16(texture_data);
                                texture_data += 2;
                                for _k in 0..num_primitive_vertex {
                                    texture_data += 2;
                                    if tex_vertex_to_delete < self.mem.u16(texture_data) {
                                        self.mem.set_u16(texture_data, self.mem.u16(texture_data) - 1);
                                    }
                                    texture_data += 2;
                                }
                            }

                            // Fans...  Shouldn't be any in DEVTOOL mode...
                            num_primitive = self.mem.u16(texture_data);
                            texture_data += 2;
                            for _j in 0..num_primitive {
                                let num_primitive_vertex = self.mem.u16(texture_data);
                                texture_data += 2;
                                for _k in 0..num_primitive_vertex {
                                    texture_data += 4;
                                }
                            }
                        }
                    }

                    // Update number of tex vertices for this base model
                    num_tex_vertex -= 1;
                    self.mem.set_u16(base_model_data, num_tex_vertex);
                    amount_to_add = -8;
                }
            }
        }

        // Finish up...
        if amount_to_add != 0 {
            // Update all base model pointers at start of file
            self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
            data += 4;
            self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
            data += 4;
            self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
            data += 4;
            base_model += 1;
            while base_model < num_base_model {
                self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                data += 4;
                base_model += 1;
            }

            // Update bone frame pointers, only if bone frames are internal to this file (not linked to another RDY)
            if flags & DDD_EXTERNAL_BONE_FRAMES == 0 {
                for _i in 0..num_bone_frame {
                    self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                    data += BONE_FRAME_ENTRY_SIZE;
                }
            }
            return true;
        }
        false
    }

    /// This function generates vertex normal info for an RDY file.  It also swaps
    /// bone attachments if the second attachment is higher weighted than the
    /// first, as normals only attach to the first bone...  Normals should
    /// attach to the bone of higher weight...  Returns TRUE if it worked,
    /// FALSE if not (because frame invalid).
    pub fn render_pregenerate_normals(&mut self, mut data: Ptr, frame: u16, detail_level: u8) -> bool {
        let stack = self.mem.enter();
        let end_xyz = self.mem.alloca(12); // [f32; 3]
        let front_xyz = self.mem.alloca(12); // [f32; 3]
        let side_xyz = self.mem.alloca(12); // [f32; 3]
        let data_start = data;

        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            self.mem.leave(stack);
            return false;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2] as u16;
        frame_data += 11;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let base_model_data = self.rdy_read_ptr(data, data_start);
        data += 8;
        let mut texture_data = self.rdy_read_ptr(data, data_start);
        data += 8;
        let bone_data_start = self.rdy_read_ptr(data, data_start);

        let num_vertex = self.mem.u16(base_model_data);
        let num_bone = self.mem.u16(base_model_data + 6);
        let vertex_data_start = base_model_data + 8;
        let bone_normal_data_start = frame_data;
        let joint_data_start = frame_data + num_bone as u32 * 24;

        // Clear out the normals for each vertex (swap bone bindings if need be)
        for i in 0..num_vertex {
            let normal_xyz = vertex_data_start + 15 + ((i as u32) << 6);
            self.mem.set_f32(normal_xyz, 0.0);
            self.mem.set_f32(normal_xyz + 4, 0.0);
            self.mem.set_f32(normal_xyz + 8, 0.0);
            if (self.mem[vertex_data_start + 14 + ((i as u32) << 6)] << 1) < 124 {
                // !!!ANCHOR!!!
                // Swap the bindings
                self.mem[vertex_data_start + 14 + ((i as u32) << 6)] = (127
                    - (self.mem[vertex_data_start + 14 + ((i as u32) << 6)] & 127))
                    | self.mem[vertex_data_start + 14 + ((i as u32) << 6)] & 128; // !!!ANCHOR!!!

                let k = self.mem[vertex_data_start + 12 + ((i as u32) << 6)] as u16;
                self.mem[vertex_data_start + 12 + ((i as u32) << 6)] =
                    self.mem[vertex_data_start + 13 + ((i as u32) << 6)];
                self.mem[vertex_data_start + 13 + ((i as u32) << 6)] = k as u8;
                // Swap the scalars
                self.mem.set_f32(front_xyz, self.mem.f32(vertex_data_start + 27 + ((i as u32) << 6)));
                self.mem.set_f32(front_xyz + 4, self.mem.f32(vertex_data_start + 35 + ((i as u32) << 6)));
                self.mem.set_f32(front_xyz + 8, self.mem.f32(vertex_data_start + 43 + ((i as u32) << 6)));
                self.mem.set_f32(
                    vertex_data_start + 27 + ((i as u32) << 6),
                    self.mem.f32(vertex_data_start + 31 + ((i as u32) << 6)),
                );
                self.mem.set_f32(
                    vertex_data_start + 35 + ((i as u32) << 6),
                    self.mem.f32(vertex_data_start + 39 + ((i as u32) << 6)),
                );
                self.mem.set_f32(
                    vertex_data_start + 43 + ((i as u32) << 6),
                    self.mem.f32(vertex_data_start + 47 + ((i as u32) << 6)),
                );
                self.mem.set_f32(vertex_data_start + 31 + ((i as u32) << 6), self.mem.f32(front_xyz));
                self.mem.set_f32(vertex_data_start + 39 + ((i as u32) << 6), self.mem.f32(front_xyz + 4));
                self.mem.set_f32(vertex_data_start + 47 + ((i as u32) << 6), self.mem.f32(front_xyz + 8));
            }
        }
        let mut vertex: [u16; 3] = [0; 3];
        let mut start_xyz: [f32; 3] = [0.0; 3];

        // Go through each texture triangle strip and fan, accumulating normal data as we go...
        for _i in 0..MAX_DDD_TEXTURE {
            let texture_mode = self.mem[texture_data];
            texture_data += 1;
            if texture_mode != 0 {
                texture_data += 1; // Skip flags
                let tex_alpha = self.mem[texture_data];
                texture_data += 1;

                // Strips...
                let mut num_primitive = self.mem.u16(texture_data);
                texture_data += 2;
                for _j in 0..num_primitive {
                    let num_primitive_vertex = self.mem.u16(texture_data);
                    texture_data += 2;
                    for k in 0..num_primitive_vertex {
                        vertex[(k % 3) as usize] = self.mem.u16(texture_data);
                        texture_data += 4;

                        if k > 1 {
                            // We have a triangle...  Calculate its normal, then accumulate into each vertex...
                            start_xyz[X] = self.mem.f32(vertex_data_start + ((vertex[0] as u32) << 6));
                            start_xyz[Y] = self.mem.f32(vertex_data_start + 4 + ((vertex[0] as u32) << 6));
                            start_xyz[Z] = self.mem.f32(vertex_data_start + 8 + ((vertex[0] as u32) << 6));
                            self.mem.set_f32(end_xyz, self.mem.f32(vertex_data_start + ((vertex[1] as u32) << 6)));
                            self.mem
                                .set_f32(end_xyz + 4, self.mem.f32(vertex_data_start + 4 + ((vertex[1] as u32) << 6)));
                            self.mem
                                .set_f32(end_xyz + 8, self.mem.f32(vertex_data_start + 8 + ((vertex[1] as u32) << 6)));
                            self.mem.set_f32(end_xyz, self.mem.f32(end_xyz) - start_xyz[X]);
                            self.mem.set_f32(end_xyz + 4, self.mem.f32(end_xyz + 4) - start_xyz[Y]);
                            self.mem.set_f32(end_xyz + 8, self.mem.f32(end_xyz + 8) - start_xyz[Z]);
                            self.mem.set_f32(side_xyz, self.mem.f32(vertex_data_start + ((vertex[2] as u32) << 6)));
                            self.mem
                                .set_f32(side_xyz + 4, self.mem.f32(vertex_data_start + 4 + ((vertex[2] as u32) << 6)));
                            self.mem
                                .set_f32(side_xyz + 8, self.mem.f32(vertex_data_start + 8 + ((vertex[2] as u32) << 6)));
                            self.mem.set_f32(side_xyz, self.mem.f32(side_xyz) - start_xyz[X]);
                            self.mem.set_f32(side_xyz + 4, self.mem.f32(side_xyz + 4) - start_xyz[Y]);
                            self.mem.set_f32(side_xyz + 8, self.mem.f32(side_xyz + 8) - start_xyz[Z]);
                            self.cross_product(end_xyz, side_xyz, front_xyz);
                            if k & 1 != 0 {
                                self.mem.set_f32(front_xyz, -self.mem.f32(front_xyz));
                                self.mem.set_f32(front_xyz + 4, -self.mem.f32(front_xyz + 4));
                                self.mem.set_f32(front_xyz + 8, -self.mem.f32(front_xyz + 8));
                            }
                            if tex_alpha < 255 {
                                // Make multipass textures not mess up cartoon lines...
                                self.mem.set_f32(front_xyz, self.mem.f32(front_xyz) * 0.125);
                                self.mem.set_f32(front_xyz + 4, self.mem.f32(front_xyz + 4) * 0.125);
                                self.mem.set_f32(front_xyz + 8, self.mem.f32(front_xyz + 8) * 0.125);
                            }
                            for m in 0..3u16 {
                                let normal_xyz = vertex_data_start + 15 + ((vertex[m as usize] as u32) << 6);
                                self.mem.set_f32(normal_xyz, self.mem.f32(normal_xyz) + self.mem.f32(front_xyz));
                                self.mem.set_f32(
                                    normal_xyz + 4,
                                    self.mem.f32(normal_xyz + 4) + self.mem.f32(front_xyz + 4),
                                );
                                self.mem.set_f32(
                                    normal_xyz + 8,
                                    self.mem.f32(normal_xyz + 8) + self.mem.f32(front_xyz + 8),
                                );
                            }
                        }
                    }
                }

                // Fans...
                num_primitive = self.mem.u16(texture_data);
                texture_data += 2;
                for _j in 0..num_primitive {
                    let num_primitive_vertex = self.mem.u16(texture_data);
                    texture_data += 2;
                    for k in 0..num_primitive_vertex {
                        if k == 0 {
                            vertex[k as usize] = self.mem.u16(texture_data);
                        } else {
                            vertex[2 - (k & 1) as usize] = self.mem.u16(texture_data);
                        }
                        texture_data += 4;

                        if k > 1 {
                            // We have a triangle...  Calculate its normal, then accumulate into each vertex...
                            start_xyz[X] = self.mem.f32(vertex_data_start + ((vertex[0] as u32) << 6));
                            start_xyz[Y] = self.mem.f32(vertex_data_start + 4 + ((vertex[0] as u32) << 6));
                            start_xyz[Z] = self.mem.f32(vertex_data_start + 8 + ((vertex[0] as u32) << 6));
                            self.mem.set_f32(end_xyz, self.mem.f32(vertex_data_start + ((vertex[1] as u32) << 6)));
                            self.mem
                                .set_f32(end_xyz + 4, self.mem.f32(vertex_data_start + 4 + ((vertex[1] as u32) << 6)));
                            self.mem
                                .set_f32(end_xyz + 8, self.mem.f32(vertex_data_start + 8 + ((vertex[1] as u32) << 6)));
                            self.mem.set_f32(end_xyz, self.mem.f32(end_xyz) - start_xyz[X]);
                            self.mem.set_f32(end_xyz + 4, self.mem.f32(end_xyz + 4) - start_xyz[Y]);
                            self.mem.set_f32(end_xyz + 8, self.mem.f32(end_xyz + 8) - start_xyz[Z]);
                            self.mem.set_f32(side_xyz, self.mem.f32(vertex_data_start + ((vertex[2] as u32) << 6)));
                            self.mem
                                .set_f32(side_xyz + 4, self.mem.f32(vertex_data_start + 4 + ((vertex[2] as u32) << 6)));
                            self.mem
                                .set_f32(side_xyz + 8, self.mem.f32(vertex_data_start + 8 + ((vertex[2] as u32) << 6)));
                            self.mem.set_f32(side_xyz, self.mem.f32(side_xyz) - start_xyz[X]);
                            self.mem.set_f32(side_xyz + 4, self.mem.f32(side_xyz + 4) - start_xyz[Y]);
                            self.mem.set_f32(side_xyz + 8, self.mem.f32(side_xyz + 8) - start_xyz[Z]);
                            self.cross_product(end_xyz, side_xyz, front_xyz);
                            if tex_alpha < 255 {
                                // Make multipass textures not mess up cartoon lines...
                                self.mem.set_f32(front_xyz, self.mem.f32(front_xyz) * 0.125);
                                self.mem.set_f32(front_xyz + 4, self.mem.f32(front_xyz + 4) * 0.125);
                                self.mem.set_f32(front_xyz + 8, self.mem.f32(front_xyz + 8) * 0.125);
                            }
                            for m in 0..3u16 {
                                let normal_xyz = vertex_data_start + 15 + ((vertex[m as usize] as u32) << 6);
                                self.mem.set_f32(normal_xyz, self.mem.f32(normal_xyz) + self.mem.f32(front_xyz));
                                self.mem.set_f32(
                                    normal_xyz + 4,
                                    self.mem.f32(normal_xyz + 4) + self.mem.f32(front_xyz + 4),
                                );
                                self.mem.set_f32(
                                    normal_xyz + 8,
                                    self.mem.f32(normal_xyz + 8) + self.mem.f32(front_xyz + 8),
                                );
                            }
                        }
                    }
                }
            }
        }
        let mut joint: [u16; 2] = [0; 2];
        let mut height_xyz: [f32; 3] = [0.0; 3];
        let mut point_xyz: [f32; 3] = [0.0; 3];

        // Normalize the normals for each vertex, and calculate the bone binding scalars
        for i in 0..num_vertex {
            let mut normal_xyz = vertex_data_start + 15 + ((i as u32) << 6);
            let mut length = self.vector_length(normal_xyz);
            if length > 0.01 {
                self.mem.set_f32(normal_xyz, self.mem.f32(normal_xyz) / length);
                self.mem.set_f32(normal_xyz + 4, self.mem.f32(normal_xyz + 4) / length);
                self.mem.set_f32(normal_xyz + 8, self.mem.f32(normal_xyz + 8) / length);
            }
            let bone = self.mem[vertex_data_start + 12 + ((i as u32) << 6)] as u16;
            joint[0] = self.mem.u16(bone_data_start + 1 + bone as u32 * 9);
            joint[1] = self.mem.u16(bone_data_start + 3 + bone as u32 * 9);

            // Yucky stuff...  Similar to crunch_vertex...
            start_xyz[X] = self.mem.f32(joint_data_start + joint[0] as u32 * 3 * 4);
            start_xyz[Y] = self.mem.f32(joint_data_start + 4 + joint[0] as u32 * 3 * 4);
            start_xyz[Z] = self.mem.f32(joint_data_start + 8 + joint[0] as u32 * 3 * 4);

            self.mem.set_f32(end_xyz, self.mem.f32(joint_data_start + joint[1] as u32 * 3 * 4));
            self.mem.set_f32(end_xyz + 4, self.mem.f32(joint_data_start + 4 + joint[1] as u32 * 3 * 4));
            self.mem.set_f32(end_xyz + 8, self.mem.f32(joint_data_start + 8 + joint[1] as u32 * 3 * 4));

            self.mem.set_f32(front_xyz, self.mem.f32(bone_normal_data_start + bone as u32 * 6 * 4));
            self.mem.set_f32(front_xyz + 4, self.mem.f32(bone_normal_data_start + 4 + bone as u32 * 6 * 4));
            self.mem.set_f32(front_xyz + 8, self.mem.f32(bone_normal_data_start + 8 + bone as u32 * 6 * 4));
            self.mem.set_f32(side_xyz, self.mem.f32(bone_normal_data_start + 12 + bone as u32 * 6 * 4));
            self.mem.set_f32(side_xyz + 4, self.mem.f32(bone_normal_data_start + 16 + bone as u32 * 6 * 4));
            self.mem.set_f32(side_xyz + 8, self.mem.f32(bone_normal_data_start + 20 + bone as u32 * 6 * 4));

            // Point to find scalars for...
            point_xyz[X] = self.mem.f32(normal_xyz) + start_xyz[X];
            point_xyz[Y] = self.mem.f32(normal_xyz + 4) + start_xyz[Y];
            point_xyz[Z] = self.mem.f32(normal_xyz + 8) + start_xyz[Z];

            // Vector from bone start to bone end
            self.mem.set_f32(end_xyz, self.mem.f32(end_xyz) - start_xyz[X]);
            self.mem.set_f32(end_xyz + 4, self.mem.f32(end_xyz + 4) - start_xyz[Y]);
            self.mem.set_f32(end_xyz + 8, self.mem.f32(end_xyz + 8) - start_xyz[Z]);

            // Vector from bone start to point
            height_xyz[X] = self.mem.f32(normal_xyz);
            height_xyz[Y] = self.mem.f32(normal_xyz + 4);
            height_xyz[Z] = self.mem.f32(normal_xyz + 8);

            // Calculate height value
            length = self.mem.f32(end_xyz) * self.mem.f32(end_xyz)
                + self.mem.f32(end_xyz + 4) * self.mem.f32(end_xyz + 4)
                + self.mem.f32(end_xyz + 8) * self.mem.f32(end_xyz + 8);
            let mut height = self.mem.f32(end_xyz) * height_xyz[X]
                + self.mem.f32(end_xyz + 4) * height_xyz[Y]
                + self.mem.f32(end_xyz + 8) * height_xyz[Z];
            if length > 0.0 {
                height /= length;
            } else {
                height = 0.0;
            }

            // Calculate the height position
            height_xyz[X] = start_xyz[X] + self.mem.f32(end_xyz) * height;
            height_xyz[Y] = start_xyz[Y] + self.mem.f32(end_xyz + 4) * height;
            height_xyz[Z] = start_xyz[Z] + self.mem.f32(end_xyz + 8) * height;

            // Calculate vector from height position (along bone) to point
            height_xyz[X] = point_xyz[X] - height_xyz[X];
            height_xyz[Y] = point_xyz[Y] - height_xyz[Y];
            height_xyz[Z] = point_xyz[Z] - height_xyz[Z];

            // Calculate front and side values
            let front = self.mem.f32(front_xyz) * height_xyz[X]
                + self.mem.f32(front_xyz + 4) * height_xyz[Y]
                + self.mem.f32(front_xyz + 8) * height_xyz[Z];
            let side = self.mem.f32(side_xyz) * height_xyz[X]
                + self.mem.f32(side_xyz + 4) * height_xyz[Y]
                + self.mem.f32(side_xyz + 8) * height_xyz[Z];

            // Write the normal scalars
            normal_xyz = vertex_data_start + 51 + ((i as u32) << 6);
            self.mem.set_f32(normal_xyz, height);
            self.mem.set_f32(normal_xyz + 4, front);
            self.mem.set_f32(normal_xyz + 8, side);
        }
        self.mem.leave(stack);
        true
    }

    /// This function deletes all tex vertices in a given model.  Except 0.
    pub fn remove_all_tex_vertex(&mut self, data: Ptr, frame: u16) {
        {
            self.render.select_num = 0;
        }
        log!("INFO:   Detexture...");
        let mut i: u16 = 1;
        while i < MAX_VERTEX {
            if self.render_insert_tex_vertex(data, frame, NULL, i, 0) {
                // Successfully deleted a tex vertex...  Later ones pushed back...
                i -= 1;
            }
            i += 1;
        }
    }

    /// This function sets the size of a given joint
    pub fn render_joint_size(&mut self, mut data: Ptr, frame: u16, joint: u16, size: u8) {
        let data_start = data;

        data += 3;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;

        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut joint_data = self.rdy_read_ptr(data, data_start);
        let num_joint = self.mem.u16(joint_data + 4);
        joint_data = self.rdy_read_ptr(data + 12, data_start);
        if joint < num_joint {
            joint_data += (joint as u32) << 2;
            self.mem.set_f32(joint_data, size as f32 * JOINT_COLLISION_SCALE);
        }
    }

    /// This function attaches a vertex to the nearest bone or nearest two bones...  Will
    /// not attach to special bones (weapon grips), unless there are no other options...
    pub fn render_attach_vertex_to_bone(&mut self, mut data: Ptr, frame: u16, vertex: u16) {
        let stack = self.mem.enter();
        let vector_xyz = self.mem.alloca(12); // [f32; 3]
        let data_start = data;

        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            self.mem.leave(stack);
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let bone_data = self.rdy_read_ptr(data + 12, data_start);
        let num_vertex = self.mem.u16(base_model_data);
        base_model_data += 4;
        if vertex >= num_vertex {
            self.mem.leave(stack);
            return;
        }
        let mut num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let num_bone = self.mem.u16(base_model_data);
        base_model_data += 2;

        // Figure out how many non-grip bones there are...
        let mut num_normal_bone: u16 = 0;
        for i in 0..num_bone {
            if self.mem[bone_data + i as u32 * 9] == 0 {
                num_normal_bone += 1;
            }
        }
        let mut vertex_xyz: [f32; 3] = [0.0; 3];

        // Figure out coordinates of current vertex (assume that it has been updated recently...)
        vertex_xyz[X] = self.mem.f32(base_model_data + ((vertex as u32) << 6));
        vertex_xyz[Y] = self.mem.f32(base_model_data + 4 + ((vertex as u32) << 6));
        vertex_xyz[Z] = self.mem.f32(base_model_data + 8 + ((vertex as u32) << 6));
        log!("INFO:   Attaching vertex...");
        log!("INFO:     Prior Actual = ({:.6}, {:.6}, {:.6})", vertex_xyz[X], vertex_xyz[Y], vertex_xyz[Z]);

        // Make a list of joint distances, then order 'em nearest first...
        let mut joint_xyz = frame_data + 11 + num_bone as u32 * 24;
        if num_joint > MAX_JOINT {
            num_joint = MAX_JOINT;
        }
        let mut joint_distance: [f32; 256] = [0.0; 256];
        for i in 0..num_joint {
            self.mem.set_f32(vector_xyz, self.mem.f32(joint_xyz) - vertex_xyz[X]);
            self.mem.set_f32(vector_xyz + 4, self.mem.f32(joint_xyz + 4) - vertex_xyz[Y]);
            self.mem.set_f32(vector_xyz + 8, self.mem.f32(joint_xyz + 8) - vertex_xyz[Z]);
            joint_distance[i as usize] = self.vector_length(vector_xyz);
            joint_xyz += 12;
        }
        let mut joint_order: [u8; 256] = [0; 256];
        for i in 0..num_joint {
            let mut k: u16 = 0; // Count of how many are before this one...
            let mut j: u16 = 0;
            while j < i {
                if joint_distance[i as usize] >= joint_distance[j as usize] {
                    k += 1;
                }
                j += 1;
            }
            j += 1; // Skip the current joint...  Don't compare with self...
            while j < num_joint {
                if joint_distance[i as usize] > joint_distance[j as usize] {
                    k += 1;
                }
                j += 1;
            }
            joint_order[k as usize] = i as u8;
        }

        // Find the nearest joint that's connected to another...
        let mut found_match: u8 = 0;
        let mut i: u16 = 0;
        let mut joint: u16 = 0;
        while found_match as i32 == 0 && i < num_joint {
            let j = joint_order[i as usize] as u16;
            let mut k: u16 = 0;
            while k < num_bone {
                if num_normal_bone > 0 {
                    if j == self.mem.u16(bone_data + 1 + k as u32 * 9)
                        || j == self.mem.u16(bone_data + 3 + k as u32 * 9)
                    {
                        // Only pick non-grip joints...
                        if self.mem[bone_data + k as u32 * 9] == 0 {
                            joint = j;
                            found_match = 1;
                            k = num_bone;
                        }
                    }
                } else {
                    if j == self.mem.u16(bone_data + 1 + k as u32 * 9)
                        || j == self.mem.u16(bone_data + 3 + k as u32 * 9)
                    {
                        // Pick any joint
                        joint = j;
                        found_match = 1;
                        k = num_bone;
                    }
                }
                k += 1;
            }
            i += 1;
        }
        log!("INFO:     Nearest joint with a bone is {}", joint);

        // Go through every joint after, looking for nearest 2 connected bones...
        if found_match != 0 {
            found_match = 0;
            while found_match < 2 && i < num_joint {
                let j = joint_order[i as usize] as u16;
                let mut k: u16 = 0;
                while k < num_bone {
                    if (joint == self.mem.u16(bone_data + 1 + k as u32 * 9)
                        || joint == self.mem.u16(bone_data + 3 + k as u32 * 9))
                        && (j == self.mem.u16(bone_data + 1 + k as u32 * 9)
                            || j == self.mem.u16(bone_data + 3 + k as u32 * 9))
                    {
                        // Only take non-grip bones...
                        if self.mem[bone_data + k as u32 * 9] == 0 || num_normal_bone == 0 {
                            // Record the bone...
                            self.mem[base_model_data + 12 + found_match as u32 + ((vertex as u32) << 6)] = k as u8;
                            log!("INFO:     Attached to bone {}", k);
                            found_match += 1;
                            k = num_bone;
                        }
                    }
                    k += 1;
                }
                i += 1;
            }
        }

        // If we only found one bone, force the weight to be full 255...
        if found_match == 1 {
            self.mem[base_model_data + 13 + ((vertex as u32) << 6)] =
                self.mem[base_model_data + 12 + ((vertex as u32) << 6)];
            self.mem[base_model_data + 14 + ((vertex as u32) << 6)] =
                127 | self.mem[base_model_data + 14 + ((vertex as u32) << 6)] & 128;
            // Max weight is 127...  Anchor bit is topmost...  !!!ANCHOR!!!
        }
        self.mem.leave(stack);
    }

    /// This function draws a 3D box for debug purposes...
    pub fn render_solid_box(&self, color: Ptr, tlx: f32, tly: f32, tlz: f32, brx: f32, bry: f32, brz: f32) {
        display_texture_off();
        display_blend_off();
        display_shade_off();
        self.display_color(color);

        // Top...
        display_start_fan();
        display_vertex_xyz(tlx, tly, tlz);
        display_vertex_xyz(brx, tly, tlz);
        display_vertex_xyz(brx, bry, tlz);
        display_vertex_xyz(tlx, bry, tlz);
        display_end();

        // Bottom...
        display_start_fan();
        display_vertex_xyz(tlx, tly, brz);
        display_vertex_xyz(tlx, bry, brz);
        display_vertex_xyz(brx, bry, brz);
        display_vertex_xyz(brx, tly, brz);
        display_end();

        // Front...
        display_start_fan();
        display_vertex_xyz(tlx, bry, tlz);
        display_vertex_xyz(brx, bry, tlz);
        display_vertex_xyz(brx, bry, brz);
        display_vertex_xyz(tlx, bry, brz);
        display_end();

        // Back...
        display_start_fan();
        display_vertex_xyz(tlx, tly, tlz);
        display_vertex_xyz(tlx, tly, brz);
        display_vertex_xyz(brx, tly, brz);
        display_vertex_xyz(brx, tly, tlz);
        display_end();

        // Left...
        display_start_fan();
        display_vertex_xyz(tlx, tly, tlz);
        display_vertex_xyz(tlx, bry, tlz);
        display_vertex_xyz(tlx, bry, brz);
        display_vertex_xyz(tlx, tly, brz);
        display_end();

        // Right...
        display_start_fan();
        display_vertex_xyz(brx, tly, tlz);
        display_vertex_xyz(brx, tly, brz);
        display_vertex_xyz(brx, bry, brz);
        display_vertex_xyz(brx, bry, tlz);
        display_end();

        // Draw edge lines...
        self.display_color(WHITE);
        display_start_line();
        display_vertex_xyz(tlx, tly, tlz);
        display_vertex_xyz(brx, tly, tlz);

        display_vertex_xyz(tlx, bry, tlz);
        display_vertex_xyz(brx, bry, tlz);

        display_vertex_xyz(tlx, tly, brz);
        display_vertex_xyz(brx, tly, brz);

        display_vertex_xyz(tlx, bry, brz);
        display_vertex_xyz(brx, bry, brz);

        display_vertex_xyz(tlx, tly, tlz);
        display_vertex_xyz(tlx, bry, tlz);

        display_vertex_xyz(brx, tly, tlz);
        display_vertex_xyz(brx, bry, tlz);

        display_vertex_xyz(tlx, tly, brz);
        display_vertex_xyz(tlx, bry, brz);

        display_vertex_xyz(brx, tly, brz);
        display_vertex_xyz(brx, bry, brz);

        display_vertex_xyz(tlx, tly, tlz);
        display_vertex_xyz(tlx, tly, brz);

        display_vertex_xyz(brx, tly, tlz);
        display_vertex_xyz(brx, tly, brz);

        display_vertex_xyz(tlx, bry, tlz);
        display_vertex_xyz(tlx, bry, brz);

        display_vertex_xyz(brx, bry, tlz);
        display_vertex_xyz(brx, bry, brz);
        display_end();
    }

    /// This function sets the working direction (a vector from one joint to another) for moving
    /// around joints for the modeler's g'nomify tool...
    pub fn render_gnomify_working_direction(&mut self, mut data: Ptr, frame: u16, joint_one: u16, joint_two: u16) {
        let data_start = data;

        // Default to 0, 0, 0 if we fail...
        self.render.global_gnomify_working_direction_xyz[X] = 0.0;
        self.render.global_gnomify_working_direction_xyz[Y] = 0.0;
        self.render.global_gnomify_working_direction_xyz[Z] = 0.0;

        // Read the RDY file's header...
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let num_joint = self.mem.u16(data);
        data += 2;
        let num_bone = self.mem.u16(data);
        if joint_one >= num_joint || joint_two >= num_joint {
            return;
        }

        // Find the joints...
        frame_data += 11; // Skip bone_frame header...
        frame_data += 24 * num_bone as u32;
        let joint_one_xyz = frame_data + 12 * joint_one as u32;
        let joint_two_xyz = frame_data + 12 * joint_two as u32;

        // Find the vector...
        self.render.global_gnomify_working_direction_xyz[X] = self.mem.f32(joint_two_xyz) - self.mem.f32(joint_one_xyz);
        self.render.global_gnomify_working_direction_xyz[Y] =
            self.mem.f32(joint_two_xyz + 4) - self.mem.f32(joint_one_xyz + 4);
        self.render.global_gnomify_working_direction_xyz[Z] =
            self.mem.f32(joint_two_xyz + 8) - self.mem.f32(joint_one_xyz + 8);
    }

    /// This function offsets the specified joint's position by the working direction vector.
    /// Percent is used to scale the effect (0 is no effect, 100 is full effect).
    pub fn render_gnomify_affect_joint(&mut self, mut data: Ptr, frame: u16, joint: u16, percent: u8) {
        let data_start = data;

        // Read the RDY file's header...
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let num_joint = self.mem.u16(data);
        data += 2;
        let num_bone = self.mem.u16(data);
        if joint >= num_joint {
            return;
        }

        // Find the joints...
        frame_data += 11; // Skip bone_frame header...
        frame_data += 24 * num_bone as u32;
        let joint_xyz = frame_data + 12 * joint as u32;

        // Apply the vector...
        let scale = percent as f32 * 0.01;
        self.mem.set_f32(
            joint_xyz,
            self.mem.f32(joint_xyz) + (self.render.global_gnomify_working_direction_xyz[X] * scale),
        );
        self.mem.set_f32(
            joint_xyz + 4,
            self.mem.f32(joint_xyz + 4) + (self.render.global_gnomify_working_direction_xyz[Y] * scale),
        );
        self.mem.set_f32(
            joint_xyz + 8,
            self.mem.f32(joint_xyz + 8) + (self.render.global_gnomify_working_direction_xyz[Z] * scale),
        );
    }

    /// This function moves a specified joint to be at the same exact position as the given vertex...
    /// Useful for adding weapon bones to models after they've been animated (because I was too lazy
    /// to do it the right way in the first place)...  Assumes last 4 vertices and last 4 joints...
    pub fn render_joint_from_vertex_location(&mut self, mut data: Ptr, frame: u16) {
        let data_start = data;

        // Default to 0, 0, 0 if we fail...
        self.render.global_gnomify_working_direction_xyz[X] = 0.0;
        self.render.global_gnomify_working_direction_xyz[Y] = 0.0;
        self.render.global_gnomify_working_direction_xyz[Z] = 0.0;

        // Read the RDY file's header...
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        data = self.rdy_read_ptr(data, data_start);
        let num_vertex = self.mem.u16(data);
        data += 4;
        let num_joint = self.mem.u16(data);
        data += 2;
        let num_bone = self.mem.u16(data);
        data += 2;
        let vertex_data = data;
        if num_joint < 4 || num_vertex < 4 {
            return;
        }
        let mut joint = num_joint - 4;
        let mut vertex = num_vertex - 4;
        frame_data += 11; // Skip bone_frame header...
        frame_data += 24 * num_bone as u32;

        for _i in 0..4u16 {
            // Find the vertex location...
            let vertex_xyz = vertex_data + 64 * vertex as u32;

            // Find the joint location...
            let joint_xyz = frame_data + 12 * joint as u32;

            // Modify the joint location...
            self.mem.set_f32(joint_xyz, self.mem.f32(vertex_xyz));
            self.mem.set_f32(joint_xyz + 4, self.mem.f32(vertex_xyz + 4));
            self.mem.set_f32(joint_xyz + 8, self.mem.f32(vertex_xyz + 8));
            joint += 1;
            vertex += 1;
        }
    }

    /// This function draws an RDY object model.  If bone_frame_data is non-NULL, it is used
    /// to generate vertex locations using render_bone_frame...  Should skip first 11 bytes
    /// of bone frame...
    /// Eye frame is for the per-texture RENDER_EYE_FLAG for tex vertex offsets...  Should be
    /// from 0-31
    pub fn render_rdy(
        &mut self,
        mut data: Ptr,
        mut frame: u16,
        mode: u8,
        mut texture_file_data_block: Ptr,
        main_alpha: u8,
        bone_frame_data: Ptr,
        petrify: bool,
        mut eye_frame: u8,
    ) {
        let stack = self.mem.enter();
        let texpos_xy = self.mem.alloca(8); // [f32; 2]
        let distance_xyz = self.mem.alloca(12); // [f32; 3]
        let temporary_particle_data = self.mem.alloca(88); // [u8; 88]
        let mut start_data: Ptr = NULL;
        if DEVTOOL {
            start_data = data;
        }
        let data_start = data;

        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            frame = 0;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        let mut distance_to_camera: f32;
        let detail_level: u8;
        let cartoon_line_size: f32;

        if self.display.drawing_world {
            self.mem.set_f32(
                distance_xyz,
                self.mem.f32(self.character.onscreen_joint_character_data) - self.mem.f32(CAMERA_XYZ),
            );
            self.mem.set_f32(
                distance_xyz + 4,
                self.mem.f32(self.character.onscreen_joint_character_data + 4) - self.mem.f32(CAMERA_XYZ + 4),
            );
            self.mem.set_f32(
                distance_xyz + 8,
                self.mem.f32(self.character.onscreen_joint_character_data + 8) + 3.00 - self.mem.f32(CAMERA_XYZ + 8),
            );
            distance_to_camera = self.mem.f32(distance_xyz) * self.mem.f32(CAMERA_FORE_XYZ)
                + self.mem.f32(distance_xyz + 4) * self.mem.f32(CAMERA_FORE_XYZ + 4)
                + self.mem.f32(distance_xyz + 8) * self.mem.f32(CAMERA_FORE_XYZ + 8);
            if distance_to_camera < 0.001 {
                distance_to_camera = 0.001;
            }
            if distance_to_camera > 160.0 {
                distance_to_camera = 160.0;
            }
            cartoon_line_size = (distance_to_camera + 60.0) * CHAR_LINE_SIZE;
            detail_level = (self.render.global_rdy_detail_level as f32 * distance_to_camera / 160.0) as i32 as u8;
        } else {
            cartoon_line_size = 0.125;
            detail_level = self.render.global_rdy_detail_level;
        }

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];

        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let base_model_data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let tex_vertex_data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let mut texture_data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let joint_data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let bone_data = self.rdy_read_ptr(data, data_start);

        let mut vertex_data = base_model_data;
        let num_vertex = self.mem.u16(vertex_data);
        vertex_data += 2;
        let num_tex_vertex = self.mem.u16(vertex_data);
        vertex_data += 2;
        let num_joint = self.mem.u16(vertex_data);
        vertex_data += 2;
        let num_bone = self.mem.u16(vertex_data);
        vertex_data += 2;
        let mut dot: f32;
        let mut inworld_joint_xyz: Ptr;

        // Figure out if any of the joints are onscreen or not...
        if self.character.onscreen_joint_active {
            if DEVTOOL {
                // Draw joints...
                if self.input.key_down[SCANCODE_F11] {
                    display_texture_off();
                    inworld_joint_xyz = bone_frame_data + ((num_bone as u32) << 4) + ((num_bone as u32) << 3);
                    for i in 0..num_joint {
                        self.display_solid_marker(
                            DARK_RED,
                            self.mem.f32(inworld_joint_xyz),
                            self.mem.f32(inworld_joint_xyz + 4),
                            self.mem.f32(inworld_joint_xyz + 8),
                            self.mem.f32(joint_data + ((i as u32) << 2)),
                        );
                        inworld_joint_xyz += 12;
                    }
                }
            }

            // Find the bone numbers for named bones...  Left, Right, Left2, Right2...  Also get
            // the frame event flags...
            for i in 0..8u16 {
                self.character.temp_character_bone_number[i as usize] = 255;
            }
            for i in 0..num_bone {
                self.character.temp_character_bone_number[(self.mem[bone_data + i as u32 * 9] & 7) as usize] = i as u8;
            }
            self.character.temp_character_frame_event = self.mem[frame_data + 1];

            // Go ahead and do the onscreen joint stuff...
            let mut onscreen_joint_xyss = self.common.fourthbuffer;
            inworld_joint_xyz = bone_frame_data + ((num_bone as u32) << 4) + ((num_bone as u32) << 3);
            self.character.num_onscreen_joint = 0;
            for i in 0..num_joint {
                // Transform by the onscreen matrix...
                self.mem.set_f32(
                    onscreen_joint_xyss,
                    self.mem.f32(ONSCREEN_MATRIX) * self.mem.f32(inworld_joint_xyz)
                        + self.mem.f32(ONSCREEN_MATRIX + 16) * self.mem.f32(inworld_joint_xyz + 4)
                        + self.mem.f32(ONSCREEN_MATRIX + 32) * self.mem.f32(inworld_joint_xyz + 8)
                        + self.mem.f32(ONSCREEN_MATRIX + 48),
                );
                self.mem.set_f32(
                    onscreen_joint_xyss + 4,
                    self.mem.f32(ONSCREEN_MATRIX + 4) * self.mem.f32(inworld_joint_xyz)
                        + self.mem.f32(ONSCREEN_MATRIX + 20) * self.mem.f32(inworld_joint_xyz + 4)
                        + self.mem.f32(ONSCREEN_MATRIX + 36) * self.mem.f32(inworld_joint_xyz + 8)
                        + self.mem.f32(ONSCREEN_MATRIX + 52),
                );
                dot = self.mem.f32(ONSCREEN_MATRIX + 12) * self.mem.f32(inworld_joint_xyz)
                    + self.mem.f32(ONSCREEN_MATRIX + 28) * self.mem.f32(inworld_joint_xyz + 4)
                    + self.mem.f32(ONSCREEN_MATRIX + 44) * self.mem.f32(inworld_joint_xyz + 8)
                    + self.mem.f32(ONSCREEN_MATRIX + 60);
                if dot != 0.0 {
                    self.mem.set_f32(onscreen_joint_xyss, self.mem.f32(onscreen_joint_xyss) / dot);
                    self.mem.set_f32(onscreen_joint_xyss + 4, self.mem.f32(onscreen_joint_xyss + 4) / dot);
                    self.mem.set_f32(
                        onscreen_joint_xyss,
                        self.mem.f32(onscreen_joint_xyss) * (self.display.virtual_x / 2.0),
                    );
                    self.mem.set_f32(
                        onscreen_joint_xyss,
                        self.mem.f32(onscreen_joint_xyss) + (self.display.virtual_x / 2.0),
                    );
                    self.mem.set_f32(
                        onscreen_joint_xyss + 4,
                        self.mem.f32(onscreen_joint_xyss + 4) * (-self.display.virtual_y / 2.0),
                    );
                    self.mem.set_f32(
                        onscreen_joint_xyss + 4,
                        self.mem.f32(onscreen_joint_xyss + 4) + (self.display.virtual_y / 2.0),
                    );
                    self.character.num_onscreen_joint += 1;
                    dot = ONSCREEN_CLICK_SCALE / dot;
                    self.mem.set_f32(onscreen_joint_xyss + 8, self.mem.f32(joint_data + ((i as u32) << 2)) * dot); // Joint size...
                    self.mem
                        .set_f32(onscreen_joint_xyss + 12, (self.mem.f32(joint_data + ((i as u32) << 2)) + 1.5) * dot); // Joint size...  Enlarged to make onscreen check pass easier...
                    onscreen_joint_xyss += 16;
                }
                inworld_joint_xyz += 12;
            }

            // All onscreen locations figured...  Do we have to draw it?
            let mut we_have_to_draw_it = false;
            onscreen_joint_xyss = self.common.fourthbuffer;
            let mut i: u16 = 0;
            while i < self.character.num_onscreen_joint {
                if self.mem.f32(onscreen_joint_xyss) > -self.mem.f32(onscreen_joint_xyss + 12)
                    && self.mem.f32(onscreen_joint_xyss + 4) > -self.mem.f32(onscreen_joint_xyss + 12)
                    && self.mem.f32(onscreen_joint_xyss + 12) > 0.0
                    && self.mem.f32(onscreen_joint_xyss)
                        < self.display.virtual_x + self.mem.f32(onscreen_joint_xyss + 12)
                    && self.mem.f32(onscreen_joint_xyss + 4)
                        < self.display.virtual_y + self.mem.f32(onscreen_joint_xyss + 12)
                {
                    we_have_to_draw_it = true;
                    i = self.character.num_onscreen_joint;
                }
                onscreen_joint_xyss += 16;
                i += 1;
            }
            if !we_have_to_draw_it {
                self.character.onscreen_joint_active = false;
                self.mem.leave(stack);
                return;
            }
            self.display.onscreen_draw_count += 1;
            // Figure out if the cursor is over this character...
            if self.input.mouse_last_object == NULL {
                // Was this mouse over this character last time?
                if self.input.mouse_last_item == self.character.onscreen_joint_character {
                    // Yup, highlight it...
                    if self.character.onscreen_joint_character < MAX_CHARACTER {
                        // But only if we move mouse...  'Cause it's annoying to have characters flashing red all the time...
                        if self.input.mouse_text_timer > 0
                            || self.input.mouse_x != self.input.mouse_last_x
                            || self.input.mouse_y != self.input.mouse_last_y
                        {
                            self.mem[LINE_COLOR] = 255;
                            self.mem[LINE_COLOR + 1] = 64;

                            // Handle mouse over names...
                            self.input.mouse_text_timer = MOUSE_TEXT_TIME;
                            if self.character.onscreen_joint_character < MAX_CHARACTER {
                                // Call the character's script to get its name...
                                self.fast_run_script(
                                    self.object.main_character_script_start
                                        [self.character.onscreen_joint_character as usize],
                                    FAST_FUNCTION_GETNAME,
                                    character_ptr(self.character.onscreen_joint_character as u32),
                                );
                                self.mem.strcpy(MOUSE_TEXT, NAME_STRING);
                            }
                        }
                    }
                }
                // Is it over it now?
                onscreen_joint_xyss = self.common.fourthbuffer;
                i = 0;
                while i < self.character.num_onscreen_joint {
                    self.mem.set_f32(distance_xyz, self.mem.f32(onscreen_joint_xyss) - self.input.mouse_x);
                    dot = self.mem.f32(onscreen_joint_xyss + 4) - self.input.mouse_y;
                    if (dot * dot + self.mem.f32(distance_xyz) * self.mem.f32(distance_xyz))
                        < self.mem.f32(onscreen_joint_xyss + 8) * self.mem.f32(onscreen_joint_xyss + 8)
                    {
                        // What distance are we at?
                        self.mem.set_f32(
                            distance_xyz,
                            self.mem.f32(self.character.onscreen_joint_character_data) - self.mem.f32(CAMERA_XYZ),
                        );
                        self.mem.set_f32(
                            distance_xyz + 4,
                            self.mem.f32(self.character.onscreen_joint_character_data + 4)
                                - self.mem.f32(CAMERA_XYZ + 4),
                        );
                        self.mem.set_f32(
                            distance_xyz + 8,
                            self.mem.f32(self.character.onscreen_joint_character_data + 8)
                                - self.mem.f32(CAMERA_XYZ + 8),
                        );
                        dot = self.mem.f32(distance_xyz) * self.mem.f32(distance_xyz)
                            + self.mem.f32(distance_xyz + 4) * self.mem.f32(distance_xyz + 4)
                            + self.mem.f32(distance_xyz + 8) * self.mem.f32(distance_xyz + 8);
                        if dot < self.input.mouse_character_distance {
                            // Remember that we're over it, but don't color line yet in case there's a better one...
                            self.input.mouse_character_distance = dot;
                            self.input.mouse_current_item = self.character.onscreen_joint_character;
                            i = self.character.num_onscreen_joint;
                        }
                    }
                    onscreen_joint_xyss += 16;
                    i += 1;
                }
            }
        } else {
            // Window rendering mode has to remember this stuff for attached parts...
            self.render.global_bone_data = bone_data;
            self.render.global_num_bone = num_bone;
        }

        // Generate vertex coordinates based on bone locations...
        if bone_frame_data != NULL {
            self.render_bone_frame(base_model_data, bone_data, bone_frame_data);
        }
        let mut num_primitive: u16;
        let mut j: u16;
        let mut k: u16;
        let mut start_xy: [f32; 2] = [0.0; 2];
        let mut d: f32;
        let mut y: f32;
        let mut x: f32;

        'sw1: {
            match if DEVTOOL { mode & 240 } else { WIN_3D_MODEL } {
                WIN_3D_VERTEX => {
                    // Show selected joints...
                    display_texture_off();
                    let joint_position_data = frame_data + 11 + num_bone as u32 * 24;
                    let mut best_data = joint_position_data;
                    if mode & 15 == 11 {
                        let mut primitive_data = joint_data;
                        display_zbuffer_off();
                        for _i in 0..num_joint {
                            d = self.mem.f32(primitive_data);
                            if d < 0.05 {
                                d = 0.05;
                            }
                            self.display_solid_marker(
                                DARK_RED,
                                self.mem.f32(best_data),
                                self.mem.f32(best_data + 4),
                                self.mem.f32(best_data + 8),
                                d,
                            );
                            best_data += 12;
                            primitive_data += 4;
                        }
                        display_zbuffer_on();
                        primitive_data = joint_data;
                        best_data = joint_position_data;
                        for i in 0..num_joint {
                            d = self.mem.f32(primitive_data);
                            if d < 0.05 {
                                d = 0.05;
                            }
                            if self.select_inlist(i) {
                                // Selected joint
                                self.display_marker(
                                    WHITE,
                                    self.mem.f32(best_data),
                                    self.mem.f32(best_data + 4),
                                    self.mem.f32(best_data + 8),
                                    d,
                                );
                            } else {
                                // Unselected joint
                                self.display_marker(
                                    RED,
                                    self.mem.f32(best_data),
                                    self.mem.f32(best_data + 4),
                                    self.mem.f32(best_data + 8),
                                    d,
                                );
                            }
                            best_data += 12;
                            primitive_data += 4;
                        }
                    } else {
                        for i in 0..num_joint {
                            if mode & 15 >= 6 && self.select_inlist(i) {
                                // Selected joint
                                self.display_marker(
                                    WHITE,
                                    self.mem.f32(best_data),
                                    self.mem.f32(best_data + 4),
                                    self.mem.f32(best_data + 8),
                                    0.05,
                                );
                                if self.render.global_rdy_show_joint_numbers {
                                    display_paperdoll_on();
                                    display_texture_on();
                                    self.mem.set_f32(temporary_particle_data, self.mem.f32(best_data));
                                    self.mem.set_f32(temporary_particle_data + 4, self.mem.f32(best_data + 4));
                                    self.mem.set_f32(temporary_particle_data + 8, self.mem.f32(best_data + 8));
                                    self.mem.set_f32(temporary_particle_data + 36, 0.5);
                                    self.mem.set_f32(temporary_particle_data + 40, 0.5);
                                    self.mem.set_u32(temporary_particle_data + 44, self.display.texture_ascii_ptr);
                                    self.mem[temporary_particle_data + 48] = 255;
                                    self.mem[temporary_particle_data + 49] = 255;
                                    self.mem[temporary_particle_data + 50] = 255;
                                    self.mem[temporary_particle_data + 51] = i as u8;
                                    self.mem.set_u16(temporary_particle_data + 56, 0);
                                    self.mem.set_u16(temporary_particle_data + 60, PART_SPIN_ON | PART_NUMBER_ON);
                                    self.mem[temporary_particle_data + 79] = 255;
                                    self.particle_draw(temporary_particle_data);
                                    display_texture_off();
                                    display_paperdoll_off();
                                }
                            } else {
                                // Unselected joint
                                self.display_marker(
                                    RED,
                                    self.mem.f32(best_data),
                                    self.mem.f32(best_data + 4),
                                    self.mem.f32(best_data + 8),
                                    0.05,
                                );
                            }
                            best_data += 12;
                        }
                    }

                    // Show movement offset...
                    if mode & 15 == 13 {
                        self.display_color(GREEN);
                        display_start_line();
                        display_vertex_xyz(0.0, 0.0, 0.0);
                        display_vertex_xyz(self.mem.f32(frame_data + 3), self.mem.f32(frame_data + 7), 0.0);
                        display_end();
                    }

                    // Select vertices on box close...
                    if self.render.selection_close_type == BORDER_SELECT {
                        data = vertex_data;
                        for i in 0..num_vertex {
                            if !self.select_inlist(i) && self.mem[data + 63] as i32 == 0 {
                                (x, y) = self.render_get_point_xy(
                                    self.mem.f32(data),
                                    self.mem.f32(data + 4),
                                    self.mem.f32(data + 8),
                                );
                                if x > self.render.selection_box_tl[X]
                                    && x < self.render.selection_box_br[X]
                                    && y > self.render.selection_box_tl[Y]
                                    && y < self.render.selection_box_br[Y]
                                {
                                    self.select_add(i, data);
                                }
                            }
                            data += 64;
                        }
                    } else if self.render.selection_close_type == BORDER_CROSS_HAIRS
                        && self.render.selection_view != VIEW_3D_XYZ
                    {
                        if mode & 15 != 1 && mode != 38 {
                            if let Some((t1, t2, t3)) =
                                self.render_get_point_xyz(self.input.mouse_x, self.input.mouse_y)
                            {
                                self.mem.set_f32(SELECT_CENTER_XYZ, t1);
                                self.mem.set_f32(SELECT_CENTER_XYZ + 4, t2);
                                self.mem.set_f32(SELECT_CENTER_XYZ + 8, t3);
                            }
                        } else {
                            if self.render.selection_view == VIEW_TOP_XY {
                                if let Some((t4, t5, _)) =
                                    self.render_get_point_xyz(self.input.mouse_x, self.input.mouse_y)
                                {
                                    self.mem.set_f32(SELECT_CENTER_XYZ, t4);
                                    self.mem.set_f32(SELECT_CENTER_XYZ + 4, t5);
                                }
                            } else if self.render.selection_view == VIEW_FRONT_XZ {
                                if let Some((t6, _, t7)) =
                                    self.render_get_point_xyz(self.input.mouse_x, self.input.mouse_y)
                                {
                                    self.mem.set_f32(SELECT_CENTER_XYZ, t6);
                                    self.mem.set_f32(SELECT_CENTER_XYZ + 8, t7);
                                }
                            } else {
                                if let Some((_, t8, t9)) =
                                    self.render_get_point_xyz(self.input.mouse_x, self.input.mouse_y)
                                {
                                    self.mem.set_f32(SELECT_CENTER_XYZ + 4, t8);
                                    self.mem.set_f32(SELECT_CENTER_XYZ + 8, t9);
                                }
                            }
                            if self.input.key_down[SCANCODE_LSHIFT] || self.input.key_down[SCANCODE_RSHIFT] {
                                // Snapped to nearest quarter foot...
                                self.mem.set_f32(
                                    SELECT_CENTER_XYZ,
                                    (self.mem.f32(SELECT_CENTER_XYZ) * 4.0) as i32 as f32 * 0.25,
                                );
                                self.mem.set_f32(
                                    SELECT_CENTER_XYZ + 4,
                                    (self.mem.f32(SELECT_CENTER_XYZ + 4) * 4.0) as i32 as f32 * 0.25,
                                );
                                self.mem.set_f32(
                                    SELECT_CENTER_XYZ + 8,
                                    (self.mem.f32(SELECT_CENTER_XYZ + 8) * 4.0) as i32 as f32 * 0.25,
                                );
                            }
                        }
                        if mode & 15 == 13 {
                            // Movement offset mode...
                            self.mem.set_f32(frame_data + 3, self.mem.f32(SELECT_CENTER_XYZ));
                            self.mem.set_f32(frame_data + 7, self.mem.f32(SELECT_CENTER_XYZ + 4));
                            if self.input.key_down[SCANCODE_LSHIFT] || self.input.key_down[SCANCODE_RSHIFT] {
                                // Snap to 0 on x axis...
                                self.mem.set_f32(frame_data + 3, 0.0);
                            }
                        }
                        self.select_update_xyz();
                    } else if self.render.selection_close_type == BORDER_POINT_PICK {
                        let mut best_vertex: u16 = 65535;
                        let mut best_depth: f32 = 99999.0;
                        if mode & 15 >= 6 {
                            // Selecting joints
                            data = joint_position_data;
                            j = 12;
                            k = num_joint;
                        } else {
                            // Selecting vertices
                            data = vertex_data;
                            j = 64;
                            k = num_vertex;
                        }

                        // Look through the coordinates
                        for i in 0..k {
                            if !self.select_inlist(i) {
                                // Check hidden flag...
                                let mut found_connection = true;
                                if j == 64 && self.mem[data + 63] != 0 {
                                    found_connection = false;
                                }
                                if found_connection {
                                    (x, y, d) = self.render_get_point_xyd(
                                        self.mem.f32(data),
                                        self.mem.f32(data + 4),
                                        self.mem.f32(data + 8),
                                    );
                                    x -= self.input.mouse_x;
                                    y -= self.input.mouse_y;
                                    x = sqrt(x * x + y * y);
                                    if x < 5.0 && d < best_depth {
                                        best_depth = d;
                                        best_vertex = i;
                                        best_data = data;
                                    }
                                }
                            }
                            data += j as u32;
                        }
                        if best_vertex != 65535 {
                            self.select_add(best_vertex, best_data);
                        }
                    } else if self.render.selection_close_type == BORDER_MOVE
                        && self.render.selection_view != VIEW_3D_XYZ
                    {
                        if self.render.select_move_on {
                            if let Some((t10, t11, t12)) =
                                self.render_get_point_xyz(self.input.mouse_x, self.input.mouse_y)
                            {
                                self.mem.set_f32(SELECT_OFFSET_XYZ, t10);
                                self.mem.set_f32(SELECT_OFFSET_XYZ + 4, t11);
                                self.mem.set_f32(SELECT_OFFSET_XYZ + 8, t12);
                            }
                            self.render_model_move();
                            if mode & 15 == 8 && self.render.select_num > 0 {
                                self.render_fix_model_to_bone_length(start_data, frame, 9999);
                            }
                        } else {
                            if let Some((t13, t14, t15)) =
                                self.render_get_point_xyz(self.input.mouse_x, self.input.mouse_y)
                            {
                                self.mem.set_f32(SELECT_CENTER_XYZ, t13);
                                self.mem.set_f32(SELECT_CENTER_XYZ + 4, t14);
                                self.mem.set_f32(SELECT_CENTER_XYZ + 8, t15);
                            }
                            self.select_update_xyz();
                            if (mode & 15) < 6 {
                                for i in 0..self.render.select_num {
                                    self.render_attach_vertex_to_bone(
                                        start_data,
                                        frame,
                                        self.render.select_list[i as usize],
                                    );
                                    self.render_crunch_vertex(
                                        start_data,
                                        frame,
                                        self.render.select_list[i as usize],
                                        true,
                                        0,
                                    );
                                }
                            } else {
                                if !self.input.key_down[SCANCODE_LSHIFT] && !self.input.key_down[SCANCODE_RSHIFT] {
                                    {
                                        self.render.select_num = 0;
                                    }
                                }
                            }
                        }
                    } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_ALL {
                        data = vertex_data;
                        for i in 0..num_vertex {
                            if !self.select_inlist(i) && self.mem[data + 63] as i32 == 0 {
                                self.select_add(i, data);
                            }
                            data += 64;
                        }
                        self.render.selection_close_type = 0;
                    } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_INVERT {
                        data = vertex_data;
                        for i in 0..num_vertex {
                            if !self.select_inlist(i) {
                                if self.mem[data + 63] as i32 == 0 {
                                    self.select_add(i, data);
                                }
                            } else {
                                // Items with a NULL data get removed later
                                self.mem.set_u32(SELECT_DATA + self.render.select_index as u32 * 4, NULL);
                            }
                            data += 64;
                        }
                        let mut i: u16 = 0;
                        while i < self.render.select_num {
                            if self.mem.u32(SELECT_DATA + i as u32 * 4) == NULL {
                                self.select_remove(i);
                                i -= 1;
                            }
                            i += 1;
                        }
                        self.render.selection_close_type = 0;
                    } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_CONNECTED {
                        // Flag all of our original vertices
                        for i in 0..self.render.select_num {
                            self.render.select_flag[i as usize] = 1;
                        }
                        // Look for any new vertices that are connected to an original vertex by means of a strip
                        data = vertex_data;
                        for i in 0..num_vertex {
                            if !self.select_inlist(i) && self.mem[data + 63] as i32 == 0 {
                                // Check if there's a connection
                                let mut found_connection = false;
                                best_data = texture_data;
                                for _m in 0..MAX_DDD_TEXTURE {
                                    let texture_mode = self.mem[best_data];
                                    best_data += 1;
                                    if texture_mode != 0 {
                                        best_data += 2;

                                        // Strips...
                                        num_primitive = self.mem.u16(best_data);
                                        best_data += 2;
                                        for _j in 0..num_primitive {
                                            let num_primitive_vertex = self.mem.u16(best_data);
                                            best_data += 2;
                                            let mut best_vertex: u16 = 0;
                                            let primitive_data = best_data;
                                            for _k in 0..num_primitive_vertex {
                                                let vertex = self.mem.u16(best_data);
                                                best_data += 4;
                                                if vertex == i {
                                                    best_vertex = 1;
                                                }
                                            }
                                            if best_vertex != 0 {
                                                best_data = primitive_data;
                                                for _k in 0..num_primitive_vertex {
                                                    let vertex = self.mem.u16(best_data);
                                                    best_data += 4;
                                                    if self.select_inlist(vertex)
                                                        && self.render.select_flag[self.render.select_index as usize]
                                                            != 0
                                                    {
                                                        found_connection = true;
                                                    }
                                                }
                                            }
                                        }

                                        // Skip fans...
                                        num_primitive = self.mem.u16(best_data);
                                        best_data += 2;
                                        for _j in 0..num_primitive {
                                            let num_primitive_vertex = self.mem.u16(best_data);
                                            best_data += 2;
                                            for _k in 0..num_primitive_vertex {
                                                best_data += 4;
                                            }
                                        }
                                    }
                                }
                                if found_connection {
                                    self.select_add(i, data);
                                    self.render.select_flag[self.render.select_num as usize - 1] = 0;
                                }
                            }
                            data += 64;
                        }
                        self.render.selection_close_type = 0;
                    }

                    // Show all of the vertices and their normals
                    data = vertex_data;
                    for i in 0..num_vertex {
                        // Check hidden flag...
                        if self.mem[data + 63] as i32 == 0 {
                            if (mode & 15) < 6 && self.select_inlist(i) {
                                // Selected vertex
                                if self.mem[data + 14] & 128 != 0 {
                                    // Anchor flag'd vertex...  !!!ANCHOR!!!
                                    self.display_marker(
                                        YELLOW,
                                        self.mem.f32(data),
                                        self.mem.f32(data + 4),
                                        self.mem.f32(data + 8),
                                        0.05,
                                    );
                                } else {
                                    // Normal selected vertex...
                                    self.display_marker(
                                        WHITE,
                                        self.mem.f32(data),
                                        self.mem.f32(data + 4),
                                        self.mem.f32(data + 8),
                                        0.05,
                                    );
                                }

                                // Do anchor switch key...  !!!ANCHOR!!!
                                if self.render.do_anchor_swap {
                                    self.mem[data + 14] += 128;
                                }
                            } else {
                                // Unselected vertex
                                if self.mem[data + 14] & 128 != 0 {
                                    // Anchor flag'd vertex...  !!!ANCHOR!!!
                                    self.display_marker(
                                        GOLD,
                                        self.mem.f32(data),
                                        self.mem.f32(data + 4),
                                        self.mem.f32(data + 8),
                                        0.05,
                                    );
                                } else {
                                    // Normal vertex...
                                    self.display_marker(
                                        GREEN,
                                        self.mem.f32(data),
                                        self.mem.f32(data + 4),
                                        self.mem.f32(data + 8),
                                        0.05,
                                    );
                                }
                            }
                            // Normal
                            display_start_line();
                            self.display_vertex(data);
                            display_vertex_xyz(
                                self.mem.f32(data) + self.mem.f32(data + 15) * 0.15,
                                self.mem.f32(data + 4) + self.mem.f32(data + 19) * 0.15,
                                self.mem.f32(data + 8) + self.mem.f32(data + 23) * 0.15,
                            );
                            display_end();
                        }
                        data += 64;
                    }
                    if self.render.do_anchor_swap {
                        self.render.do_anchor_swap = false;
                    }
                    // Display the crosshairs...
                    if (mode & 15 >= 1 && (mode & 15) <= 4) || mode & 15 == 6 {
                        self.display_marker(
                            WHITE,
                            self.mem.f32(SELECT_CENTER_XYZ),
                            self.mem.f32(SELECT_CENTER_XYZ + 4),
                            self.mem.f32(SELECT_CENTER_XYZ + 8),
                            500.00,
                        );
                    }
                    display_texture_on();
                }
                WIN_3D_BONE => {
                    // Show all of the joints
                    display_texture_off();
                    data = frame_data + 11;
                    let best_data = data;
                    data += num_bone as u32 * 24;
                    let joint_position_data = data;
                    // Show all of the bones
                    data = bone_data;
                    for _i in 0..num_bone {
                        if self.mem[data] == 0 {
                            self.display_color(WHITE);
                        } else {
                            self.display_color(INSTRUMENT_COLOR + (self.mem[data] & 7) as u32 * 4);
                        }
                        data += 1;
                        j = self.mem.u16(data);
                        data += 2;
                        k = self.mem.u16(data);
                        data += 2;
                        j = (j << 3) + (j << 2);
                        k = (k << 3) + (k << 2);
                        display_start_line();
                        self.display_vertex(joint_position_data + j as u32);
                        self.display_vertex(joint_position_data + k as u32);
                        display_end();
                        data += 4;
                    }
                    // Show all of the forward normals
                    self.display_color(GOLD);
                    data = bone_data;
                    for i in 0..num_bone {
                        data += 1;
                        j = self.mem.u16(data);
                        data += 2;
                        k = self.mem.u16(data);
                        data += 2;
                        j *= 12;
                        k *= 12;
                        let m = i * 24;
                        display_start_line();
                        x = 0.60 * self.mem.f32(joint_position_data + j as u32)
                            + 0.40 * self.mem.f32(joint_position_data + k as u32);
                        y = 0.60 * self.mem.f32(joint_position_data + j as u32 + 4)
                            + 0.40 * self.mem.f32(joint_position_data + k as u32 + 4);
                        let mut z = 0.60 * self.mem.f32(joint_position_data + j as u32 + 8)
                            + 0.40 * self.mem.f32(joint_position_data + k as u32 + 8);
                        display_vertex_xyz(x, y, z);
                        x = 0.50
                            * (self.mem.f32(joint_position_data + j as u32)
                                + self.mem.f32(joint_position_data + k as u32));
                        y = 0.50
                            * (self.mem.f32(joint_position_data + j as u32 + 4)
                                + self.mem.f32(joint_position_data + k as u32 + 4));
                        z = 0.50
                            * (self.mem.f32(joint_position_data + j as u32 + 8)
                                + self.mem.f32(joint_position_data + k as u32 + 8));
                        x += 0.25 * self.mem.f32(best_data + m as u32);
                        y += 0.25 * self.mem.f32(best_data + m as u32 + 4);
                        z += 0.25 * self.mem.f32(best_data + m as u32 + 8);
                        display_vertex_xyz(x, y, z);
                        display_end();

                        display_start_line();
                        display_vertex_xyz(x, y, z);
                        x = 0.40 * self.mem.f32(joint_position_data + j as u32)
                            + 0.60 * self.mem.f32(joint_position_data + k as u32);
                        y = 0.40 * self.mem.f32(joint_position_data + j as u32 + 4)
                            + 0.60 * self.mem.f32(joint_position_data + k as u32 + 4);
                        z = 0.40 * self.mem.f32(joint_position_data + j as u32 + 8)
                            + 0.60 * self.mem.f32(joint_position_data + k as u32 + 8);
                        display_vertex_xyz(x, y, z);
                        display_end();
                        data += 4;
                    }

                    // Show all of the side normals
                    self.display_color(GOLD);
                    data = bone_data;
                    for i in 0..num_bone {
                        data += 1;
                        j = self.mem.u16(data);
                        data += 2;
                        k = self.mem.u16(data);
                        data += 2;
                        j *= 12;
                        k *= 12;
                        let m = i * 24 + 12;
                        display_start_line();
                        x = 0.60 * self.mem.f32(joint_position_data + j as u32)
                            + 0.40 * self.mem.f32(joint_position_data + k as u32);
                        y = 0.60 * self.mem.f32(joint_position_data + j as u32 + 4)
                            + 0.40 * self.mem.f32(joint_position_data + k as u32 + 4);
                        let mut z = 0.60 * self.mem.f32(joint_position_data + j as u32 + 8)
                            + 0.40 * self.mem.f32(joint_position_data + k as u32 + 8);
                        display_vertex_xyz(x, y, z);
                        x = 0.50
                            * (self.mem.f32(joint_position_data + j as u32)
                                + self.mem.f32(joint_position_data + k as u32));
                        y = 0.50
                            * (self.mem.f32(joint_position_data + j as u32 + 4)
                                + self.mem.f32(joint_position_data + k as u32 + 4));
                        z = 0.50
                            * (self.mem.f32(joint_position_data + j as u32 + 8)
                                + self.mem.f32(joint_position_data + k as u32 + 8));
                        x += 0.25 * self.mem.f32(best_data + m as u32);
                        y += 0.25 * self.mem.f32(best_data + m as u32 + 4);
                        z += 0.25 * self.mem.f32(best_data + m as u32 + 8);
                        display_vertex_xyz(x, y, z);
                        display_end();

                        display_start_line();
                        display_vertex_xyz(x, y, z);
                        x = 0.40 * self.mem.f32(joint_position_data + j as u32)
                            + 0.60 * self.mem.f32(joint_position_data + k as u32);
                        y = 0.40 * self.mem.f32(joint_position_data + j as u32 + 4)
                            + 0.60 * self.mem.f32(joint_position_data + k as u32 + 4);
                        z = 0.40 * self.mem.f32(joint_position_data + j as u32 + 8)
                            + 0.60 * self.mem.f32(joint_position_data + k as u32 + 8);
                        display_vertex_xyz(x, y, z);
                        display_end();
                        data += 4;
                    }

                    display_texture_on();
                }
                WIN_3D_BONE_UPDATE => {
                    if !self.render.select_move_on || mode & 15 != 0 {
                        self.render_bone_frame(base_model_data, bone_data, frame_data + 11);
                        self.render_pregenerate_normals(start_data, frame, 0);
                    }
                }
                WIN_3D_TEXVERTEX => {
                    // Show all of the texture vertices
                    display_texture_off();
                    data = tex_vertex_data;
                    for i in 0..num_tex_vertex {
                        x = self.mem.f32(data);
                        data += 4;
                        y = self.mem.f32(data);
                        data += 4;
                        x = x * self.script.script_window_scale * 25.0 + self.script.script_window_x;
                        y = y * self.script.script_window_scale * 25.0 + self.script.script_window_y;
                        if self.select_inlist(i) {
                            // Selected texture vertex
                            self.display_2d_marker(WHITE, x, y, 2.0);
                        } else {
                            // Unselected texture vertex
                            self.display_2d_marker(GREEN, x, y, 2.0);
                        }
                    }

                    // Select tex vertices on box close...
                    if self.render.selection_close_type == BORDER_SELECT {
                        data = tex_vertex_data;
                        for i in 0..num_tex_vertex {
                            x = self.mem.f32(data);
                            y = self.mem.f32(data + 4);
                            x = x * self.script.script_window_scale * 25.0 + self.script.script_window_x;
                            y = y * self.script.script_window_scale * 25.0 + self.script.script_window_y;
                            if !self.select_inlist(i)
                                && x > self.render.selection_box_tl[X] - 1.0
                                && x < self.render.selection_box_br[X] + 1.0
                                && y > self.render.selection_box_tl[Y] - 1.0
                                && y < self.render.selection_box_br[Y] + 1.0
                            {
                                self.select_add(i, data);
                            }
                            data += 8;
                        }
                    } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_ALL {
                        data = tex_vertex_data;
                        for i in 0..num_tex_vertex {
                            if !self.select_inlist(i) {
                                self.select_add(i, data);
                            }
                            data += 8;
                        }
                        self.render.selection_close_type = 0;
                    } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_INVERT {
                        data = tex_vertex_data;
                        for i in 0..num_tex_vertex {
                            if !self.select_inlist(i) {
                                self.select_add(i, data);
                            } else {
                                // Items with a NULL data get removed later
                                self.mem.set_u32(SELECT_DATA + self.render.select_index as u32 * 4, NULL);
                            }
                            data += 8;
                        }
                        let mut i: u16 = 0;
                        while i < self.render.select_num {
                            if self.mem.u32(SELECT_DATA + i as u32 * 4) == NULL {
                                self.select_remove(i);
                                i -= 1;
                            }
                            i += 1;
                        }
                        self.render.selection_close_type = 0;
                    } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_CONNECTED {
                        // Flag all of our original vertices
                        for i in 0..self.render.select_num {
                            self.render.select_flag[i as usize] = 1;
                        }
                        // Look for any new vertices that are connected to an original vertex by means of a strip
                        data = tex_vertex_data;
                        for i in 0..num_tex_vertex {
                            if !self.select_inlist(i) {
                                // Check if there's a connection
                                let mut found_connection = false;
                                let mut best_data = texture_data;
                                for _m in 0..MAX_DDD_TEXTURE {
                                    let texture_mode = self.mem[best_data];
                                    best_data += 1;
                                    if texture_mode != 0 {
                                        best_data += 2;

                                        // Strips...
                                        num_primitive = self.mem.u16(best_data);
                                        best_data += 2;
                                        for _j in 0..num_primitive {
                                            let num_primitive_vertex = self.mem.u16(best_data);
                                            best_data += 2;
                                            let mut best_vertex: u16 = 0;
                                            let primitive_data = best_data;
                                            for _k in 0..num_primitive_vertex {
                                                best_data += 2;
                                                let vertex = self.mem.u16(best_data);
                                                best_data += 2;
                                                if vertex == i {
                                                    best_vertex = 1;
                                                }
                                            }
                                            if best_vertex != 0 {
                                                best_data = primitive_data;
                                                for _k in 0..num_primitive_vertex {
                                                    best_data += 2;
                                                    let vertex = self.mem.u16(best_data);
                                                    best_data += 2;
                                                    if self.select_inlist(vertex)
                                                        && self.render.select_flag[self.render.select_index as usize]
                                                            != 0
                                                    {
                                                        found_connection = true;
                                                    }
                                                }
                                            }
                                        }

                                        // Skip fans...
                                        num_primitive = self.mem.u16(best_data);
                                        best_data += 2;
                                        for _j in 0..num_primitive {
                                            let num_primitive_vertex = self.mem.u16(best_data);
                                            best_data += 2;
                                            for _k in 0..num_primitive_vertex {
                                                best_data += 4;
                                            }
                                        }
                                    }
                                }
                                if found_connection {
                                    self.select_add(i, data);
                                    self.render.select_flag[self.render.select_num as usize - 1] = 0;
                                }
                            }
                            data += 8;
                        }
                        self.render.selection_close_type = 0;
                    } else if self.render.selection_close_type == BORDER_MOVE {
                        if self.render.select_move_on {
                            self.mem.set_f32(
                                SELECT_OFFSET_XYZ,
                                (self.input.mouse_x - self.script.script_window_x)
                                    / (25.0 * self.script.script_window_scale),
                            );
                            self.mem.set_f32(
                                SELECT_OFFSET_XYZ + 4,
                                (self.input.mouse_y - self.script.script_window_y)
                                    / (25.0 * self.script.script_window_scale),
                            );
                            self.render_tex_move(true);
                        } else {
                            self.mem.set_f32(
                                SELECT_CENTER_XYZ,
                                (self.input.mouse_x - self.script.script_window_x)
                                    / (25.0 * self.script.script_window_scale),
                            );
                            self.mem.set_f32(
                                SELECT_CENTER_XYZ + 4,
                                (self.input.mouse_y - self.script.script_window_y)
                                    / (25.0 * self.script.script_window_scale),
                            );
                            self.select_update_xy();
                        }
                        self.render.selection_close_type = 0;
                    } else if self.render.selection_close_type == BORDER_CROSS_HAIRS {
                        self.mem.set_f32(
                            SELECT_CENTER_XYZ,
                            (self.input.mouse_x - self.script.script_window_x)
                                / (25.0 * self.script.script_window_scale),
                        );
                        self.mem.set_f32(
                            SELECT_CENTER_XYZ + 4,
                            (self.input.mouse_y - self.script.script_window_y)
                                / (25.0 * self.script.script_window_scale),
                        );
                        self.render.selection_close_type = 0;
                    }

                    // Show all of the texture lines
                    self.display_color(GREEN);
                    for i in 0..MAX_DDD_TEXTURE {
                        let texture_mode = self.mem[texture_data];
                        texture_data += 1;
                        if texture_mode != 0 {
                            texture_data += 2;
                            // Strips...
                            if i == main_alpha as u16 {
                                // Main alpha used for TEXVERTEX mode to tell which texture is being drawn, so we know which lines to slap down...
                                num_primitive = self.mem.u16(texture_data);
                                texture_data += 2;
                                for _j in 0..num_primitive {
                                    let num_primitive_vertex = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    display_start_line_loop();
                                    for _k in 0..num_primitive_vertex {
                                        texture_data += 2;
                                        let tex_vertex = self.mem.u16(texture_data);
                                        texture_data += 2;
                                        x = self.mem.f32(tex_vertex_data + ((tex_vertex as u32) << 3));
                                        y = self.mem.f32(tex_vertex_data + 4 + ((tex_vertex as u32) << 3));
                                        x = x * self.script.script_window_scale * 25.0 + self.script.script_window_x;
                                        y = y * self.script.script_window_scale * 25.0 + self.script.script_window_y;
                                        display_vertex_xyz(x, y, 0.0);
                                    }
                                    display_end();
                                }
                            } else {
                                num_primitive = self.mem.u16(texture_data);
                                texture_data += 2;
                                for _j in 0..num_primitive {
                                    let num_primitive_vertex = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    for _k in 0..num_primitive_vertex {
                                        texture_data += 4;
                                    }
                                }
                            }

                            // Fans...
                            num_primitive = self.mem.u16(texture_data);
                            texture_data += 2;
                            for _j in 0..num_primitive {
                                let num_primitive_vertex = self.mem.u16(texture_data);
                                texture_data += 2;
                                for _k in 0..num_primitive_vertex {
                                    texture_data += 4;
                                }
                            }
                        }
                    }
                    display_texture_on();
                }
                WIN_3D_SKIN_FROM_CAMERA => {
                    break 'sw1;
                }
                WIN_3D_MODEL => {
                    let texture_data_start = texture_data;

                    // Draw all visible cartoon lines (for solid characters)
                    // !!!BAD!!!
                    // !!!BAD!!!  Optimize this!!!  Especially with vertex = ((blah))...  data = vertex_data + (vertex<<6)...  No need to do first assignment...
                    // !!!BAD!!!
                    // Draw the character model
                    let color_argument = self.mem.u32(texture_file_data_block + 16);
                    for i in 0..MAX_DDD_TEXTURE {
                        let texture_mode = self.mem[texture_data];
                        texture_data += 1;
                        if texture_mode != 0 {
                            // Funky thing to make layer'd triangles not blip - since we don't do multitexturing...
                            display_depth_layer(i as i32);

                            let texture_flags = self.mem[texture_data];
                            texture_data += 1;
                            let texture_alpha = self.mem[texture_data];
                            texture_data += 1;

                            // Tell the graphics card which texture we're gonna use...
                            if petrify {
                                // Use the petrify texture...
                                if texture_flags & RENDER_ENVIRO_FLAG != 0 {
                                    // DWhite.RGB...
                                    display_pick_texture(self.display.texture_petrify);
                                } else if self.mem.u32(texture_file_data_block) == NULL {
                                    // Shouldn't happen...
                                    display_pick_texture(0);
                                } else {
                                    if self.mem.u32(self.mem.u32(texture_file_data_block) + 2)
                                        == self.display.texture_armor
                                    {
                                        // Use the stone armor texture...
                                        display_pick_texture(self.display.texture_armorst);
                                    } else {
                                        // Use the actual texture...  Okay for things like eyes that don't have
                                        // any color to 'em...
                                        display_pick_texture(self.mem.u32(self.mem.u32(texture_file_data_block) + 2));
                                    }
                                }
                            } else {
                                // Use the model's texture...
                                if self.mem.u32(texture_file_data_block) == NULL {
                                    // Shouldn't happen...
                                    display_pick_texture(0);
                                } else {
                                    display_pick_texture(self.mem.u32(self.mem.u32(texture_file_data_block) + 2));
                                }
                            }

                            // Check color flags...
                            if texture_flags & RENDER_COLOR_FLAG != 0 {
                                if petrify {
                                    self.mem[COLOR_TEMP] = 163;
                                    self.mem[COLOR_TEMP + 1] = 147;
                                    self.mem[COLOR_TEMP + 2] = 126;
                                } else {
                                    self.mem[COLOR_TEMP] = (color_argument >> 16) as u8;
                                    self.mem[COLOR_TEMP + 1] = (color_argument >> 8) as u8;
                                    self.mem[COLOR_TEMP + 2] = color_argument as u8;
                                }
                            } else {
                                self.mem[COLOR_TEMP] = 255;
                                self.mem[COLOR_TEMP + 1] = 255;
                                self.mem[COLOR_TEMP + 2] = 255;
                            }

                            // Check transparency flags...
                            if texture_flags & RENDER_LIGHT_FLAG != 0 {
                                display_blend_light();
                                self.mem[COLOR_TEMP + 3] = ((main_alpha as i32 * texture_alpha as i32) >> 8) as u8;
                                self.display_color_alpha(COLOR_TEMP);
                            } else {
                                // Tint the object's color by the lighting values we setup earlier...
                                self.mem[COLOR_TEMP] = ((self.mem[COLOR_TEMP] as i32
                                    * self.render.global_render_light_color_rgb[0] as i32)
                                    >> 8) as u8;
                                self.mem[COLOR_TEMP + 1] = ((self.mem[COLOR_TEMP + 1] as i32
                                    * self.render.global_render_light_color_rgb[1] as i32)
                                    >> 8) as u8;
                                self.mem[COLOR_TEMP + 2] = ((self.mem[COLOR_TEMP + 2] as i32
                                    * self.render.global_render_light_color_rgb[2] as i32)
                                    >> 8) as u8;
                                if main_alpha < 255 || texture_alpha < 255 {
                                    if texture_alpha < 255 {
                                        display_zbuffer_write_off();
                                    }
                                    display_blend_trans();
                                    self.mem[COLOR_TEMP + 3] = ((main_alpha as i32 * texture_alpha as i32) >> 8) as u8;
                                    if texture_flags & RENDER_EYE_FLAG != 0 {
                                        // Make eyes always bright, regardless of invisibility amount...
                                        self.mem[COLOR_TEMP + 3] = ((255 + self.mem[COLOR_TEMP + 3] as i32) >> 1) as u8;
                                    }
                                    self.display_color_alpha(COLOR_TEMP);
                                } else {
                                    display_blend_off();
                                    self.display_color(COLOR_TEMP);
                                }
                            }

                            // Are we doing paperdoll style transparency?
                            if texture_flags & RENDER_PAPER_FLAG != 0 {
                                display_paperdoll_on();
                            }

                            // Figure out if we're not culling...
                            if texture_flags & RENDER_NOCULL_FLAG != 0 {
                                display_cull_off();
                            }

                            // Which type of texturing are we doing?
                            if texture_flags & RENDER_ENVIRO_FLAG != 0 {
                                // Environment mapped...
                                let texture_matrix = ROTATE_ENVIRO_MATRIX;

                                // Are we doing cartoon (positional) lighting?
                                if texture_flags & RENDER_CARTOON_FLAG != 0 {
                                    // Pan around texture to simulate light direction...
                                    start_xy[X] = self.render.global_render_light_offset_xy[X];
                                    start_xy[Y] = self.render.global_render_light_offset_xy[Y];
                                } else {
                                    // Simple texture map...
                                    start_xy[X] = 0.5;
                                    start_xy[Y] = 0.5;
                                }

                                // Strips...
                                num_primitive = self.mem.u16(texture_data);
                                texture_data += 2;
                                for _j in 0..num_primitive {
                                    let num_primitive_vertex = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    display_start_strip();
                                    for _k in 0..num_primitive_vertex {
                                        let vertex = self.mem.u16(texture_data);
                                        texture_data += 4;
                                        data = vertex_data + ((vertex as u32) << 6);
                                        self.mem.set_f32(
                                            texpos_xy,
                                            self.mem.f32(data + 15) * self.mem.f32(texture_matrix)
                                                + self.mem.f32(data + 19) * self.mem.f32(texture_matrix + 4)
                                                + self.mem.f32(data + 23) * self.mem.f32(texture_matrix + 8)
                                                + start_xy[X],
                                        );
                                        self.mem.set_f32(
                                            texpos_xy + 4,
                                            self.mem.f32(data + 15) * self.mem.f32(texture_matrix + 12)
                                                + self.mem.f32(data + 19) * self.mem.f32(texture_matrix + 16)
                                                + self.mem.f32(data + 23) * self.mem.f32(texture_matrix + 20)
                                                + start_xy[Y],
                                        );
                                        self.display_texpos(texpos_xy);
                                        self.display_vertex(data);
                                    }
                                    display_end();
                                }

                                // Fans...
                                num_primitive = self.mem.u16(texture_data);
                                texture_data += 2;
                                for _j in 0..num_primitive {
                                    let num_primitive_vertex = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    display_start_fan();
                                    for _k in 0..num_primitive_vertex {
                                        let vertex = self.mem.u16(texture_data);
                                        texture_data += 4;
                                        data = vertex_data + ((vertex as u32) << 6);
                                        self.mem.set_f32(
                                            texpos_xy,
                                            self.mem.f32(data + 15) * self.mem.f32(texture_matrix)
                                                + self.mem.f32(data + 19) * self.mem.f32(texture_matrix + 4)
                                                + self.mem.f32(data + 23) * self.mem.f32(texture_matrix + 8)
                                                + start_xy[X],
                                        );
                                        self.mem.set_f32(
                                            texpos_xy + 4,
                                            self.mem.f32(data + 15) * self.mem.f32(texture_matrix + 12)
                                                + self.mem.f32(data + 19) * self.mem.f32(texture_matrix + 16)
                                                + self.mem.f32(data + 23) * self.mem.f32(texture_matrix + 20)
                                                + start_xy[Y],
                                        );
                                        self.display_texpos(texpos_xy);
                                        self.display_vertex(data);
                                    }
                                    display_end();
                                }
                            } else {
                                // Non-enviroment map'd textured...
                                if texture_flags & RENDER_EYE_FLAG != 0 {
                                    // Texture is an eye texture...  That means its tex vertex locations are offset by the
                                    // eye_quad_xy thing...
                                    if texture_flags & RENDER_CARTOON_FLAG != 0 {
                                        if texture_flags & RENDER_NO_LINE_FLAG != 0 {
                                            // Quick quads animation (for gears)...
                                            start_xy[X] = self.render.eye_quad_xy[(eye_frame >> 1 & 3) as usize][X];
                                            start_xy[Y] = self.render.eye_quad_xy[(eye_frame >> 1 & 3) as usize][Y];
                                        } else {
                                            // Smoothly scrolling texture...
                                            start_xy[X] = 0.0;
                                            start_xy[Y] = eye_frame as f32 * 0.03125;
                                        }
                                    } else {
                                        // Normal bounced animation...  0, 1, 2, 3, 2, 1...
                                        eye_frame &= 31;
                                        start_xy[X] = self.render.eye_quad_xy
                                            [self.render.eye_frame_quad[eye_frame as usize] as usize][X];
                                        start_xy[Y] = self.render.eye_quad_xy
                                            [self.render.eye_frame_quad[eye_frame as usize] as usize][Y];
                                    }
                                    num_primitive = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    for _j in 0..num_primitive {
                                        let num_primitive_vertex = self.mem.u16(texture_data);
                                        texture_data += 2;
                                        display_start_strip();
                                        for _k in 0..num_primitive_vertex {
                                            let vertex = self.mem.u16(texture_data);
                                            texture_data += 2;
                                            let tex_vertex = self.mem.u16(texture_data);
                                            texture_data += 2;
                                            data = tex_vertex_data + ((tex_vertex as u32) << 3);
                                            self.mem.set_f32(texpos_xy, self.mem.f32(data) + start_xy[X]);
                                            data += 4;
                                            self.mem.set_f32(texpos_xy + 4, self.mem.f32(data) + start_xy[Y]);
                                            self.display_texpos(texpos_xy);
                                            data = vertex_data + ((vertex as u32) << 6);
                                            self.display_vertex(data);
                                        }
                                        display_end();
                                    }

                                    // Fans...
                                    num_primitive = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    for _j in 0..num_primitive {
                                        let num_primitive_vertex = self.mem.u16(texture_data);
                                        texture_data += 2;
                                        display_start_fan();
                                        for _k in 0..num_primitive_vertex {
                                            let vertex = self.mem.u16(texture_data);
                                            texture_data += 2;
                                            let tex_vertex = self.mem.u16(texture_data);
                                            texture_data += 2;
                                            data = tex_vertex_data + ((tex_vertex as u32) << 3);
                                            self.mem.set_f32(texpos_xy, self.mem.f32(data) + start_xy[X]);
                                            data += 4;
                                            self.mem.set_f32(texpos_xy + 4, self.mem.f32(data) + start_xy[Y]);
                                            self.display_texpos(texpos_xy);
                                            data = vertex_data + ((vertex as u32) << 6);
                                            self.display_vertex(data);
                                        }
                                        display_end();
                                    }
                                } else {
                                    // Just a normal simple, everyday texture...
                                    // Strips...
                                    num_primitive = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    for _j in 0..num_primitive {
                                        let num_primitive_vertex = self.mem.u16(texture_data);
                                        texture_data += 2;
                                        display_start_strip();
                                        for _k in 0..num_primitive_vertex {
                                            let vertex = self.mem.u16(texture_data);
                                            texture_data += 2;
                                            let tex_vertex = self.mem.u16(texture_data);
                                            texture_data += 2;
                                            data = tex_vertex_data + ((tex_vertex as u32) << 3);
                                            self.display_texpos(data);
                                            data = vertex_data + ((vertex as u32) << 6);
                                            self.display_vertex(data);
                                        }
                                        display_end();
                                    }

                                    // Fans...
                                    num_primitive = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    for _j in 0..num_primitive {
                                        let num_primitive_vertex = self.mem.u16(texture_data);
                                        texture_data += 2;
                                        display_start_fan();
                                        for _k in 0..num_primitive_vertex {
                                            let vertex = self.mem.u16(texture_data);
                                            texture_data += 2;
                                            let tex_vertex = self.mem.u16(texture_data);
                                            texture_data += 2;
                                            data = tex_vertex_data + ((tex_vertex as u32) << 3);
                                            self.display_texpos(data);
                                            data = vertex_data + ((vertex as u32) << 6);
                                            self.display_vertex(data);
                                        }
                                        display_end();
                                    }
                                }
                            }

                            // Turn culling back on...
                            if texture_flags & RENDER_NOCULL_FLAG != 0 {
                                display_cull_on();
                            }

                            // Turn paperdoll off...
                            if texture_flags & RENDER_PAPER_FLAG != 0 {
                                display_paperdoll_off();
                            }

                            // Turn z writes back on...
                            if texture_flags & RENDER_LIGHT_FLAG == 0 && texture_alpha < 255 {
                                display_zbuffer_write_on();
                            }
                        }
                        texture_file_data_block += 4;
                    }
                    if self.display.line_mode & 1 != 0 {
                        texture_data = texture_data_start;
                        display_texture_off();
                        display_cull_frontface();
                        display_blend_off();
                        self.display_color(LINE_COLOR);
                        for i in 0..MAX_DDD_TEXTURE {
                            let texture_mode = self.mem[texture_data];
                            texture_data += 1;
                            if texture_mode != 0 {
                                // Funky thing to make layer'd triangles not blip - since we don't do multitexturing...
                                display_depth_layer(i as i32);

                                let texture_flags = self.mem[texture_data];
                                texture_data += 1;
                                texture_data += 1;

                                // Which type of texturing are we doing?
                                if texture_flags & RENDER_NO_LINE_FLAG != 0 {
                                    // We're just skipping this texture...
                                    num_primitive = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    for _j in 0..num_primitive {
                                        let num_primitive_vertex = self.mem.u16(texture_data);
                                        texture_data += 2;
                                        texture_data += 4 * num_primitive_vertex as u32;
                                    }
                                    num_primitive = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    for _j in 0..num_primitive {
                                        let num_primitive_vertex = self.mem.u16(texture_data);
                                        texture_data += 2;
                                        texture_data += 4 * num_primitive_vertex as u32;
                                    }
                                } else {
                                    // Draw all of the silly backface things...
                                    num_primitive = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    for _j in 0..num_primitive {
                                        let num_primitive_vertex = self.mem.u16(texture_data);
                                        texture_data += 2;
                                        display_start_strip();
                                        for _k in 0..num_primitive_vertex {
                                            let vertex = self.mem.u16(texture_data);
                                            texture_data += 4;
                                            data = vertex_data + ((vertex as u32) << 6);
                                            self.mem.set_f32(
                                                distance_xyz,
                                                self.mem.f32(data) + self.mem.f32(data + 15) * cartoon_line_size,
                                            );
                                            self.mem.set_f32(
                                                distance_xyz + 4,
                                                self.mem.f32(data + 4)
                                                    + self.mem.f32(data + 15 + 4) * cartoon_line_size,
                                            );
                                            self.mem.set_f32(
                                                distance_xyz + 8,
                                                self.mem.f32(data + 8)
                                                    + self.mem.f32(data + 15 + 8) * cartoon_line_size,
                                            );
                                            self.display_vertex(distance_xyz);
                                        }
                                        display_end();
                                    }

                                    // Fans...
                                    num_primitive = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    for _j in 0..num_primitive {
                                        let num_primitive_vertex = self.mem.u16(texture_data);
                                        texture_data += 2;
                                        display_start_fan();
                                        for _k in 0..num_primitive_vertex {
                                            let vertex = self.mem.u16(texture_data);
                                            texture_data += 4;
                                            data = vertex_data + ((vertex as u32) << 6);
                                            self.mem.set_f32(
                                                distance_xyz,
                                                self.mem.f32(data) + self.mem.f32(data + 15) * cartoon_line_size,
                                            );
                                            self.mem.set_f32(
                                                distance_xyz + 4,
                                                self.mem.f32(data + 4)
                                                    + self.mem.f32(data + 15 + 4) * cartoon_line_size,
                                            );
                                            self.mem.set_f32(
                                                distance_xyz + 8,
                                                self.mem.f32(data + 8)
                                                    + self.mem.f32(data + 15 + 8) * cartoon_line_size,
                                            );
                                            self.display_vertex(distance_xyz);
                                        }
                                        display_end();
                                    }
                                }
                            }
                        }
                        display_texture_on();
                        display_cull_on();
                    }

                    // Draw all triangle lines (T key in modeler)...
                    if DEVTOOL && self.render.triangle_lines != 0 {
                        self.display_color(RED);
                        display_texture_off();
                        texture_data = texture_data_start;
                        for _i in 0..MAX_DDD_TEXTURE {
                            let texture_mode = self.mem[texture_data];
                            texture_data += 1;
                            if texture_mode != 0 {
                                texture_data += 2;

                                // Strips...
                                num_primitive = self.mem.u16(texture_data);
                                texture_data += 2;
                                for _j in 0..num_primitive {
                                    let num_primitive_vertex = self.mem.u16(texture_data);
                                    texture_data += 2;
                                    display_start_line_loop();
                                    for _k in 0..num_primitive_vertex {
                                        let vertex = self.mem.u16(texture_data);
                                        texture_data += 4;
                                        data = vertex_data + ((vertex as u32) << 6);
                                        self.display_vertex(data);
                                    }
                                    display_end();
                                }

                                // Skip fans
                                texture_data += 2;
                            }
                        }
                        display_end();
                        display_texture_on();
                    }
                }
                _ => {}
            }
        }
        self.mem.leave(stack);
    }

    /// This function sets up the texture coordinates for the shadow meshes...
    pub fn render_shadow_setup(&mut self) {
        for y in 0..SHADOW_MESH_SIZE {
            for x in 0..SHADOW_MESH_SIZE {
                self.render.shadow_mesh_tex_xy[y as usize][x as usize][X] =
                    x as f32 / (SHADOW_MESH_SIZE as i32 - 1) as f32;
                self.render.shadow_mesh_tex_xy[y as usize][x as usize][Y] =
                    y as f32 / (SHADOW_MESH_SIZE as i32 - 1) as f32;
            }
        }
    }

    /// This function draws an RDY object model's shadow.  This is one used ingame...
    /// Other one is for windows...
    pub fn render_rdy_character_shadow(
        &mut self,
        mut data: Ptr,
        character_data: Ptr,
        mut main_alpha: u8,
        scale: f32,
        z: f32,
    ) {
        let stack = self.mem.enter();
        let vertex_xyz = self.mem.alloca(12); // [f32; 3]
        let data_start = data;

        let x = self.mem.f32(character_data);
        let y = self.mem.f32(character_data + 4);
        self.mem.set_f32(vertex_xyz + 8, z + SHADOW_Z_CORRECTION);
        main_alpha = ((main_alpha as i32 * self.mem[character_data + 79] as i32) >> 8) as u8; // Modulate by character alpha...
        let mut frame = self.mem.u16(character_data + 178);

        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            frame = 0;
        }
        data += 256;
        let texture_data = data;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);

        base_model_data += 4;
        let num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let num_bone = self.mem.u16(base_model_data);
        data = frame_data + 11 + num_bone as u32 * 24 + num_joint as u32 * 12;

        // Draw the shadow
        for i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
            // Shadow has several layers...
            let mut alpha = self.mem[data];
            data += 1;
            if alpha != 0 {
                alpha = ((alpha as i32 * main_alpha as i32) >> 8) as u8;
                self.mem[SHADOW_COLOR + 3] = alpha;
                self.display_color_alpha(SHADOW_COLOR);
                display_pick_texture(self.render.shadow_texture[self.mem[texture_data + i as u32] as usize]);

                // Draw a simple flat shadow at the character's foot level...
                display_start_fan();
                display_texpos_xy(0.0, 0.0);
                self.mem.set_f32(
                    vertex_xyz,
                    (self.mem.f32(character_data + 108) * self.mem.f32(data)
                        + self.mem.f32(character_data + 120) * self.mem.f32(data + 4))
                        * scale
                        + x,
                );
                self.mem.set_f32(
                    vertex_xyz + 4,
                    (self.mem.f32(character_data + 112) * self.mem.f32(data)
                        + self.mem.f32(character_data + 124) * self.mem.f32(data + 4))
                        * scale
                        + y,
                );
                self.display_vertex(vertex_xyz);
                data += 8;

                display_texpos_xy(1.0, 0.0);
                self.mem.set_f32(
                    vertex_xyz,
                    (self.mem.f32(character_data + 108) * self.mem.f32(data)
                        + self.mem.f32(character_data + 120) * self.mem.f32(data + 4))
                        * scale
                        + x,
                );
                self.mem.set_f32(
                    vertex_xyz + 4,
                    (self.mem.f32(character_data + 112) * self.mem.f32(data)
                        + self.mem.f32(character_data + 124) * self.mem.f32(data + 4))
                        * scale
                        + y,
                );
                self.display_vertex(vertex_xyz);
                data += 8;

                display_texpos_xy(1.0, 1.0);
                self.mem.set_f32(
                    vertex_xyz,
                    (self.mem.f32(character_data + 108) * self.mem.f32(data)
                        + self.mem.f32(character_data + 120) * self.mem.f32(data + 4))
                        * scale
                        + x,
                );
                self.mem.set_f32(
                    vertex_xyz + 4,
                    (self.mem.f32(character_data + 112) * self.mem.f32(data)
                        + self.mem.f32(character_data + 124) * self.mem.f32(data + 4))
                        * scale
                        + y,
                );
                self.display_vertex(vertex_xyz);
                data += 8;

                display_texpos_xy(0.0, 1.0);
                self.mem.set_f32(
                    vertex_xyz,
                    (self.mem.f32(character_data + 108) * self.mem.f32(data)
                        + self.mem.f32(character_data + 120) * self.mem.f32(data + 4))
                        * scale
                        + x,
                );
                self.mem.set_f32(
                    vertex_xyz + 4,
                    (self.mem.f32(character_data + 112) * self.mem.f32(data)
                        + self.mem.f32(character_data + 124) * self.mem.f32(data + 4))
                        * scale
                        + y,
                );
                self.display_vertex(vertex_xyz);
                data += 8;
                display_end();
            }
        }
        self.mem.leave(stack);
    }

    /// This function draws an RDY object model's shadow.
    pub fn render_rdy_shadow(&mut self, mut data: Ptr, frame: u16, x: f32, y: f32, z: f32, mode: u8) {
        let stack = self.mem.enter();
        let vertex_xyz = self.mem.alloca(12); // [f32; 3]
        let data_start = data;

        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            self.mem.leave(stack);
            return;
        }
        data += 256;
        let texture_data = data;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);

        base_model_data += 4;
        let num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let num_bone = self.mem.u16(base_model_data);
        let mut onscreen_x: f32;
        let mut onscreen_y: f32;
        if DEVTOOL {
            if mode & 15 == 1 {
                // Select and modify points...
                if self.render.selection_close_type == BORDER_SELECT {
                    data = frame_data + 11 + num_bone as u32 * 24 + num_joint as u32 * 12;
                    for i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
                        let alpha = self.mem[data];
                        data += 1;
                        if alpha != 0 {
                            for j in 0..4u16 {
                                let item = (i << 4) + j;
                                if !self.select_inlist(item) {
                                    (onscreen_x, onscreen_y) = self.render_get_point_xy(
                                        self.mem.f32(data) + x,
                                        self.mem.f32(data + 4) + y,
                                        0.0,
                                    );
                                    if onscreen_x > self.render.selection_box_tl[X]
                                        && onscreen_x < self.render.selection_box_br[X]
                                        && onscreen_y > self.render.selection_box_tl[Y]
                                        && onscreen_y < self.render.selection_box_br[Y]
                                    {
                                        self.select_add(item, data);
                                    }
                                }
                                data += 8;
                            }
                        }
                    }
                } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_ALL {
                    data = frame_data + 11 + num_bone as u32 * 24 + num_joint as u32 * 12;
                    for i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
                        let alpha = self.mem[data];
                        data += 1;
                        if alpha != 0 {
                            for j in 0..4u16 {
                                let item = (i << 4) + j;
                                if !self.select_inlist(item) {
                                    self.select_add(item, data);
                                }
                                data += 8;
                            }
                        }
                    }
                    self.render.selection_close_type = 0;
                } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_INVERT {
                    data = frame_data + 11 + num_bone as u32 * 24 + num_joint as u32 * 12;
                    for i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
                        let alpha = self.mem[data];
                        data += 1;
                        if alpha != 0 {
                            for j in 0..4u16 {
                                let item = (i << 4) + j;
                                if !self.select_inlist(item) {
                                    self.select_add(item, data);
                                } else {
                                    // Items with a NULL data get removed later
                                    self.mem.set_u32(SELECT_DATA + self.render.select_index as u32 * 4, NULL);
                                }
                                data += 8;
                            }
                        }
                    }
                    let mut i: u16 = 0;
                    while i < self.render.select_num {
                        if self.mem.u32(SELECT_DATA + i as u32 * 4) == NULL {
                            self.select_remove(i);
                            i -= 1;
                        }
                        i += 1;
                    }
                    self.render.selection_close_type = 0;
                } else if self.render.selection_close_type == BORDER_SPECIAL_SELECT_CONNECTED {
                    data = frame_data + 11 + num_bone as u32 * 24 + num_joint as u32 * 12;
                    for i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
                        let alpha = self.mem[data];
                        data += 1;
                        if alpha != 0 {
                            let mut item = i << 4;
                            if self.select_inlist(item)
                                || self.select_inlist(item + 1)
                                || self.select_inlist(item + 2)
                                || self.select_inlist(item + 3)
                            {
                                for j in 0..4u16 {
                                    item = (i << 4) + j;
                                    if !self.select_inlist(item) {
                                        self.select_add(item, data);
                                    }
                                    data += 8;
                                }
                            } else {
                                data += 32;
                            }
                        } else {
                            data += 32;
                        }
                    }
                    self.render.selection_close_type = 0;
                } else if self.render.selection_close_type == BORDER_MOVE {
                    if self.render.select_move_on {
                        if let Some((t1, t2, _)) = self.render_get_point_xyz(self.input.mouse_x, self.input.mouse_y) {
                            self.mem.set_f32(SELECT_OFFSET_XYZ, t1);
                            self.mem.set_f32(SELECT_OFFSET_XYZ + 4, t2);
                        }
                        self.render_tex_move(false);
                    } else {
                        if let Some((t3, t4, _)) = self.render_get_point_xyz(self.input.mouse_x, self.input.mouse_y) {
                            self.mem.set_f32(SELECT_CENTER_XYZ, t3);
                            self.mem.set_f32(SELECT_CENTER_XYZ + 4, t4);
                        }
                        self.select_update_xy();
                    }
                    self.render.selection_close_type = 0;
                } else if self.render.selection_close_type == BORDER_CROSS_HAIRS {
                    if let Some((t5, t6, _)) = self.render_get_point_xyz(self.input.mouse_x, self.input.mouse_y) {
                        self.mem.set_f32(SELECT_CENTER_XYZ, t5);
                        self.mem.set_f32(SELECT_CENTER_XYZ + 4, t6);
                    }
                    self.render.selection_close_type = 0;
                }

                // Draw the shadow vertices
                display_texture_off();
                data = frame_data + 11 + num_bone as u32 * 24 + num_joint as u32 * 12;
                for i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
                    let alpha = self.mem[data];
                    data += 1;
                    if alpha != 0 {
                        for j in 0..4u16 {
                            let item = (i << 4) + j;
                            if self.select_inlist(item) {
                                self.display_marker(WHITE, self.mem.f32(data) + x, self.mem.f32(data + 4) + y, z, 0.05);
                            } else {
                                self.display_marker(BLUE, self.mem.f32(data) + x, self.mem.f32(data + 4) + y, z, 0.05);
                            }
                            data += 8;
                        }
                    }
                }
            }
            display_texture_on();
        }

        display_zbuffer_write_off();

        // Draw the shadow
        data = frame_data + 11 + num_bone as u32 * 24 + num_joint as u32 * 12;
        for i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
            let alpha = self.mem[data];
            data += 1;
            if alpha != 0 {
                self.mem[SHADOW_COLOR + 3] = alpha;
                self.display_color_alpha(SHADOW_COLOR);
                display_pick_texture(self.render.shadow_texture[self.mem[texture_data + i as u32] as usize]);
                display_start_fan();
                display_texpos_xy(0.0, 0.0);
                self.mem.set_f32(
                    vertex_xyz,
                    self.mem.f32(SCRIPT_MATRIX) * self.mem.f32(data)
                        + self.mem.f32(SCRIPT_MATRIX + 12) * self.mem.f32(data + 4)
                        + x,
                );
                self.mem.set_f32(
                    vertex_xyz + 4,
                    self.mem.f32(SCRIPT_MATRIX + 4) * self.mem.f32(data)
                        + self.mem.f32(SCRIPT_MATRIX + 16) * self.mem.f32(data + 4)
                        + y,
                );
                self.mem.set_f32(vertex_xyz + 8, z);
                self.display_vertex(vertex_xyz);
                data += 8;

                display_texpos_xy(1.0, 0.0);
                self.mem.set_f32(
                    vertex_xyz,
                    self.mem.f32(SCRIPT_MATRIX) * self.mem.f32(data)
                        + self.mem.f32(SCRIPT_MATRIX + 12) * self.mem.f32(data + 4)
                        + x,
                );
                self.mem.set_f32(
                    vertex_xyz + 4,
                    self.mem.f32(SCRIPT_MATRIX + 4) * self.mem.f32(data)
                        + self.mem.f32(SCRIPT_MATRIX + 16) * self.mem.f32(data + 4)
                        + y,
                );
                self.display_vertex(vertex_xyz);
                data += 8;

                display_texpos_xy(1.0, 1.0);
                self.mem.set_f32(
                    vertex_xyz,
                    self.mem.f32(SCRIPT_MATRIX) * self.mem.f32(data)
                        + self.mem.f32(SCRIPT_MATRIX + 12) * self.mem.f32(data + 4)
                        + x,
                );
                self.mem.set_f32(
                    vertex_xyz + 4,
                    self.mem.f32(SCRIPT_MATRIX + 4) * self.mem.f32(data)
                        + self.mem.f32(SCRIPT_MATRIX + 16) * self.mem.f32(data + 4)
                        + y,
                );
                self.display_vertex(vertex_xyz);
                data += 8;

                display_texpos_xy(0.0, 1.0);
                self.mem.set_f32(
                    vertex_xyz,
                    self.mem.f32(SCRIPT_MATRIX) * self.mem.f32(data)
                        + self.mem.f32(SCRIPT_MATRIX + 12) * self.mem.f32(data + 4)
                        + x,
                );
                self.mem.set_f32(
                    vertex_xyz + 4,
                    self.mem.f32(SCRIPT_MATRIX + 4) * self.mem.f32(data)
                        + self.mem.f32(SCRIPT_MATRIX + 16) * self.mem.f32(data + 4)
                        + y,
                );
                self.display_vertex(vertex_xyz);
                data += 8;

                display_end();
            }
        }

        display_zbuffer_write_on();
        self.mem.leave(stack);
    }

    /// This function adds a triangle to a given model, using the first three selected vertices
    /// for placement.  If insert_mode is FALSE, it removes the given triangle.  A return
    /// value of TRUE means that it worked, FALSE means it didn't.
    pub fn render_insert_triangle(&mut self, mut data: Ptr, frame: u16, insert_mode: u16, texture: u8) -> bool {
        let data_start = data;

        let flags = self.mem.u16(data);
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return false;
        }
        if texture >= MAX_DDD_TEXTURE as u8 {
            return false;
        }
        if self.render.select_num < 3 {
            return false;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        data += 8;
        let mut texture_data = self.rdy_read_ptr(data, data_start);
        data += 4;

        // Walk through texture data until we come to the appropriate texture
        for _i in 0..texture as u16 {
            let texture_mode = self.mem[texture_data];
            texture_data += 1;
            if texture_mode != 0 {
                texture_data += 2;

                // Strips...
                let mut num_primitive = self.mem.u16(texture_data);
                texture_data += 2;
                for _j in 0..num_primitive {
                    let num_primitive_vertex = self.mem.u16(texture_data);
                    texture_data += 2;
                    for _k in 0..num_primitive_vertex {
                        texture_data += 4;
                    }
                }

                // Fans...  Shouldn't be any in DEVTOOL mode...
                num_primitive = self.mem.u16(texture_data);
                texture_data += 2;
                for _j in 0..num_primitive {
                    let num_primitive_vertex = self.mem.u16(texture_data);
                    texture_data += 2;
                    for _k in 0..num_primitive_vertex {
                        texture_data += 4;
                    }
                }
            }
        }

        // Pick the type of operation
        let mut amount_added: i32 = 0;
        if insert_mode != 0 {
            let texture_mode = self.mem[texture_data];
            texture_data += 1;
            if texture_mode != 0 {
                // Texture is turned on...
                texture_data += 2;

                // Strips...
                let mut num_primitive = self.mem.u16(texture_data);
                texture_data += 2;
                if self.sdf_insert_data(texture_data, NULL, 14) {
                    num_primitive += 1;
                    self.mem.set_u16(texture_data - 2, num_primitive);
                    self.render.last_triangle_added_data = texture_data;
                    self.mem.set_u16(texture_data, 3);
                    self.mem.set_u16(texture_data + 2, self.render.select_list[0]);
                    self.mem.set_u16(texture_data + 4, 0);
                    self.mem.set_u16(texture_data + 6, self.render.select_list[1]);
                    self.mem.set_u16(texture_data + 8, 0);
                    self.mem.set_u16(texture_data + 10, self.render.select_list[2]);
                    self.mem.set_u16(texture_data + 12, 0);
                    amount_added = 14;
                }
            } else {
                // Need to turn texture on
                if self.sdf_insert_data(texture_data, NULL, 20) {
                    self.mem[texture_data - 1] = 1; // Texture mode
                    self.mem[texture_data] = 0; // Flags
                    self.mem[texture_data + 1] = 255; // Alpha
                    self.mem.set_u16(texture_data + 2, 1); // Number of strips
                    self.render.last_triangle_added_data = texture_data + 4;
                    self.mem.set_u16(texture_data + 4, 3); // Number of vertices
                    self.mem.set_u16(texture_data + 6, self.render.select_list[0]);
                    self.mem.set_u16(texture_data + 8, 0);
                    self.mem.set_u16(texture_data + 10, self.render.select_list[1]);
                    self.mem.set_u16(texture_data + 12, 0);
                    self.mem.set_u16(texture_data + 14, self.render.select_list[2]);
                    self.mem.set_u16(texture_data + 16, 0);
                    self.mem.set_u16(texture_data + 18, 0); // Number of fans
                    amount_added = 20;
                }
            }
        } else {
            // Deleting...
            let temp_data = texture_data;
            let texture_mode = self.mem[texture_data];
            texture_data += 1;
            if texture_mode != 0 {
                // Texture is turned on...
                texture_data += 2;

                // Strips...
                let num_primitive = self.mem.u16(texture_data);
                texture_data += 2;
                let mut i: u16 = 0;
                while i < num_primitive {
                    amount_added = 0;
                    let num_primitive_vertex = self.mem.u16(texture_data);
                    texture_data += 2;
                    for _j in 0..num_primitive_vertex {
                        if self.mem.u16(texture_data) == self.render.select_list[0]
                            || self.mem.u16(texture_data) == self.render.select_list[1]
                            || self.mem.u16(texture_data) == self.render.select_list[2]
                        {
                            amount_added += 1;
                        }
                        texture_data += 4;
                    }
                    if amount_added == num_primitive_vertex as i32 {
                        // Found a match...  Delete it...
                        if num_primitive == 1 {
                            // Last one for this texture...  Delete the whole thing...  Assume there aren't any fans...
                            if self.sdf_insert_data(temp_data, NULL, -8 - ((num_primitive_vertex as i32) << 2)) {
                                self.mem[temp_data] = 0; // Turn off the texture
                                amount_added = -8 - ((num_primitive_vertex as i32) << 2);
                            }
                        } else {
                            // Delete the strip and down the counter
                            texture_data -= ((num_primitive_vertex as u32) << 2) + 2;
                            if self.sdf_insert_data(texture_data, NULL, -2 - ((num_primitive_vertex as i32) << 2)) {
                                self.mem.set_u16(temp_data + 3, num_primitive - 1); // Down the count for number of strips
                                amount_added = -2 - ((num_primitive_vertex as i32) << 2);
                            }
                        }
                        i = num_primitive;
                    } else {
                        // No match yet
                        amount_added = 0;
                    }
                    i += 1;
                }
            }
        }

        if amount_added != 0 {
            // Update all base model pointers at start of file
            self.mem.set_u32(data, self.mem.u32(data) + amount_added as u32);
            data += 4;
            self.mem.set_u32(data, self.mem.u32(data) + amount_added as u32);
            data += 4;
            base_model += 1;
            while base_model < num_base_model {
                self.mem.set_u32(data, self.mem.u32(data) + amount_added as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_added as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_added as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_added as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_added as u32);
                data += 4;
                base_model += 1;
            }

            // Update bone frame pointers, only if bone frames are internal to this file (not linked to another RDY)
            if flags & DDD_EXTERNAL_BONE_FRAMES == 0 {
                for _i in 0..num_bone_frame {
                    self.mem.set_u32(data, self.mem.u32(data) + amount_added as u32);
                    data += BONE_FRAME_ENTRY_SIZE;
                }
            }
            return true;
        }
        false
    }

    /// This function adds a vertex to a given model.  Returns TRUE if it worked.  If vertex_xyz
    /// is NULL, the function removes a vertex instead (and associated triangles).  Vertex_replacement
    /// is used to replace a vertex (with a lower valued one) instead of deleting associated triangles.
    /// A value of MAX_VERTEX means to delete the triangles...
    pub fn render_insert_vertex(
        &mut self,
        mut data: Ptr,
        frame: u16,
        vertex_xyz: Ptr,
        vertex_to_remove: u16,
        vertex_replacement: u16,
    ) -> bool {
        let data_start = data;

        let start_data = data;
        let flags = self.mem.u16(data);
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return false;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        data += 4;

        let mut num_vertex = self.mem.u16(base_model_data);
        base_model_data += 2;
        let num_tex_vertex = self.mem.u16(base_model_data);
        base_model_data += 2;
        base_model_data += 2;
        base_model_data += 2;
        if vertex_xyz != NULL {
            // Insert a vertex
            if self.sdf_insert_data(base_model_data + ((num_vertex as u32) << 6), NULL, 64) {
                // Added the point successfully...  Write coordinates
                self.select_add(num_vertex, base_model_data + ((num_vertex as u32) << 6));
                self.mem.set_f32(base_model_data + ((num_vertex as u32) << 6), self.mem.f32(vertex_xyz));
                self.mem.set_f32(base_model_data + 4 + ((num_vertex as u32) << 6), self.mem.f32(vertex_xyz + 4));
                self.mem.set_f32(base_model_data + 8 + ((num_vertex as u32) << 6), self.mem.f32(vertex_xyz + 8));

                // Default bone info
                self.mem[base_model_data + 12 + ((num_vertex as u32) << 6)] = 0;
                self.mem[base_model_data + 13 + ((num_vertex as u32) << 6)] = 0;
                self.mem[base_model_data + 14 + ((num_vertex as u32) << 6)] = 64; // !!!ANCHOR!!!

                // Update number of vertices for this base model
                num_vertex += 1;
                self.mem.set_u16(base_model_data - 8, num_vertex);

                // Update all base model pointers at start of file
                self.mem.set_u32(data, self.mem.u32(data) + 64);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + 64);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + 64);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + 64);
                data += 4;
                base_model += 1;
                while base_model < num_base_model {
                    self.mem.set_u32(data, self.mem.u32(data) + 64);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) + 64);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) + 64);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) + 64);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) + 64);
                    data += 4;
                    base_model += 1;
                }

                // Update bone frame pointers, only if bone frames are internal to this file (not linked to another RDY)
                if flags & DDD_EXTERNAL_BONE_FRAMES == 0 {
                    for _i in 0..num_bone_frame {
                        self.mem.set_u32(data, self.mem.u32(data) + 64);
                        data += BONE_FRAME_ENTRY_SIZE;
                    }
                }

                // Calculate scalars and weight and attachments...
                self.render_attach_vertex_to_bone(start_data, frame, num_vertex - 1);
                self.render_crunch_vertex(start_data, frame, num_vertex - 1, true, 0);
                return true;
            }
        } else {
            // Delete a given vertex
            if vertex_to_remove < num_vertex
                && self.sdf_insert_data(base_model_data + ((vertex_to_remove as u32) << 6), NULL, -64)
            {
                // Deleted the vertex successfully...  Update number of vertices for this base model
                num_vertex -= 1;
                self.mem.set_u16(base_model_data - 8, num_vertex);
                let mut amount_removed: u16 = 64;

                // Delete all connected textures...
                let mut texture_data = base_model_data + ((num_vertex as u32) << 6);
                texture_data += (num_tex_vertex as u32) << 3;

                for _i in 0..MAX_DDD_TEXTURE {
                    let texture_mode = self.mem[texture_data];
                    texture_data += 1;
                    if texture_mode != 0 {
                        texture_data += 2;

                        // Strips...
                        let temp_data = texture_data;
                        let mut num_primitive = self.mem.u16(texture_data);
                        texture_data += 2;
                        let mut j: u16 = 0;
                        while j < num_primitive {
                            let mut found_match = false;
                            let num_primitive_vertex = self.mem.u16(texture_data);
                            texture_data += 2;
                            for _k in 0..num_primitive_vertex {
                                let vertex = self.mem.u16(texture_data);
                                if vertex == vertex_to_remove {
                                    found_match = true;
                                }
                                if vertex > vertex_to_remove {
                                    self.mem.set_u16(texture_data, vertex - 1);
                                }
                                if found_match && vertex_replacement != MAX_VERTEX {
                                    // Don't really delete the triangle, just replace the deleted vertex with this one...
                                    self.mem.set_u16(texture_data, vertex_replacement);
                                    found_match = false;
                                }
                                texture_data += 4;
                            }
                            if found_match {
                                // This triangle uses the vertex...  Delete it...
                                if self.sdf_insert_data(
                                    texture_data - 2 - ((num_primitive_vertex as u32) << 2),
                                    NULL,
                                    -2 - ((num_primitive_vertex as i32) << 2),
                                ) {
                                    amount_removed += 2 + (num_primitive_vertex << 2);
                                    texture_data -= 2 + ((num_primitive_vertex as u32) << 2);
                                    num_primitive -= 1;
                                    j -= 1;
                                }
                            }
                            j += 1;
                        }
                        self.mem.set_u16(temp_data, num_primitive);
                        if num_primitive == 0 {
                            // Whole texture has been deleted
                            if self.sdf_insert_data(temp_data - 2, NULL, -6) {
                                self.mem[temp_data - 3] = 0;
                                texture_data = temp_data - 2;
                                amount_removed += 6;
                            }
                        } else {
                            // Fans...  Shouldn't be any in DEVTOOL mode...
                            num_primitive = self.mem.u16(texture_data);
                            texture_data += 2;
                            for _j in 0..num_primitive {
                                let num_primitive_vertex = self.mem.u16(texture_data);
                                texture_data += 2;
                                for _k in 0..num_primitive_vertex {
                                    texture_data += 4;
                                }
                            }
                        }
                    }
                }

                // Update all base model pointers at start of file
                self.mem.set_u32(data, self.mem.u32(data) - 64);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) - 64);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) - amount_removed as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) - amount_removed as u32);
                data += 4;
                base_model += 1;
                while base_model < num_base_model {
                    self.mem.set_u32(data, self.mem.u32(data) - amount_removed as u32);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) - amount_removed as u32);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) - amount_removed as u32);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) - amount_removed as u32);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) - amount_removed as u32);
                    data += 4;
                    base_model += 1;
                }

                // Update bone frame pointers, only if bone frames are internal to this file (not linked to another RDY)
                if flags & DDD_EXTERNAL_BONE_FRAMES == 0 {
                    for _i in 0..num_bone_frame {
                        self.mem.set_u32(data, self.mem.u32(data) - amount_removed as u32);
                        data += BONE_FRAME_ENTRY_SIZE;
                    }
                }
                return true;
            }
        }
        false
    }

    /// This function copies selected points, tex vertices, and triangles to a
    /// temporary buffer area, so it can be pasted in later.
    pub fn render_copy_selected(&mut self, mut data: Ptr, frame: u16) {
        let data_start = data;

        // Clear out the last copy
        self.render.num_copy_vertex = 0;
        self.render.num_copy_tex_vertex = 0;
        for i in 0..MAX_DDD_TEXTURE {
            self.render.num_copy_triangle[i as usize] = 0;
        }

        // Read the rdy header
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        data += 2;
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        data += base_model as u32 * 20;
        let tex_vertex_data = self.rdy_read_ptr(data + 4, data_start);
        let mut texture_data = self.rdy_read_ptr(data + 8, data_start);

        // Save the selected vertex coordinates
        for i in 0..self.render.select_num {
            self.mem.set_f32(COPY_VERTEX_XYZ + i as u32 * 12, self.mem.f32(SELECT_XYZ + i as u32 * 12));
            self.mem.set_f32(COPY_VERTEX_XYZ + i as u32 * 12 + 4, self.mem.f32(SELECT_XYZ + i as u32 * 12 + 4));
            self.mem.set_f32(COPY_VERTEX_XYZ + i as u32 * 12 + 8, self.mem.f32(SELECT_XYZ + i as u32 * 12 + 8));
        }
        self.render.num_copy_vertex = self.render.select_num as i32;
        let mut vertex: [u16; 4] = [0; 4];
        let mut tex_vertex: [u16; 4] = [0; 4];
        let mut tex_vertex_new: [bool; 4] = [false; 4];

        // Save the selected triangles, and related tex vertices as we go
        for i in 0..MAX_DDD_TEXTURE {
            let texture_mode = self.mem[texture_data];
            texture_data += 1;
            if texture_mode != 0 {
                texture_data += 2;

                // Strips...
                let num_primitive = self.mem.u16(texture_data);
                texture_data += 2;
                for _j in 0..num_primitive {
                    let num_primitive_vertex = self.mem.u16(texture_data);
                    texture_data += 2;
                    // See if it's selected...
                    let mut found_match = true;
                    for k in 0..num_primitive_vertex {
                        vertex[(k & 3) as usize] = self.mem.u16(texture_data);
                        texture_data += 2;
                        tex_vertex[(k & 3) as usize] = self.mem.u16(texture_data);
                        texture_data += 2;
                        if self.select_inlist(vertex[(k & 3) as usize]) {
                            vertex[(k & 3) as usize] = self.render.select_index;
                            tex_vertex_new[(k & 3) as usize] = true;
                            let mut m: u16 = 0;
                            while (m as i32) < self.render.num_copy_tex_vertex {
                                if tex_vertex[(k & 3) as usize] == self.mem.u16(COPY_TEX_VERTEX_NUMBER + m as u32 * 2) {
                                    // Tex vertex has already been copied...
                                    tex_vertex[(k & 3) as usize] = m;
                                    m = self.render.num_copy_tex_vertex as u16;
                                    tex_vertex_new[(k & 3) as usize] = false;
                                }
                                m += 1;
                            }
                        } else {
                            found_match = false;
                        }
                    }
                    if found_match {
                        // Add any new tex vertices...
                        for k in 0..3u16 {
                            if tex_vertex_new[k as usize] {
                                self.mem.set_f32(
                                    COPY_TEX_VERTEX_XY + self.render.num_copy_tex_vertex as u32 * 8,
                                    self.mem.f32(tex_vertex_data + ((tex_vertex[k as usize] as u32) << 1) * 4),
                                );
                                self.mem.set_f32(
                                    COPY_TEX_VERTEX_XY + self.render.num_copy_tex_vertex as u32 * 8 + 4,
                                    self.mem.f32(tex_vertex_data + ((tex_vertex[k as usize] as u32) << 1) * 4 + 4),
                                );
                                self.mem.set_u16(
                                    COPY_TEX_VERTEX_NUMBER + self.render.num_copy_tex_vertex as u32 * 2,
                                    tex_vertex[k as usize],
                                );
                                tex_vertex[k as usize] = self.render.num_copy_tex_vertex as u16;
                                self.render.num_copy_tex_vertex += 1;
                            }
                        }

                        // Copy this triangle...
                        for k in 0..3u16 {
                            self.mem.set_u16(
                                COPY_TRIANGLE_VERTICES
                                    + i as u32 * 98304
                                    + self.render.num_copy_triangle[i as usize] as u32 * 6
                                    + k as u32 * 2,
                                vertex[k as usize],
                            );
                            self.mem.set_u16(
                                COPY_TRIANGLE_TEX_VERTICES
                                    + i as u32 * 98304
                                    + self.render.num_copy_triangle[i as usize] as u32 * 6
                                    + k as u32 * 2,
                                tex_vertex[k as usize],
                            );
                        }
                        self.render.num_copy_triangle[i as usize] += 1;
                    }
                }

                // Fans...  Shouldn't be any in DEVTOOL mode...
                texture_data += 2;
            }
        }
    }

    /// This function pastes data that had been copied back into a model...  If start_texture
    /// is > 0, the textures are rotated up...  For making multitexturing easier...
    pub fn render_paste_selected(&mut self, mut data: Ptr, frame: u16, start_texture: u8) {
        let data_start = data;

        // Read the rdy header to find out our starting vertices...
        let start_data = data;
        data += 3;
        let num_base_model = self.mem[data];
        data += 3;
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        data += base_model as u32 * 20;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        let first_vertex = self.mem.u16(base_model_data);
        let first_tex_vertex = self.mem.u16(base_model_data + 2);
        base_model_data += 8;

        // Add all new vertices
        for i in 0..self.render.num_copy_vertex as u16 {
            if !self.render_insert_vertex(start_data, frame, COPY_VERTEX_XYZ + i as u32 * 12, 0, MAX_VERTEX) {
                return;
            }
        }

        // Add all new tex vertices
        for i in 0..self.render.num_copy_tex_vertex as u16 {
            if !self.render_insert_tex_vertex(start_data, frame, COPY_TEX_VERTEX_XY + i as u32 * 8, 0, MAX_TEX_VERTEX) {
                return;
            }
        }

        // Add all new triangles
        for i in 0..MAX_DDD_TEXTURE {
            for j in 0..self.render.num_copy_triangle[i as usize] as u16 {
                {
                    self.render.select_num = 0;
                }
                self.select_add(
                    self.mem.u16(COPY_TRIANGLE_VERTICES + i as u32 * 98304 + j as u32 * 6) + first_vertex,
                    base_model_data
                        + ((self.mem.u16(COPY_TRIANGLE_VERTICES + i as u32 * 98304 + j as u32 * 6) as u32
                            + first_vertex as u32)
                            << 6),
                );
                self.select_add(
                    self.mem.u16(COPY_TRIANGLE_VERTICES + i as u32 * 98304 + j as u32 * 6 + 2) + first_vertex,
                    base_model_data
                        + ((self.mem.u16(COPY_TRIANGLE_VERTICES + i as u32 * 98304 + j as u32 * 6 + 2) as u32
                            + first_vertex as u32)
                            << 6),
                );
                self.select_add(
                    self.mem.u16(COPY_TRIANGLE_VERTICES + i as u32 * 98304 + j as u32 * 6 + 4) + first_vertex,
                    base_model_data
                        + ((self.mem.u16(COPY_TRIANGLE_VERTICES + i as u32 * 98304 + j as u32 * 6 + 4) as u32
                            + first_vertex as u32)
                            << 6),
                );
                if !self.render_insert_triangle(start_data, frame, 1, (i as u8 + start_texture) & 3) {
                    return;
                } else {
                    self.mem.set_u16(
                        self.render.last_triangle_added_data + 4,
                        self.mem.u16(COPY_TRIANGLE_TEX_VERTICES + i as u32 * 98304 + j as u32 * 6) + first_tex_vertex,
                    );
                    self.mem.set_u16(
                        self.render.last_triangle_added_data + 8,
                        self.mem.u16(COPY_TRIANGLE_TEX_VERTICES + i as u32 * 98304 + j as u32 * 6 + 2)
                            + first_tex_vertex,
                    );
                    self.mem.set_u16(
                        self.render.last_triangle_added_data + 12,
                        self.mem.u16(COPY_TRIANGLE_TEX_VERTICES + i as u32 * 98304 + j as u32 * 6 + 4)
                            + first_tex_vertex,
                    );
                }
            }
        }

        // Now select the newly pasted vertices...
        {
            self.render.select_num = 0;
        }
        for i in 0..self.render.num_copy_vertex as u16 {
            self.select_add(i + first_vertex, base_model_data + ((i as u32 + first_vertex as u32) << 6));
        }
    }

    /// This function helps us find a bone by a given name, by building us a cute little table...
    pub fn render_fill_temp_character_bone_number(&mut self, mut data: Ptr) {
        let data_start = data;

        data += 3;
        let num_base_model = self.mem[data];
        data += 3;
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame: u16 = 0;
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        data += base_model as u32 * 20;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        data += 16;
        let bone_data = self.rdy_read_ptr(data, data_start);
        base_model_data += 6;
        let num_bone = self.mem.u16(base_model_data);

        // Find the bone numbers for named bones...  Left, Right, Left2, Right2, Saddle...
        for i in 0..8u16 {
            self.character.temp_character_bone_number[i as usize] = 255;
        }
        for i in 0..num_bone {
            self.character.temp_character_bone_number[(self.mem[bone_data + i as u32 * 9] & 7) as usize] = i as u8;
        }
    }

    /// This function sets the id of a given bone.  If the id is non-zero, the length is set
    /// to 1.0f, as it's being used as a weapon grip or a saddle.
    pub fn render_bone_id(&mut self, mut data: Ptr, frame: u16, joint_one: u16, joint_two: u16, bone_id: u8) -> bool {
        let data_start = data;

        let flags = self.mem.u16(data);
        data += 2;
        if flags & DDD_EXTERNAL_BONE_FRAMES != 0 {
            return false;
        }
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return false;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data_start = data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
        let frame_data = self.mem.u32(frame_data_start + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        data += base_model as u32 * 20;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        data += 16;
        let mut bone_data = self.rdy_read_ptr(data, data_start);

        base_model_data += 6;
        let num_bone = self.mem.u16(base_model_data);

        // Look for a matching joint pair
        let mut i: u16 = 0;
        while i < num_bone {
            if (joint_one == self.mem.u16(bone_data + 1) || joint_one == self.mem.u16(bone_data + 3))
                && (joint_two == self.mem.u16(bone_data + 1) || joint_two == self.mem.u16(bone_data + 3))
            {
                // Write the ID and length
                self.mem[bone_data] = bone_id;
                if bone_id != 0 {
                    self.mem.set_f32(bone_data + 5, 1.0);
                }
                i = num_bone;
            }
            bone_data += 9;
            i += 1;
        }

        true
    }

    /// This function adds a bone to a given model.  Returns TRUE if it worked.  If insert_bone
    /// is FALSE, the function removes a bone instead.  Recalculates all vertex attachments
    /// afterwards.
    pub fn render_insert_bone(
        &mut self,
        mut data: Ptr,
        frame: u16,
        mut joint_one: u16,
        joint_two: u16,
        insert_bone: bool,
        bone_id: u8,
    ) -> bool {
        let data_start = data;

        let single_joint;
        let start_data = data;
        let flags = self.mem.u16(data);
        data += 2;
        if flags & DDD_EXTERNAL_BONE_FRAMES != 0 {
            return false;
        }
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return false;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data_start = data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
        let mut frame_data = self.mem.u32(frame_data_start + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let mut bone_data = self.rdy_read_ptr(data + 12, data_start);

        let num_vertex = self.mem.u16(base_model_data);
        base_model_data += 2;
        base_model_data += 2;
        let num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let mut num_bone = self.mem.u16(base_model_data);
        base_model_data += 2;
        let mut j: u16;
        let mut amount_to_add: i32 = 0;
        let mut remove_bone: [bool; 256] = [false; 256];
        let mut removed_all_bones: bool = false;
        if insert_bone {
            // Insert the bone
            if joint_one >= num_joint {
                return false;
            }
            if joint_two >= num_joint {
                return false;
            }
            if num_bone == 255 {
                return false;
            }

            // Go through all frame data looking for matching base models to add bone normals...
            for i in 0..num_bone_frame {
                frame_data = self.mem.u32(frame_data_start + i as u32 * BONE_FRAME_ENTRY_SIZE);
                j = self.mem[frame_data + 2] as u16; // Base model for this frame...
                if j == base_model as u16 {
                    // Need to update this frame...  Insert mocked up normals...
                    frame_data += 11;
                    frame_data += num_bone as u32 * 24;
                    if self.sdf_insert_data(frame_data, NULL, 24) {
                        // Put in the normal info...
                        self.mem.set_f32(frame_data, 0.0);
                        self.mem.set_f32(frame_data + 4, 1.0);
                        self.mem.set_f32(frame_data + 8, 0.0);
                        self.mem.set_f32(frame_data + 12, 1.0);
                        self.mem.set_f32(frame_data + 16, 0.0);
                        self.mem.set_f32(frame_data + 20, 0.0);

                        // Update frame data pointers...
                        j = i + 1;
                        while j < num_bone_frame {
                            self.mem.set_u32(
                                frame_data_start + j as u32 * BONE_FRAME_ENTRY_SIZE,
                                self.mem.u32(frame_data_start + j as u32 * BONE_FRAME_ENTRY_SIZE) + 24,
                            );
                            j += 1;
                        }
                    }
                }
            }

            bone_data += num_bone as u32 * 9;
            if self.sdf_insert_data(bone_data, NULL, 9) {
                // Write the ID and bone attachments
                self.mem[bone_data] = bone_id;
                self.mem.set_u16(bone_data + 1, joint_one);
                self.mem.set_u16(bone_data + 3, joint_two);

                // Update number of bones for this base model
                num_bone += 1;
                self.mem.set_u16(base_model_data - 2, num_bone);
                amount_to_add = 9;
            }
        } else {
            // Delete a bone which is described by a pair of joints, or delete all bones touching a single joint
            if joint_one >= num_joint && joint_two >= num_joint {
                return false;
            }
            single_joint = joint_one >= num_joint || joint_two >= num_joint;
            if single_joint && joint_one >= num_joint {
                joint_one = joint_two;
            }

            log!("INFO:   Prior bone list, Removing joint {}", joint_one);

            // Make a list of the bones we need to remove
            removed_all_bones = true;
            amount_to_add = 0;
            for i in 0..num_bone {
                remove_bone[i as usize] = false;
                log!(
                    "INFO:     Bone {}, Joint {} to {}",
                    i,
                    self.mem.u16(bone_data + i as u32 * 9 + 1),
                    self.mem.u16(bone_data + i as u32 * 9 + 3)
                );

                if single_joint {
                    if self.mem.u16(bone_data + i as u32 * 9 + 1) == joint_one
                        || self.mem.u16(bone_data + i as u32 * 9 + 3) == joint_one
                    {
                        if amount_to_add < num_bone as i32 - 1 {
                            remove_bone[i as usize] = true;
                            amount_to_add += 1;
                        } else {
                            log!("INFO:     Cannot remove bone {}", i);
                            removed_all_bones = false;
                        }
                    }
                } else {
                    if (self.mem.u16(bone_data + i as u32 * 9 + 1) == joint_one
                        && self.mem.u16(bone_data + i as u32 * 9 + 3) == joint_two)
                        || (self.mem.u16(bone_data + i as u32 * 9 + 3) == joint_one
                            && self.mem.u16(bone_data + i as u32 * 9 + 1) == joint_two)
                    {
                        if amount_to_add < num_bone as i32 - 1 {
                            remove_bone[i as usize] = true;
                            amount_to_add += 1;
                        } else {
                            log!("INFO:     Cannot remove bone {}", i);
                            removed_all_bones = false;
                        }
                    }
                }
            }

            // Go through all frame data looking for matching base models to remove bone normals...  Do backwards...
            for i in 0..num_bone_frame {
                frame_data = self.mem.u32(frame_data_start + i as u32 * BONE_FRAME_ENTRY_SIZE);
                j = self.mem[frame_data + 2] as u16; // Base model for this frame...
                if j == base_model as u16 {
                    // Need to update this frame...
                    amount_to_add = 0;
                    frame_data += 11;
                    frame_data += num_bone as u32 * 24;
                    j = num_bone;
                    while j > 0 {
                        j -= 1;
                        frame_data -= 24;
                        if remove_bone[j as usize] && self.sdf_insert_data(frame_data, NULL, -24) {
                            amount_to_add -= 24;
                        }
                    }

                    // Update frame data pointers...
                    j = i + 1;
                    while j < num_bone_frame {
                        self.mem.set_u32(
                            frame_data_start + j as u32 * BONE_FRAME_ENTRY_SIZE,
                            self.mem.u32(frame_data_start + j as u32 * BONE_FRAME_ENTRY_SIZE) + amount_to_add as u32,
                        );
                        j += 1;
                    }
                }
            }

            // Remove the bones we found earlier (do backwards to keep numbering correct)
            // Renumber joints if single_joint mode, because that only happens when a joint is removed...
            j = num_bone;
            bone_data += num_bone as u32 * 9;
            amount_to_add = 0;
            while j > 0 {
                j -= 1;
                bone_data -= 9;
                if remove_bone[j as usize] {
                    if self.sdf_insert_data(bone_data, NULL, -9) {
                        amount_to_add -= 9;
                        num_bone -= 1;
                    }
                } else if single_joint && removed_all_bones {
                    // Mark down higher numbered joints
                    if self.mem.u16(bone_data + 1) > joint_one {
                        self.mem.set_u16(bone_data + 1, self.mem.u16(bone_data + 1) + 65535);
                    }
                    if self.mem.u16(bone_data + 3) > joint_one {
                        self.mem.set_u16(bone_data + 3, self.mem.u16(bone_data + 3) + 65535);
                    }
                }
            }

            log!("INFO:   Removed {} bones", amount_to_add / -9);

            // !!!BAD!!!
            // !!!BAD!!!
            // !!!BAD!!!
            log!("INFO:   Final bone list, {} bones, Removed joint {}", num_bone, joint_one);
            for j in 0..num_bone {
                log!("INFO:     Bone {}, Joint {} to {}", j, self.mem.u16(bone_data + 1), self.mem.u16(bone_data + 3));
                bone_data += 9;
            }
            // !!!BAD!!!
            // !!!BAD!!!
            // !!!BAD!!!
            // Write the new number of bones...
            self.mem.set_u16(base_model_data - 2, num_bone);
            if amount_to_add == 0 && removed_all_bones {
                return true;
            }
        }

        if amount_to_add != 0 {
            // Update all base model pointers at start of file
            data += 16;
            base_model += 1;
            while base_model < num_base_model {
                self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                data += 4;
                self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                data += 4;
                base_model += 1;
            }

            // Update bone frame pointers...
            for _i in 0..num_bone_frame {
                self.mem.set_u32(data, self.mem.u32(data) + amount_to_add as u32);
                data += BONE_FRAME_ENTRY_SIZE;
            }

            // Must recalculate vertex attachments and scalars...
            if insert_bone {
                num_bone -= 1;
                self.render_crunch_bone(start_data, frame, num_bone, 0);
            }
            self.render_generate_bone_normals(start_data, frame);
            for i in 0..num_vertex {
                self.render_attach_vertex_to_bone(start_data, frame, i);
                self.render_crunch_vertex(start_data, frame, i, true, 0);
            }
            return removed_all_bones;
        }
        false
    }

    /// This function adds a joint to a given model.  Returns TRUE if it worked.  If joint_xyz
    /// is NULL, the function removes a joint instead (and associated bones).
    pub fn render_insert_joint(
        &mut self,
        mut data: Ptr,
        frame: u16,
        joint_xyz: Ptr,
        joint_to_remove: u16,
        joint_size: u8,
    ) -> bool {
        let data_start = data;

        // Remove bones attached to joint, if we're deleting a joint...
        log!("INFO:   ");
        log!("INFO:   ");
        log!("INFO:   ");
        let start_data = data;
        let mut bone_delete_okay: bool = false;
        if joint_xyz == NULL {
            // Do up here so our pointers don't get messed up later...
            bone_delete_okay = self.render_insert_bone(start_data, frame, joint_to_remove, 1024, false, 0);
            if bone_delete_okay {
                log!("INFO:   Insert bone said it was okay to delete a joint");
            }
        }

        let flags = self.mem.u16(data);
        data += 2;
        if flags & DDD_EXTERNAL_BONE_FRAMES != 0 {
            return false;
        }
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return false;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // !!!BAD!!!
        // !!!BAD!!!
        // !!!BAD!!!  Check filesize to make sure we have room...  Offset of last frame data to find...
        // !!!BAD!!!
        // Go to the current base model
        let frame_data_start = data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
        let mut frame_data = self.mem.u32(frame_data_start + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let joint_data = self.rdy_read_ptr(data + 8, data_start);

        let num_vertex = self.mem.u16(base_model_data);
        base_model_data += 2;
        base_model_data += 2;
        let mut num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let num_bone = self.mem.u16(base_model_data);
        base_model_data += 2;
        if joint_xyz != NULL {
            // Insert a joint...  Go through all frame data looking for matching base models to add joint position...
            for i in 0..num_bone_frame {
                frame_data = self.mem.u32(frame_data_start + i as u32 * BONE_FRAME_ENTRY_SIZE);
                let mut j = self.mem[frame_data + 2] as u16; // Base model for this frame...
                if j == base_model as u16 {
                    // Need to update this frame...  Insert coordinates...
                    frame_data += 11 + num_bone as u32 * 24;
                    frame_data += num_joint as u32 * 12;
                    if self.sdf_insert_data(frame_data, NULL, 12) {
                        // Put in the coordinate info...
                        self.mem.set_f32(frame_data, self.mem.f32(joint_xyz));
                        self.mem.set_f32(frame_data + 4, self.mem.f32(joint_xyz + 4));
                        self.mem.set_f32(frame_data + 8, self.mem.f32(joint_xyz + 8));

                        // Update frame data pointers...
                        j = i + 1;
                        while j < num_bone_frame {
                            self.mem.set_u32(
                                frame_data_start + j as u32 * BONE_FRAME_ENTRY_SIZE,
                                self.mem.u32(frame_data_start + j as u32 * BONE_FRAME_ENTRY_SIZE) + 12,
                            );
                            j += 1;
                        }
                    }
                }
            }

            // Insert joint info to base model..
            if self.sdf_insert_data(joint_data + ((num_joint as u32) << 2), NULL, 4) {
                // Added the joint to base model data...  Write size...
                self.mem.set_f32(joint_data + ((num_joint as u32) << 2), joint_size as f32 * JOINT_COLLISION_SCALE);

                // Update number of joints for this base model
                num_joint += 1;
                self.mem.set_u16(base_model_data - 4, num_joint);

                // Update all base model pointers at start of file
                data += 12;
                self.mem.set_u32(data, self.mem.u32(data) + 4);
                data += 4;
                base_model += 1;
                while base_model < num_base_model {
                    self.mem.set_u32(data, self.mem.u32(data) + 4);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) + 4);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) + 4);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) + 4);
                    data += 4;
                    self.mem.set_u32(data, self.mem.u32(data) + 4);
                    data += 4;
                    base_model += 1;
                }

                // Update bone frame pointers...
                for _i in 0..num_bone_frame {
                    self.mem.set_u32(data, self.mem.u32(data) + 4);
                    data += BONE_FRAME_ENTRY_SIZE;
                }
                log!("INFO:   Done with insert_joint");
                return true;
            }
            // If it got here, we probably screwed everything up...
            log!("ERROR:  Model corrupted by insert_joint()...  Shoulda fixed that...");
        } else {
            // Delete a given joint
            if joint_to_remove < num_joint {
                // Remove any attached bones to start with...  Should also renumber higher joints...
                if bone_delete_okay {
                    log!("INFO:   Deleting joint {}", joint_to_remove);
                    // Delete joint coordinates in every frame of animation
                    for i in 0..num_bone_frame {
                        frame_data = self.mem.u32(frame_data_start + i as u32 * BONE_FRAME_ENTRY_SIZE);
                        let mut j = self.mem[frame_data + 2] as u16; // Base model for this frame...
                        if j == base_model as u16 {
                            // Need to update this frame...  Insert coordinates...
                            frame_data += 11 + num_bone as u32 * 24;
                            frame_data += joint_to_remove as u32 * 12;
                            if self.sdf_insert_data(frame_data, NULL, -12) {
                                // Update frame data pointers...
                                j = i + 1;
                                while j < num_bone_frame {
                                    self.mem.set_u32(
                                        frame_data_start + j as u32 * BONE_FRAME_ENTRY_SIZE,
                                        self.mem.u32(frame_data_start + j as u32 * BONE_FRAME_ENTRY_SIZE) - 12,
                                    );
                                    j += 1;
                                }
                            }
                        }
                    }

                    // Delete joint info from base model...
                    if self.sdf_insert_data(joint_data + ((joint_to_remove as u32) << 2), NULL, -4) {
                        // Update number of joints for this base model
                        num_joint -= 1;
                        self.mem.set_u16(base_model_data - 4, num_joint);

                        // Update all base model pointers at start of file
                        data += 12;
                        self.mem.set_u32(data, self.mem.u32(data) - 4);
                        data += 4;
                        base_model += 1;
                        while base_model < num_base_model {
                            self.mem.set_u32(data, self.mem.u32(data) - 4);
                            data += 4;
                            self.mem.set_u32(data, self.mem.u32(data) - 4);
                            data += 4;
                            self.mem.set_u32(data, self.mem.u32(data) - 4);
                            data += 4;
                            self.mem.set_u32(data, self.mem.u32(data) - 4);
                            data += 4;
                            self.mem.set_u32(data, self.mem.u32(data) - 4);
                            data += 4;
                            base_model += 1;
                        }

                        // Update bone frame pointers...
                        for _i in 0..num_bone_frame {
                            self.mem.set_u32(data, self.mem.u32(data) - 4);
                            data += BONE_FRAME_ENTRY_SIZE;
                        }

                        // Must recalculate vertex attachments and scalars...
                        self.render_generate_bone_normals(start_data, frame);
                        for i in 0..num_vertex {
                            self.render_attach_vertex_to_bone(start_data, frame, i);
                            self.render_crunch_vertex(start_data, frame, i, true, 0);
                        }
                        log!("INFO:   Done with insert_joint");
                        return true;
                    }
                }
            }
        }
        log!("INFO:   Done with insert_joint");
        false
    }

    /// This function scales the joints and vertices...  Last minute sorta thing...
    pub fn scale_all_joints_and_vertices(&mut self, mut data: Ptr, scale: f32) {
        let data_start = data;

        // Find our bone frames...
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;
        let mut num_vertex: u16 = 0;

        // Scale the bone lengths and vertex positions...
        for base_model in 0..num_base_model {
            let detail_level: u8 = 0;
            let mut base_data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
            base_data = self.rdy_read_ptr(base_data, data_start);
            num_vertex = self.mem.u16(base_data);
            base_data += 6;
            let num_bone = self.mem.u16(base_data);
            base_data += 2;

            for _i in 0..num_vertex {
                let position_xyz = base_data;
                self.mem.set_f32(position_xyz, self.mem.f32(position_xyz) * scale);
                self.mem.set_f32(position_xyz + 4, self.mem.f32(position_xyz + 4) * scale);
                self.mem.set_f32(position_xyz + 8, self.mem.f32(position_xyz + 8) * scale);
                base_data += 64;
            }

            base_data = data + base_model as u32 * 20 + 16 + num_base_model as u32 * 20 * detail_level as u32;
            base_data = self.rdy_read_ptr(base_data, data_start);
            base_data += 5;
            for _i in 0..num_bone {
                let temp = self.mem.f32(base_data);
                self.mem.set_f32(base_data, temp * scale);
                base_data += 9;
            }
        }

        // Scale the joint locations...
        for frame in 0..num_bone_frame {
            let mut frame_data = self
                .mem
                .u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);

            // Find number of bones and joints for bone frame...
            let base_model = self.mem[frame_data + 2];
            let detail_level: u8 = 0;
            let mut base_data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
            base_data = self.rdy_read_ptr(base_data, data_start);
            base_data += 4;
            let num_joint = self.mem.u16(base_data);
            base_data += 2;
            let num_bone = self.mem.u16(base_data);

            // Skip to joint positions...
            // Scale all of the bones...
            frame_data += 11 + num_bone as u32 * 24;

            // Now handle each joint's scaling...
            let mut position_xyz = frame_data;
            for _i in 0..num_joint {
                self.mem.set_f32(position_xyz, self.mem.f32(position_xyz) * scale);
                self.mem.set_f32(position_xyz + 4, self.mem.f32(position_xyz + 4) * scale);
                self.mem.set_f32(position_xyz + 8, self.mem.f32(position_xyz + 8) * scale);
                position_xyz += 12;
            }
        }

        for i in 0..num_vertex {
            self.render_attach_vertex_to_bone(data_start, 0, i);
            self.render_crunch_vertex(data_start, 0, i, true, 0);
        }
    }

    /// A better version of the function below...  Gets velocity of each joint from the
    /// its position in the previous frame...
    pub fn break_anim_joints(&mut self, mut data: Ptr, frame: u16) {
        let data_start = data;

        // Error check...
        if frame < 2 {
            return;
        }
        let last_frame = frame - 2;
        let next_frame = frame - 1;

        // Find our bone frames...
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut last_frame_data = self
            .mem
            .u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + last_frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut next_frame_data = self
            .mem
            .u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + next_frame as u32 * BONE_FRAME_ENTRY_SIZE);

        // Find number of bones and joints for bone frame...
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let num_joint = self.mem.u16(data);
        data += 2;
        let num_bone = self.mem.u16(data);

        // Error check...
        if base_model != self.mem[last_frame_data + 2] {
            return;
        }
        if base_model != self.mem[next_frame_data + 2] {
            return;
        }

        // Skip to joint positions...
        frame_data += 11 + num_bone as u32 * 24;
        last_frame_data += 11 + num_bone as u32 * 24;
        next_frame_data += 11 + num_bone as u32 * 24;

        // Now handle each joint's movement offset...
        let mut position_xyz = frame_data;
        let mut last_position_xyz = last_frame_data;
        let mut next_position_xyz = next_frame_data;

        // Floor level...
        let z: f32 = 0.0;
        let mut velocity_xyz: [f32; 3] = [0.0; 3];
        for _i in 0..num_joint {
            velocity_xyz[X] = self.mem.f32(next_position_xyz) - self.mem.f32(last_position_xyz);
            velocity_xyz[Y] = self.mem.f32(next_position_xyz + 4) - self.mem.f32(last_position_xyz + 4);
            velocity_xyz[Z] = self.mem.f32(next_position_xyz + 8) - self.mem.f32(last_position_xyz + 8);
            velocity_xyz[Z] -= 0.03;
            self.mem.set_f32(position_xyz, self.mem.f32(position_xyz) + velocity_xyz[X]);
            self.mem.set_f32(position_xyz + 4, self.mem.f32(position_xyz + 4) + velocity_xyz[Y]);
            self.mem.set_f32(position_xyz + 8, self.mem.f32(position_xyz + 8) + velocity_xyz[Z]);
            if self.mem.f32(position_xyz + 8) < z {
                self.mem.set_f32(position_xyz, self.mem.f32(position_xyz) - (velocity_xyz[X] * 0.25));
                self.mem.set_f32(position_xyz + 4, self.mem.f32(position_xyz + 4) - (velocity_xyz[Y] * 0.25));

                self.mem.set_f32(position_xyz + 8, self.mem.f32(position_xyz + 8) - z);
                self.mem.set_f32(position_xyz + 8, self.mem.f32(position_xyz + 8) * -0.5);
                self.mem.set_f32(position_xyz + 8, self.mem.f32(position_xyz + 8) + z);
            }
            position_xyz += 12;
            last_position_xyz += 12;
            next_position_xyz += 12;
        }

        self.render_fix_model_to_bone_length(data_start, frame, 9999);
        self.render_generate_bone_normals(data_start, frame);
    }

    /// This function rotates the selected vertices 90' clockwise, around the
    /// z axis (up).
    pub fn rotate_selected_vertices(&mut self, data: Ptr, frame: u16) {
        for i in 0..self.render.select_num {
            let x = self.mem.f32(SELECT_XYZ + i as u32 * 12);
            let y = self.mem.f32(SELECT_XYZ + i as u32 * 12 + 4);
            self.mem.set_f32(SELECT_XYZ + i as u32 * 12, -y);
            self.mem.set_f32(SELECT_XYZ + i as u32 * 12 + 4, x);
            self.mem.set_f32(self.mem.u32(SELECT_DATA + i as u32 * 4), -y);
            self.mem.set_f32(self.mem.u32(SELECT_DATA + i as u32 * 4) + 4, x);
            // Recrunch the bone scalars too
            self.render_attach_vertex_to_bone(data, frame, self.render.select_list[i as usize]);
            self.render_crunch_vertex(data, frame, self.render.select_list[i as usize], true, 0);
        }
    }

    /// This function flips the selected points about a certain axis.  Also flips the
    /// normals of selected triangles...
    pub fn flip_selected_vertices(&mut self, mut data: Ptr, frame: u16, axis: u8) {
        let data_start = data;

        // Flip each of 'em...
        if axis <= Z as u8 {
            for i in 0..self.render.select_num {
                self.mem.set_f32(
                    SELECT_XYZ + i as u32 * 12 + axis as u32 * 4,
                    -self.mem.f32(SELECT_XYZ + i as u32 * 12 + axis as u32 * 4),
                );
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + i as u32 * 4) + axis as u32 * 4,
                    -self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4) + axis as u32 * 4),
                );
                // Recrunch the bone scalars too
                self.render_attach_vertex_to_bone(data, frame, self.render.select_list[i as usize]);
                self.render_crunch_vertex(data, frame, self.render.select_list[i as usize], true, 0);
            }
        }

        // Run through each triangle, flipping normals if all three points are selected...
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return;
        }
        if self.render.select_num < 3 {
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut texture_data = self.rdy_read_ptr(data + 8, data_start);

        // Go through each triangle...
        for _m in 0..MAX_DDD_TEXTURE {
            let texture_mode = self.mem[texture_data];
            texture_data += 1;
            if texture_mode != 0 {
                // Texture is turned on...
                texture_data += 2;

                // Strips...
                let num_primitive = self.mem.u16(texture_data);
                texture_data += 2;
                for _i in 0..num_primitive {
                    let mut amount_added: i32 = 0;
                    let num_primitive_vertex = self.mem.u16(texture_data);
                    texture_data += 2;
                    for _j in 0..num_primitive_vertex {
                        if self.select_inlist(self.mem.u16(texture_data)) {
                            amount_added += 1;
                        }
                        texture_data += 4;
                    }
                    if amount_added == num_primitive_vertex as i32 {
                        // Found a match...  Flip it...
                        let j = self.mem.u16(texture_data - 4);
                        let k = self.mem.u16(texture_data - 2);
                        self.mem.set_u16(texture_data - 4, self.mem.u16(texture_data - 8));
                        self.mem.set_u16(texture_data - 2, self.mem.u16(texture_data - 6));
                        self.mem.set_u16(texture_data - 8, j);
                        self.mem.set_u16(texture_data - 6, k);
                    }
                }

                // Skip fans...
                texture_data += 2;
            }
        }
    }

    /// This function returns a pointer to the start of a set of triangles within an RDY
    /// file.
    pub fn get_start_of_triangles(&mut self, mut data: Ptr, frame: u16, texture: u8) -> Ptr {
        let data_start = data;

        // Run through each triangle until we get to the desired texture...
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return NULL;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;

        let mut texture_data = self.rdy_read_ptr(data, data_start);
        let num_joint = self.mem.u16(texture_data + 4);
        let num_bone = self.mem.u16(texture_data + 6);

        texture_data = self.rdy_read_ptr(data + 8, data_start);

        // Go through each triangle...
        for m in 0..MAX_DDD_TEXTURE {
            if m == texture as u16 {
                return texture_data;
            }
            let texture_mode = self.mem[texture_data];
            texture_data += 1;
            if texture_mode != 0 {
                // Texture is turned on...
                texture_data += 2;

                // Strips...
                let num_primitive = self.mem.u16(texture_data);
                texture_data += 2;
                for _i in 0..num_primitive {
                    let num_primitive_vertex = self.mem.u16(texture_data);
                    texture_data += 2;
                    for _j in 0..num_primitive_vertex {
                        texture_data += 4;
                    }
                }

                // Skip fans...
                texture_data += 2;
            }
        }

        // Requested texture was more than we're supposed to have...  Means we're requesting cartoon line data...
        // Skip joints...
        texture_data += 4 * num_joint as u32;

        // Skip bones...
        texture_data += 9 * num_bone as u32;

        // Should be at cartoon lines...
        texture_data
    }

    /// This function finds the best pairs of vertices within the selected group, and turns
    /// each pair into a single vertex.  Renumbers triangle associations to match.
    /// If glue_instead is set, it doesn't delete the extra vertices...
    pub fn weld_selected_vertices(&mut self, data: Ptr, frame: u16, glue_instead: u8) {
        let stack = self.mem.enter();
        let distance_xyz = self.mem.alloca(12); // [f32; 3]

        // Need an even number of 'em
        if self.render.select_num & 1 != 0 {
            if (self.input.key_down[SCANCODE_LSHIFT] || self.input.key_down[SCANCODE_RSHIFT])
                && self.render.select_num > 2
            {
                self.render.select_num -= 1;
            } else {
                self.message_add(TEXT_ERROR_NEED_AN_EVEN, NULL, false);
                self.mem.leave(stack);
                return;
            }
        }

        // Flag each of our selected vertices as having no partner...
        for i in 0..self.render.select_num {
            self.render.select_flag[i as usize] = MAX_VERTEX;
        }

        // Find a partner for each vertex
        for i in 0..self.render.select_num {
            // Does it have a partner yet?
            if self.render.select_flag[i as usize] == MAX_VERTEX {
                // Nope, so find one...
                let mut best_partner = MAX_VERTEX;
                let mut best_distance: f32 = 9999.9;
                let mut j = i + 1;
                while j < self.render.select_num {
                    // Can we pair it with this one?
                    if self.render.select_flag[j as usize] == MAX_VERTEX {
                        // Yup, so check how close they are...
                        self.mem.set_f32(
                            distance_xyz,
                            self.mem.f32(SELECT_XYZ + j as u32 * 12) - self.mem.f32(SELECT_XYZ + i as u32 * 12),
                        );
                        self.mem.set_f32(
                            distance_xyz + 4,
                            self.mem.f32(SELECT_XYZ + j as u32 * 12 + 4) - self.mem.f32(SELECT_XYZ + i as u32 * 12 + 4),
                        );
                        self.mem.set_f32(
                            distance_xyz + 8,
                            self.mem.f32(SELECT_XYZ + j as u32 * 12 + 8) - self.mem.f32(SELECT_XYZ + i as u32 * 12 + 8),
                        );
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
                self.render.select_flag[i as usize] = best_partner;
                self.render.select_flag[best_partner as usize] = i;
                // Find the center of the points, and move both to that location
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + i as u32 * 4),
                    (self.mem.f32(SELECT_XYZ + i as u32 * 12) + self.mem.f32(SELECT_XYZ + best_partner as u32 * 12))
                        * 0.5,
                );
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + i as u32 * 4) + 4,
                    (self.mem.f32(SELECT_XYZ + i as u32 * 12 + 4)
                        + self.mem.f32(SELECT_XYZ + best_partner as u32 * 12 + 4))
                        * 0.5,
                );
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + i as u32 * 4) + 8,
                    (self.mem.f32(SELECT_XYZ + i as u32 * 12 + 8)
                        + self.mem.f32(SELECT_XYZ + best_partner as u32 * 12 + 8))
                        * 0.5,
                );
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + best_partner as u32 * 4),
                    self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4)),
                );
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + best_partner as u32 * 4) + 4,
                    self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4) + 4),
                );
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + best_partner as u32 * 4) + 8,
                    self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4) + 8),
                );
            }
        }
        self.select_update_xyz();

        if glue_instead != 0 {
            // Recrunch all selected vertices, so they're in the right positions....
            for i in 0..5000u16 {
                if self.select_inlist(i) {
                    self.render_attach_vertex_to_bone(data, frame, i);
                    self.render_crunch_vertex(data, frame, i, true, 0);
                }
            }
        } else {
            // Delete the higher vertex of each pair...  Do in weird order so it doesn't mess up...
            // Do with hacked in replacement thing...
            let mut i: u16 = 5000;
            while i > 0 {
                i -= 1;
                if self.select_inlist(i) && self.render.select_flag[self.render.select_index as usize] != MAX_VERTEX {
                    // Delete the vertex, and replace any reference with one to its partner...
                    // Flag its partner to not be deleted...
                    let best_partner = self.render.select_flag[self.render.select_index as usize];
                    self.render_insert_vertex(data, frame, NULL, i, self.render.select_list[best_partner as usize]);
                    self.render.select_flag[best_partner as usize] = MAX_VERTEX;

                    // Recrunch the bone scalars for the undeleted partner...
                    self.render_attach_vertex_to_bone(data, frame, self.render.select_list[best_partner as usize]);
                    self.render_crunch_vertex(data, frame, self.render.select_list[best_partner as usize], true, 0);
                }
            }
        }
        {
            self.render.select_num = 0;
        }
        self.mem.leave(stack);
    }

    /// This function finds the best pairs of tex vertices within the selected group, and turns
    /// each pair into a single tex vertex.  Renumbers triangle associations to match.
    pub fn weld_selected_tex_vertices(&mut self, data: Ptr, frame: u16) {
        let stack = self.mem.enter();
        let distance_xyz = self.mem.alloca(12); // [f32; 3]

        // Need an even number of 'em
        if self.render.select_num & 1 != 0 {
            if (self.input.key_down[SCANCODE_LSHIFT] || self.input.key_down[SCANCODE_RSHIFT])
                && self.render.select_num > 2
            {
                self.render.select_num -= 1;
            } else {
                self.message_add(TEXT_ERROR_NEED_AN_EVEN, NULL, false);
                self.mem.leave(stack);
                return;
            }
        }

        // Flag each of our selected vertices as having no partner...
        for i in 0..self.render.select_num {
            self.render.select_flag[i as usize] = MAX_TEX_VERTEX;
        }

        // Find a partner for each vertex
        for i in 0..self.render.select_num {
            // Does it have a partner yet?
            if self.render.select_flag[i as usize] == MAX_TEX_VERTEX {
                // Nope, so find one...
                let mut best_partner = MAX_TEX_VERTEX;
                let mut best_distance: f32 = 9999.9;
                let mut j = i + 1;
                while j < self.render.select_num {
                    // Can we pair it with this one?
                    if self.render.select_flag[j as usize] == MAX_TEX_VERTEX {
                        // Yup, so check how close they are...
                        self.mem.set_f32(
                            distance_xyz,
                            self.mem.f32(SELECT_XYZ + j as u32 * 12) - self.mem.f32(SELECT_XYZ + i as u32 * 12),
                        );
                        self.mem.set_f32(
                            distance_xyz + 4,
                            self.mem.f32(SELECT_XYZ + j as u32 * 12 + 4) - self.mem.f32(SELECT_XYZ + i as u32 * 12 + 4),
                        );
                        self.mem.set_f32(distance_xyz + 8, 0.0);
                        let distance = self.vector_length(distance_xyz);
                        if distance < best_distance {
                            best_partner = j;
                            best_distance = distance;
                        }
                    }
                    j += 1;
                }
                // Shoulda found a partner, so exit if it didn't
                if best_partner == MAX_TEX_VERTEX {
                    log!("ERROR:  Partnering error...  Shouldn't happen...");
                    self.mem.leave(stack);
                    return;
                }
                // Remember our partners...
                self.render.select_flag[i as usize] = best_partner;
                self.render.select_flag[best_partner as usize] = i;
                // Find the center of the points, and move both to that location
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + i as u32 * 4),
                    (self.mem.f32(SELECT_XYZ + i as u32 * 12) + self.mem.f32(SELECT_XYZ + best_partner as u32 * 12))
                        * 0.5,
                );
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + i as u32 * 4) + 4,
                    (self.mem.f32(SELECT_XYZ + i as u32 * 12 + 4)
                        + self.mem.f32(SELECT_XYZ + best_partner as u32 * 12 + 4))
                        * 0.5,
                );
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + best_partner as u32 * 4),
                    self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4)),
                );
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + best_partner as u32 * 4) + 4,
                    self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4) + 4),
                );
            }
        }
        self.select_update_xy();

        // Delete the higher vertex of each pair...  Do in weird order so it doesn't mess up...
        // Do with hacked in replacement thing...
        let mut i: u16 = 5000;
        while i > 0 {
            i -= 1;
            if self.select_inlist(i) && self.render.select_flag[self.render.select_index as usize] != MAX_TEX_VERTEX {
                // Delete the vertex, and replace any reference with one to its partner...
                // Flag its partner to not be deleted...
                let best_partner = self.render.select_flag[self.render.select_index as usize];
                self.render_insert_tex_vertex(data, frame, NULL, i, self.render.select_list[best_partner as usize]);
                self.render.select_flag[best_partner as usize] = MAX_TEX_VERTEX;
            }
        }
        {
            self.render.select_num = 0;
        }
        self.mem.leave(stack);
    }

    /// This function shrinks the selected texture vertices...
    pub fn scale_selected_tex_vertices(&mut self, _data: Ptr, _frame: u16, axis: u8, scale: f32) {
        if axis < 2 {
            // Scaling the x or y axis...
            let add = (1.0 - scale) * 0.5;
            for i in 0..self.render.select_num {
                self.mem.set_f32(
                    self.mem.u32(SELECT_DATA + i as u32 * 4) + axis as u32 * 4,
                    self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4) + axis as u32 * 4) * scale + add,
                );
            }
        } else {
            // Really doing eye placement thing...  Lock vertices to nearest position...
            for i in 0..self.render.select_num {
                let mut temp = (self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4)) * 2.0 + 0.5) as i32;
                self.mem.set_f32(self.mem.u32(SELECT_DATA + i as u32 * 4), temp as f32 * 0.5);
                temp = (self.mem.f32(self.mem.u32(SELECT_DATA + i as u32 * 4) + 4) * 2.0 + 0.5) as i32;
                self.mem.set_f32(self.mem.u32(SELECT_DATA + i as u32 * 4) + 4, temp as f32 * 0.5);
            }
        }
        self.select_update_xy();
    }

    /// This function draws a bounding box test thing for the modeler
    pub fn render_bounding_box(&self) {
        self.display_color(WHITE);

        // Small box...
        display_start_line_loop();
        display_vertex_xyz(-1.0, -1.0, 0.0);
        display_vertex_xyz(1.0, -1.0, 0.0);
        display_vertex_xyz(1.0, 1.0, 0.0);
        display_vertex_xyz(-1.0, 1.0, 0.0);
        display_end();

        // Medium box...
        display_start_line_loop();
        display_vertex_xyz(-2.0, -2.0, 0.0);
        display_vertex_xyz(2.0, -2.0, 0.0);
        display_vertex_xyz(2.0, 2.0, 0.0);
        display_vertex_xyz(-2.0, 2.0, 0.0);
        display_end();

        // Large box...
        display_start_line_loop();
        display_vertex_xyz(-3.0, -3.0, 0.0);
        display_vertex_xyz(3.0, -3.0, 0.0);
        display_vertex_xyz(3.0, 3.0, 0.0);
        display_vertex_xyz(-3.0, 3.0, 0.0);
        display_end();
    }

    /// This function draws 3D axis lines
    pub fn render_axis(&self) {
        display_start_line();
        self.display_color(RED);
        display_vertex_xyz(0.0, 0.0, 0.0);
        display_vertex_xyz(1.0, 0.0, 0.0);
        display_end();

        display_start_line();
        self.display_color(GREEN);
        display_vertex_xyz(0.0, 0.0, 0.0);
        display_vertex_xyz(0.0, 1.0, 0.0);
        display_end();

        display_start_line();
        self.display_color(BLUE);
        display_vertex_xyz(0.0, 0.0, 0.0);
        display_vertex_xyz(0.0, 0.0, 1.0);
        display_end();
    }

    /// This function changes the base model for a given frame, and replaces bone/joint locations
    /// with values from the Boning Model frame.  If new_base_model is 65535, the function returns
    /// the current base_model for the given frame.  Otherwise, it returns TRUE if the frame
    /// changed okay, or FALSE if there was a problem.
    pub fn render_change_frame_base_model(&mut self, mut data: Ptr, frame: u16, new_base_model: u16) -> u16 {
        let stack = self.mem.enter();
        let base_model_data_start = self.mem.alloca(4); // Ptr
        let data_start = data;

        // Go to the current base model, and determine its size
        data += 2;
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        self.mem.set_u32(base_model_data_start, data);
        let frame_data_start = data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
        let mut frame_data: Ptr;
        if new_base_model == 65535 {
            // Return the base model for the specified frame...
            frame_data = self.mem.u32(frame_data_start + frame as u32 * 4);
            let result = self.mem[frame_data + 2] as u16;
            self.mem.leave(stack);
            return result;
        }
        if new_base_model >= num_base_model as u16 {
            self.mem.leave(stack);
            return 0;
        }

        // Need to change the base model for the given frame...
        // Start by finding the first frame that uses the desired base model...  Quit if there isn't one...
        let mut j = num_bone_frame;
        let mut i: u16 = 0;
        while i < num_bone_frame {
            frame_data = self.mem.u32(frame_data_start + i as u32 * 4);
            if self.mem[frame_data + 2] as u16 == new_base_model {
                j = i;
                i = num_bone_frame;
            }
            i += 1;
        }
        if j == num_bone_frame {
            self.mem.leave(stack);
            return 0; // Not found...
        }
        let copy_from_frame = j;

        // Determine the size of the current frame...
        frame_data = self.mem.u32(frame_data_start + frame as u32 * 4);
        let mut base_model = self.mem[frame_data + 2];
        let mut base_model_data =
            self.rdy_read_ptr(self.mem.u32(base_model_data_start) + base_model as u32 * 5 * 4, data_start);
        let mut num_joint = self.mem.u16(base_model_data + 4);
        let mut num_bone = self.mem.u16(base_model_data + 6);
        let mut size = 11 + 24 * num_bone as i32 + 12 * num_joint as i32;
        frame_data += size as u32;
        for _i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
            let alpha = self.mem[frame_data];
            frame_data += 1;
            size += 1;
            if alpha != 0 {
                size += 32;
                frame_data += 32;
            }
        }
        frame_data -= size as u32;
        let new_frame_data = frame_data;

        // Determine the size of the desired base model frame...
        frame_data = self.mem.u32(frame_data_start + copy_from_frame as u32 * 4);
        base_model = self.mem[frame_data + 2];
        base_model_data =
            self.rdy_read_ptr(self.mem.u32(base_model_data_start) + base_model as u32 * 5 * 4, data_start);
        num_joint = self.mem.u16(base_model_data + 4);
        num_bone = self.mem.u16(base_model_data + 6);
        let mut copy_from_size = 11 + 24 * num_bone as i32 + 12 * num_joint as i32;
        frame_data += copy_from_size as u32;
        for _i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
            let alpha = self.mem[frame_data];
            frame_data += 1;
            copy_from_size += 1;
            if alpha != 0 {
                copy_from_size += 32;
                frame_data += 32;
            }
        }
        frame_data -= size as u32;

        // Delete the current frame, and move the desired one into its spot...
        self.mem.copy(self.common.mainbuffer, frame_data, copy_from_size as u32);
        if self.sdf_insert_data(new_frame_data, NULL, -size) {
            self.sdf_insert_data(new_frame_data, self.common.mainbuffer, copy_from_size);
            // Change the pointers to all of the later frames to be correct...
            size = copy_from_size - size; // Amount to push 'em back...
            i = frame + 1;
            while i < num_bone_frame {
                self.mem.set_u32(
                    frame_data_start + i as u32 * 4,
                    self.mem.u32(frame_data_start + i as u32 * 4) + size as u32,
                );
                i += 1;
            }
            self.mem.leave(stack);
            return 1;
        }
        self.mem.leave(stack);
        0
    }

    /// This function adds a new base model to a given file.  New one is a copy of the given
    /// one.  If insert mode is FALSE, the given base_model is deleted instead (frame is really
    /// base model in this case...)
    pub fn render_insert_base_model(&mut self, mut data: Ptr, frame: u16, insert_mode: u8) -> bool {
        let data_start = data;

        // Go to the current base model, and determine its size
        let start_data = data;
        data += 2;
        data += 1;
        let mut num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if insert_mode != 0 && frame >= num_bone_frame {
            return false;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        let mut base_model_data_start = data;
        let mut frame_data_start = data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
        let mut frame_data: Ptr;

        let base_model: u16 = if insert_mode != 0 {
            frame_data = self.mem.u32(frame_data_start + frame as u32 * 4);
            self.mem[frame_data + 2] as u16
        } else {
            frame
        };
        if base_model >= num_base_model as u16 {
            return false;
        }
        let detail_level: u8 = 0;
        let mut base_model_data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        data = base_model_data;
        let bone_data = self.rdy_read_ptr(base_model_data + 16, data_start);
        base_model_data = self.rdy_read_ptr(base_model_data, data_start);
        let num_bone = self.mem.u16(base_model_data + 6);
        let mut size = (bone_data - base_model_data) as i32;
        size += num_bone as i32 * 9;
        let num_line = self.mem.u16(base_model_data + size as u32);
        size += num_line as i32 * 8 + 2;

        // Which mode are we in?
        if insert_mode != 0 {
            // Try to copy the data...
            if num_base_model == 255 {
                return false;
            }
            if self.sdf_insert_data(base_model_data + size as u32, base_model_data, size) {
                // Increase the number of base models...
                num_base_model += 1;
                self.mem[start_data + 3] = num_base_model;

                // Now insert a new pointer block in the base model stuff...
                self.sdf_insert_data(data + 20, data, 20);

                // Okay, now update all of the base model pointers
                for i in 0..num_base_model as u16 {
                    if i > base_model {
                        self.mem
                            .set_u32(base_model_data_start, self.mem.u32(base_model_data_start) + (size as u32 + 20));
                        self.mem.set_u32(
                            base_model_data_start + 4,
                            self.mem.u32(base_model_data_start + 4) + (size as u32 + 20),
                        );
                        self.mem.set_u32(
                            base_model_data_start + 8,
                            self.mem.u32(base_model_data_start + 8) + (size as u32 + 20),
                        );
                        self.mem.set_u32(
                            base_model_data_start + 12,
                            self.mem.u32(base_model_data_start + 12) + (size as u32 + 20),
                        );
                        self.mem.set_u32(
                            base_model_data_start + 16,
                            self.mem.u32(base_model_data_start + 16) + (size as u32 + 20),
                        );
                    } else {
                        self.mem.set_u32(base_model_data_start, self.mem.u32(base_model_data_start) + 20);
                        self.mem.set_u32(base_model_data_start + 4, self.mem.u32(base_model_data_start + 4) + 20);
                        self.mem.set_u32(base_model_data_start + 8, self.mem.u32(base_model_data_start + 8) + 20);
                        self.mem.set_u32(base_model_data_start + 12, self.mem.u32(base_model_data_start + 12) + 20);
                        self.mem.set_u32(base_model_data_start + 16, self.mem.u32(base_model_data_start + 16) + 20);
                    }
                    base_model_data_start += 20;
                }
                frame_data_start += BASE_MODEL_ENTRY_SIZE;

                // Now update all of the frame pointers, update base model references while we're at it...
                for i in 0..num_bone_frame {
                    self.mem.set_u32(
                        frame_data_start + i as u32 * 4,
                        self.mem.u32(frame_data_start + i as u32 * 4) + (size as u32 + 20),
                    );
                    frame_data = self.mem.u32(frame_data_start + i as u32 * 4);
                    if self.mem[frame_data + 2] as u16 > base_model {
                        self.mem[frame_data + 2] += 1;
                    }
                }

                // Now change the base model of the current frame to be the new base model...
                frame_data = self.mem.u32(frame_data_start + frame as u32 * 4);
                self.mem[frame_data + 2] += 1;
                return true;
            }
        } else {
            // Make sure the base model isn't being used
            for i in 0..num_bone_frame {
                frame_data = self.mem.u32(frame_data_start + i as u32 * 4);
                if self.mem[frame_data + 2] as u16 == base_model {
                    return false;
                }
            }

            // Try to delete the data...
            if num_base_model == 1 {
                return false;
            }
            if self.sdf_insert_data(base_model_data, NULL, -size) {
                // Decrease the number of base models...
                num_base_model -= 1;
                self.mem[start_data + 3] = num_base_model;

                // Now get rid of the pointer block in the base model stuff...
                self.sdf_insert_data(data, NULL, -20);

                // Okay, now update all of the base model pointers
                for i in 0..num_base_model as u16 {
                    if i >= base_model {
                        self.mem
                            .set_u32(base_model_data_start, self.mem.u32(base_model_data_start) - (size as u32 + 20));
                        self.mem.set_u32(
                            base_model_data_start + 4,
                            self.mem.u32(base_model_data_start + 4) - (size as u32 + 20),
                        );
                        self.mem.set_u32(
                            base_model_data_start + 8,
                            self.mem.u32(base_model_data_start + 8) - (size as u32 + 20),
                        );
                        self.mem.set_u32(
                            base_model_data_start + 12,
                            self.mem.u32(base_model_data_start + 12) - (size as u32 + 20),
                        );
                        self.mem.set_u32(
                            base_model_data_start + 16,
                            self.mem.u32(base_model_data_start + 16) - (size as u32 + 20),
                        );
                    } else {
                        self.mem.set_u32(base_model_data_start, self.mem.u32(base_model_data_start) - 20);
                        self.mem.set_u32(base_model_data_start + 4, self.mem.u32(base_model_data_start + 4) - 20);
                        self.mem.set_u32(base_model_data_start + 8, self.mem.u32(base_model_data_start + 8) - 20);
                        self.mem.set_u32(base_model_data_start + 12, self.mem.u32(base_model_data_start + 12) - 20);
                        self.mem.set_u32(base_model_data_start + 16, self.mem.u32(base_model_data_start + 16) - 20);
                    }
                    base_model_data_start += 20;
                }
                frame_data_start -= BASE_MODEL_ENTRY_SIZE;

                // Now update all of the frame pointers, update base model references while we're at it...
                for i in 0..num_bone_frame {
                    self.mem.set_u32(
                        frame_data_start + i as u32 * 4,
                        self.mem.u32(frame_data_start + i as u32 * 4) - (size as u32 + 20),
                    );
                    frame_data = self.mem.u32(frame_data_start + i as u32 * 4);
                    if self.mem[frame_data + 2] as u16 > base_model {
                        self.mem[frame_data + 2] -= 1;
                    }
                }
                return true;
            }
        }
        false
    }

    /// This function returns a pointer to the start of a given frame's data.
    /// Returns NULL if external frames or if there's some other problem...
    pub fn get_start_of_frame(&self, mut data: Ptr, frame: u16) -> Ptr {
        let flags = self.mem.u16(data);
        data += 3;
        if flags & DDD_EXTERNAL_BONE_FRAMES != 0 {
            return NULL;
        }
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return NULL;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let mut frame_data = data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
        frame_data = self.mem.u32(frame_data + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        frame_data
    }

    /// This function returns a pointer to the frame's pointer...  Blarg...
    pub fn get_frame_pointer(&self, mut data: Ptr, frame: u16) -> Ptr {
        let flags = self.mem.u16(data);
        data += 3;
        if flags & DDD_EXTERNAL_BONE_FRAMES != 0 {
            return NULL;
        }
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return NULL;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let mut frame_data = data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
        frame_data += frame as u32 * BONE_FRAME_ENTRY_SIZE;
        frame_data
    }

    /// This function returns the number of bones in base model 0 of the given RDY file...
    pub fn get_number_of_bones(&mut self, mut data: Ptr) -> u16 {
        let data_start = data;
        data += 6;
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to base model 0
        data = self.rdy_read_ptr(data, data_start) + 6;
        self.mem.u16(data)
    }

    /// This function returns a pointer to the start of a frame's shadow data...
    pub fn get_start_of_frame_shadows(&mut self, mut data: Ptr, frame: u16) -> Ptr {
        let data_start = data;

        data += 3;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return NULL;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let mut frame_data = data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
        frame_data = self.mem.u32(frame_data + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        data += base_model as u32 * 20;
        data = self.rdy_read_ptr(data, data_start);
        data += 4;
        let num_joint = self.mem.u16(data);
        data += 2;
        let num_bone = self.mem.u16(data);
        frame_data += 11 + 24 * num_bone as u32 + 12 * num_joint as u32;
        frame_data
    }

    /// This function inserts a copy of the given frame directly after the original.  Deletes
    /// the given frame if insert_mode is FALSE.  Returns TRUE if it worked, FALSE if not.
    pub fn render_insert_frame(&mut self, mut data: Ptr, mut frame: u16, insert_mode: u8) -> bool {
        let data_start = data;

        let start_data = data;
        let flags = self.mem.u16(data);
        data += 2;
        if flags & DDD_EXTERNAL_BONE_FRAMES != 0 {
            return false;
        }
        let num_detail_level = self.mem[data];
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let mut num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return false;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;
        let base_model_data_start = data;

        // Go to the current base model
        let frame_data_start = data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;
        let mut frame_data = self.mem.u32(frame_data_start + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        let detail_level: u8 = 0;
        data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        base_model_data += 4;
        let num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let num_bone = self.mem.u16(base_model_data);

        // Determine data size...   Need to count shadows...
        let mut size = 11 + 24 * num_bone + 12 * num_joint;
        frame_data += size as u32;
        for _i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
            let alpha = self.mem[frame_data];
            frame_data += 1;
            size += 1;
            if alpha != 0 {
                size += 32;
                frame_data += 32;
            }
        }

        if insert_mode != 0 {
            log!("INFO:   Frame insert, {} to {}", frame, frame as i32 + 1);
            log!("INFO:     Frame {} is {} bytes", frame, size);

            // Insert a frame...  Copy current one...
            if self.sdf_insert_data(frame_data, frame_data - size as u32, size as i32) {
                log!("INFO:     Inserted data");
                // Update number of frames for this base model
                let new_frame_data = frame_data;
                num_bone_frame += 1;
                self.mem.set_u16(start_data + 4, num_bone_frame);
                log!("INFO:     Num_bone_frame updated");

                // Update bone frame pointers...
                frame += 1;
                frame_data = frame_data_start + frame as u32 * BONE_FRAME_ENTRY_SIZE;
                if self.sdf_insert_data(frame_data, NULL, BONE_FRAME_ENTRY_SIZE as i32) {
                    log!("INFO:     Added bone frame pointer for frame {}", frame);
                    self.mem.set_u32(frame_data, new_frame_data);
                    frame_data += BONE_FRAME_ENTRY_SIZE;
                    frame += 1;
                    while frame < num_bone_frame {
                        log!("INFO:     Pushed back pointer for frame {} by size", frame);
                        self.mem.set_u32(frame_data, self.mem.u32(frame_data) + size as u32);
                        frame_data += BONE_FRAME_ENTRY_SIZE;
                        frame += 1;
                    }

                    // Update every every base model pointer to account for
                    // scoochin' 'em back with last insert...
                    base_model_data = base_model_data_start;
                    for i in 0..num_detail_level as u16 {
                        for j in 0..num_base_model as u16 {
                            log!("INFO:     Pushed base {}, Detail {}, back by BONE_FRAME_ENTRY_SIZE", j, i);
                            self.mem.set_u32(base_model_data, self.mem.u32(base_model_data) + BONE_FRAME_ENTRY_SIZE);
                            base_model_data += 4;
                            self.mem.set_u32(base_model_data, self.mem.u32(base_model_data) + BONE_FRAME_ENTRY_SIZE);
                            base_model_data += 4;
                            self.mem.set_u32(base_model_data, self.mem.u32(base_model_data) + BONE_FRAME_ENTRY_SIZE);
                            base_model_data += 4;
                            self.mem.set_u32(base_model_data, self.mem.u32(base_model_data) + BONE_FRAME_ENTRY_SIZE);
                            base_model_data += 4;
                            self.mem.set_u32(base_model_data, self.mem.u32(base_model_data) + BONE_FRAME_ENTRY_SIZE);
                            base_model_data += 4;
                        }
                    }

                    // Update every bone frame pointer to account for
                    // scoochin' 'em back with last insert...
                    frame_data = frame_data_start;
                    for frame in 0..num_bone_frame {
                        log!("INFO:     Pushed back frame {} by BONE_FRAME_ENTRY_SIZE", frame);
                        self.mem.set_u32(frame_data, self.mem.u32(frame_data) + BONE_FRAME_ENTRY_SIZE);
                        frame_data += BONE_FRAME_ENTRY_SIZE;
                    }

                    return true;
                }
            }
        } else {
            // Delete the frame
            if num_bone_frame < 2 {
                return false;
            }
            frame_data -= size as u32;
            if self.sdf_insert_data(frame_data, NULL, -(size as i32)) {
                // Update number of joints for this base model
                num_bone_frame -= 1;
                self.mem.set_u16(start_data + 4, num_bone_frame);

                // Update bone frame pointers...
                frame_data = frame_data_start + frame as u32 * BONE_FRAME_ENTRY_SIZE;
                if self.sdf_insert_data(frame_data, NULL, -(BONE_FRAME_ENTRY_SIZE as i32)) {
                    while frame < num_bone_frame {
                        self.mem.set_u32(frame_data, self.mem.u32(frame_data) - size as u32);
                        frame_data += BONE_FRAME_ENTRY_SIZE;
                        frame += 1;
                    }

                    // Update every every base model pointer to account for
                    // scoochin' 'em forward with last insert...
                    base_model_data = base_model_data_start;
                    for _i in 0..num_detail_level as u16 {
                        for _j in 0..num_base_model as u16 {
                            self.mem.set_u32(base_model_data, self.mem.u32(base_model_data) - BONE_FRAME_ENTRY_SIZE);
                            base_model_data += 4;
                            self.mem.set_u32(base_model_data, self.mem.u32(base_model_data) - BONE_FRAME_ENTRY_SIZE);
                            base_model_data += 4;
                            self.mem.set_u32(base_model_data, self.mem.u32(base_model_data) - BONE_FRAME_ENTRY_SIZE);
                            base_model_data += 4;
                            self.mem.set_u32(base_model_data, self.mem.u32(base_model_data) - BONE_FRAME_ENTRY_SIZE);
                            base_model_data += 4;
                            self.mem.set_u32(base_model_data, self.mem.u32(base_model_data) - BONE_FRAME_ENTRY_SIZE);
                            base_model_data += 4;
                        }
                    }

                    // Update every bone frame pointer to account for
                    // scoochin' 'em forward with last insert...
                    frame_data = frame_data_start;
                    for _frame in 0..num_bone_frame {
                        self.mem.set_u32(frame_data, self.mem.u32(frame_data) - BONE_FRAME_ENTRY_SIZE);
                        frame_data += BONE_FRAME_ENTRY_SIZE;
                    }

                    return true;
                }
            }
        }
        false
    }

    /// If link_data is given, this function links one RDY (data) file to the animations
    /// of another RDY file (link_data).  If link_data is NULL, the function returns the
    /// name of the RDY file used for animation frames, or the string "NO LINK".
    /// In order to link, the two files must have the same number of base models.  The link
    /// file must have an equal or greater number of bones and joints for each base model.
    /// The joints and bones should also be in the same order, so the animation doesn't get
    /// all weird, but that isn't checked...  If setting linkage doesn't work, it returns
    /// NULL.  Non-NULL means that it worked...  If link_data is the same as data, the file
    /// should be unlinked, though an export is necessary to save the frames...
    pub fn render_get_set_external_linkage(&mut self, mut data: Ptr, mut link_data: Ptr) -> Ptr {
        // Read the header...
        let start_data = data;
        let mut flags = self.mem.u16(data);
        data += 2;
        let num_detail_level = self.mem[data];
        data += 1;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;
        let mut base_model_data_start = data;
        let frame_data_start = data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;

        if link_data != NULL {
            if link_data == start_data {
                // Just unflag it...
                flags &= 0xFFFF - DDD_EXTERNAL_BONE_FRAMES;
                self.mem.set_u16(start_data, flags);
            } else {
                // Read the link file's header...
                let link_data_start = link_data;
                link_data += 3;
                if num_base_model != self.mem[link_data] {
                    return NULL;
                }
                link_data += 1;
                let link_num_bone_frame = self.mem.u16(link_data);
                link_data += 2;
                link_data += 256;
                link_data += MAX_DDD_SHADOW_TEXTURE;
                let link_base_model_data_start = link_data;
                let link_frame_data_start = link_data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX;

                // Trying to set linkage...  Check to make sure it won't explode everything...
                for i in 0..num_base_model as u16 {
                    // Read in number of bones and joints
                    let mut base_model_data = start_data + self.mem.u32(base_model_data_start + i as u32 * 5 * 4);
                    let num_joint = self.mem.u16(base_model_data + 4);
                    let num_bone = self.mem.u16(base_model_data + 6);
                    base_model_data = link_data_start + self.mem.u32(link_base_model_data_start + i as u32 * 5 * 4);
                    let link_num_joint = self.mem.u16(base_model_data + 4);
                    let link_num_bone = self.mem.u16(base_model_data + 6);
                    if num_bone > link_num_bone {
                        return NULL;
                    }
                    if num_joint > link_num_joint {
                        return NULL;
                    }
                }

                // Okay, it shouldn't blow up...  Set the flag...
                flags |= DDD_EXTERNAL_BONE_FRAMES;
                self.mem.set_u16(start_data, flags);

                // Copy the frame pointer block from the linked file...  Destroy old frame pointers...
                self.sdf_insert_data(frame_data_start, NULL, -(num_bone_frame as i32 * BONE_FRAME_ENTRY_SIZE as i32));
                self.sdf_insert_data(
                    frame_data_start,
                    link_frame_data_start,
                    link_num_bone_frame as i32 * BONE_FRAME_ENTRY_SIZE as i32,
                );

                // Write the number of frames
                self.mem.set_u16(start_data + 4, link_num_bone_frame);

                // Push back/forward the base model pointers to make up for adding/deleting frames
                let mut push_back = link_num_bone_frame as i32;
                push_back -= num_bone_frame as i32;
                push_back *= BONE_FRAME_ENTRY_SIZE as i32;
                for _i in 0..num_detail_level as u16 {
                    for _j in 0..num_base_model as u16 {
                        for _k in 0..5u16 {
                            self.mem
                                .set_u32(base_model_data_start, self.mem.u32(base_model_data_start) + push_back as u32);
                            base_model_data_start += 4;
                        }
                    }
                }
            }
            // Return non-NULL to show that it worked...
            1
        } else {
            // Trying to see if it's linked or not...  Check the flag...
            if flags & DDD_EXTERNAL_BONE_FRAMES == 0 {
                return NO_LINK;
            }
            if num_bone_frame == 0 {
                return NO_LINK;
            }

            // Looks like it is linked, search through all files to find the filename...
            let first_frame_data = self.mem.u32(frame_data_start);
            for i in 0..self.datafile.sdf_num_files as u16 {
                let index = self.datafile.sdf_index + ((i as u32) << 4);

                // Only check RDY files...
                let file_type = self.mem[index + 4] & 15;
                if file_type == SDF_FILE_IS_RDY {
                    // See if the first frame is in the current file's data block...
                    let file_start = self.sdf_index_get_data(index);
                    let file_size = self.sdf_read_unsigned_int(index + 4) & 0x00FFFFFF;
                    if first_frame_data >= file_start && first_frame_data < file_start + file_size {
                        // Found a match...
                        self.sdf_get_filename(i as i32, LINKAGE_FILENAME);
                        return LINKAGE_FILENAME;
                    }
                }
            }

            // Didn't find a match...
            NO_LINK
        }
    }

    /// This function centers the joints of a model on the given axis...
    pub fn render_center_frame(&mut self, mut data: Ptr, frame: u16, mut axis: u8) {
        let data_start = data;

        let start_data = data;
        data += 3;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        data += base_model as u32 * 20;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        base_model_data += 4;
        let num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let num_bone = self.mem.u16(base_model_data);
        frame_data += 11;

        // Find the min and max on the given axis...
        frame_data += num_bone as u32 * 24; // Skip bones...
        let mut joint_data = frame_data;
        let joint_data_start = joint_data;
        let mut min: f32 = 10000.0;
        let mut max: f32 = -10000.0;
        for _i in 0..num_joint {
            if self.mem.f32(joint_data + axis as u32 * 4) < min {
                min = self.mem.f32(joint_data + axis as u32 * 4);
            }
            if self.mem.f32(joint_data + axis as u32 * 4) > max {
                max = self.mem.f32(joint_data + axis as u32 * 4);
            }
            joint_data += 12;
        }

        // Scooch the joints around...
        joint_data = joint_data_start;
        let mut offset = (max - min) * 0.5 - max;

        if axis == Z as u8 {
            offset = -0.25;
        }
        if axis == 3 {
            offset = 0.25;
            axis = Z as u8;
        }

        for _i in 0..num_joint {
            self.mem.set_f32(joint_data + axis as u32 * 4, self.mem.f32(joint_data + axis as u32 * 4) + offset);
            joint_data += 12;
        }

        // Fix the model for bone length and stuff...
        if !self.input.key_down[SCANCODE_F] {
            self.render_fix_model_to_bone_length(start_data, frame, 9999);
        }
        self.render_generate_bone_normals(start_data, frame);
    }

    /// This function copies the marked frame to the given one...
    pub fn render_copy_frame(&mut self, mut data: Ptr, frame: u16) {
        let data_start = data;

        let start_data = data;
        data += 3;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        let last_frame = self.render.render_marked_frame;
        if frame >= num_bone_frame {
            return;
        }
        if last_frame >= num_bone_frame {
            return;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut last_frame_data = self
            .mem
            .u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + last_frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        if self.mem[last_frame_data + 2] != base_model {
            last_frame_data = frame_data;
        }
        if last_frame_data == frame_data {
            return; // Copying to same frame...
        }
        data += base_model as u32 * 20;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        base_model_data += 4;
        let mut num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let num_bone = self.mem.u16(base_model_data);
        frame_data += 11;
        last_frame_data += 11;

        // Do the joint/bone copy...
        num_joint = num_joint * 3 + num_bone * 6;
        for _i in 0..num_joint {
            self.mem.set_f32(frame_data, self.mem.f32(last_frame_data));
            frame_data += 4;
            last_frame_data += 4;
        }

        // Do the shadow copy...
        for _i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
            if self.mem[last_frame_data] != 0 && self.mem[frame_data] != 0 {
                // All are turned on...  Do a copy...
                self.mem[frame_data] = self.mem[last_frame_data];
                frame_data += 1;
                last_frame_data += 1;
                for _j in 0..8u16 {
                    self.mem.set_f32(frame_data, self.mem.f32(last_frame_data));
                    frame_data += 4;
                    last_frame_data += 4;
                }
            } else {
                // At least one is off...  Skip 'em...
                if self.mem[frame_data] == 0 {
                    frame_data += 1;
                } else {
                    frame_data += 33;
                }
                if self.mem[last_frame_data] == 0 {
                    last_frame_data += 1;
                } else {
                    last_frame_data += 33;
                }
            }
        }

        // Fix the model for bone length and stuff...
        self.render_fix_model_to_bone_length(start_data, frame, 9999);
        self.render_generate_bone_normals(start_data, frame);
    }

    /// This function takes the given shadow layer for the given frame and applies it
    /// across all frames of the RDY file...  Rotates and scales the shadow layer to
    /// represent the selected vertices...
    pub fn render_auto_shadow(&mut self, mut data: Ptr, mut frame: u16, shadow: u8) {
        let stack = self.mem.enter();
        let vector_xyz = self.mem.alloca(12); // [f32; 3]
        let data_start = data;

        // Error check...
        if shadow > MAX_DDD_SHADOW_TEXTURE as u8 || self.render.select_num < 1 {
            self.mem.leave(stack);
            return;
        }

        // Read the model's header block...
        data += 2;
        data += 1;
        let detail_level: u8 = 0;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            frame = 0;
        }
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;
        let block_start = data;
        let mut original_centrid_xy: [f32; 2] = [0.0; 2];

        // Find the centrid (xy) for the selected vertices...
        original_centrid_xy[X] = 0.0;
        original_centrid_xy[Y] = 0.0;
        for vertex in 0..self.render.select_num {
            original_centrid_xy[X] += self.mem.f32(self.mem.u32(SELECT_DATA + vertex as u32 * 4));
            original_centrid_xy[Y] += self.mem.f32(self.mem.u32(SELECT_DATA + vertex as u32 * 4) + 4);
        }
        original_centrid_xy[X] /= self.render.select_num as f32;
        original_centrid_xy[Y] /= self.render.select_num as f32;
        log!("INFO:   Original centrid at {:.6}, {:.6}", original_centrid_xy[X], original_centrid_xy[Y]);

        // Find the average distance (xy) from the centrid to each selected vertex...
        // Find the angle (topview) from the centrid to each selected vertex too...
        let mut original_centrid_distance: f32 = 0.0;
        self.mem.set_f32(vector_xyz + 8, 0.0);
        for vertex in 0..self.render.select_num {
            self.mem.set_f32(
                vector_xyz,
                self.mem.f32(self.mem.u32(SELECT_DATA + vertex as u32 * 4)) - original_centrid_xy[X],
            );
            self.mem.set_f32(
                vector_xyz + 4,
                self.mem.f32(self.mem.u32(SELECT_DATA + vertex as u32 * 4) + 4) - original_centrid_xy[Y],
            );
            original_centrid_distance += self.vector_length(vector_xyz);
            self.render.original_vertex_angle[vertex as usize] =
                (f64::atan2(self.mem.f32(vector_xyz + 4) as f64, self.mem.f32(vector_xyz) as f64) * 65536.0
                    / (2.0 * PI as f64)) as i32 as i16 as u16;
        }
        original_centrid_distance /= self.render.select_num as f32;
        log!("INFO:   Original (frame {}) centrid distance is {:.6}", frame, original_centrid_distance);

        // Find the original base model
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let original_base_model = self.mem[frame_data + 2];

        // Find and remember the shadow data for the original frame...
        data = data + original_base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        let mut num_joint = self.mem.u16(base_model_data + 4);
        let mut num_bone = self.mem.u16(base_model_data + 6);
        frame_data = frame_data + 24 * num_bone as u32 + 12 * num_joint as u32 + 11;
        let mut alpha: u8;
        // Skip through to the selected shadow layer...
        for _j in 0..shadow as u16 {
            alpha = self.mem[frame_data];
            frame_data += 1;
            if alpha > 0 {
                frame_data += 32;
            }
        }
        alpha = self.mem[frame_data];
        frame_data += 1;
        let mut original_corner_xy: [[f32; 2]; 4] = [[0.0; 2]; 4];
        if alpha != 0 {
            // Remember the shadow coordinates for the original frame...
            for j in 0..4u16 {
                original_corner_xy[j as usize][X] = self.mem.f32(frame_data);
                frame_data += 4;
                original_corner_xy[j as usize][Y] = self.mem.f32(frame_data);
                frame_data += 4;
                original_corner_xy[j as usize][X] -= original_centrid_xy[X];
                original_corner_xy[j as usize][Y] -= original_centrid_xy[Y];
            }
        } else {
            // Shadow layer isn't active...  That's not gonna work...
            self.mem.leave(stack);
            return;
        }
        let mut current_centrid_xy: [f32; 2] = [0.0; 2];
        let mut scale: f32;

        // Read through each frame of the model...
        for i in 0..num_bone_frame {
            // Go to the current base model
            data = block_start;
            frame_data =
                self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + i as u32 * BONE_FRAME_ENTRY_SIZE);
            let base_model = self.mem[frame_data + 2];
            if self.mem[frame_data] > 0 && i != frame && base_model == original_base_model {
                // Generate the vertex coordinates for this frame...
                data = data + base_model as u32 * 20 + num_base_model as u32 * 20 * detail_level as u32;
                base_model_data = self.rdy_read_ptr(data, data_start);
                data += 16;
                let bone_data = self.rdy_read_ptr(data, data_start);
                num_joint = self.mem.u16(base_model_data + 4);
                num_bone = self.mem.u16(base_model_data + 6);
                frame_data += 11;
                self.render_bone_frame(base_model_data, bone_data, frame_data);

                // Find the centrid of the selected vertices (should now be in different locations from before)
                current_centrid_xy[X] = 0.0;
                current_centrid_xy[Y] = 0.0;
                for vertex in 0..self.render.select_num {
                    current_centrid_xy[X] += self.mem.f32(self.mem.u32(SELECT_DATA + vertex as u32 * 4));
                    current_centrid_xy[Y] += self.mem.f32(self.mem.u32(SELECT_DATA + vertex as u32 * 4) + 4);
                }
                current_centrid_xy[X] /= self.render.select_num as f32;
                current_centrid_xy[Y] /= self.render.select_num as f32;
                log!(
                    "INFO:   Current (frame {}) centrid at {:.6}, {:.6}",
                    i,
                    current_centrid_xy[X],
                    current_centrid_xy[Y]
                );

                // Find the new average distance from the centrid for each of the selected vertices...
                // Find the average difference in angle for each of the selected vertices too (as compared to the original)...
                let mut current_centrid_distance: f32 = 0.0;
                self.mem.set_f32(vector_xyz + 8, 0.0);
                let mut average_vertex_angle_change: i32 = 0;
                for vertex in 0..self.render.select_num {
                    self.mem.set_f32(
                        vector_xyz,
                        self.mem.f32(self.mem.u32(SELECT_DATA + vertex as u32 * 4)) - current_centrid_xy[X],
                    );
                    self.mem.set_f32(
                        vector_xyz + 4,
                        self.mem.f32(self.mem.u32(SELECT_DATA + vertex as u32 * 4) + 4) - current_centrid_xy[Y],
                    );
                    current_centrid_distance += self.vector_length(vector_xyz);
                    let current_vertex_angle =
                        (f64::atan2(self.mem.f32(vector_xyz + 4) as f64, self.mem.f32(vector_xyz) as f64) * 65536.0
                            / (2.0 * PI as f64)) as i32 as i16 as u16;

                    let current_vertex_angle_change =
                        current_vertex_angle as i16 - self.render.original_vertex_angle[vertex as usize] as i16;
                    average_vertex_angle_change -= current_vertex_angle_change as i32;
                }
                current_centrid_distance /= self.render.select_num as f32;
                average_vertex_angle_change /= self.render.select_num as i32;
                log!("INFO:   Current centrid distance is {:.6}", current_centrid_distance);
                log!(
                    "INFO:   Average angle change is {:.6} degrees",
                    average_vertex_angle_change as f32 * 360.0 / 65536.0
                );

                // Jump ahead to the shadow data for this frame...
                frame_data = frame_data + 24 * num_bone as u32 + 12 * num_joint as u32;

                // Skip through to the selected shadow layer...
                for _j in 0..shadow as u16 {
                    alpha = self.mem[frame_data];
                    frame_data += 1;
                    if alpha > 0 {
                        frame_data += 32;
                    }
                }
                alpha = self.mem[frame_data];
                frame_data += 1;
                if alpha != 0 {
                    // Apply the original shadow coordinates to the new frame, based on centrid
                    // location, average angle difference, and average distance difference....
                    // Note: Shadow must be turned on in frame for autoshadow to work...
                    let angle = average_vertex_angle_change as f32 * 2.0 * PI / 65536.0;
                    let sine = sin(angle);
                    let cosine = cos(angle);
                    if original_centrid_distance < 0.000001 {
                        scale = 1.0;
                    } else {
                        scale = current_centrid_distance / original_centrid_distance;
                    }

                    for j in 0..4u16 {
                        if j == self.render.global_autoshadow_vertex as u16 || self.render.global_autoshadow_vertex > 3
                        {
                            self.mem.set_f32(
                                vector_xyz,
                                sine * original_corner_xy[j as usize][Y] + cosine * original_corner_xy[j as usize][X],
                            );
                            self.mem.set_f32(
                                vector_xyz + 4,
                                -sine * original_corner_xy[j as usize][X] + cosine * original_corner_xy[j as usize][Y],
                            );
                            self.mem.set_f32(vector_xyz, self.mem.f32(vector_xyz) * scale);
                            self.mem.set_f32(vector_xyz + 4, self.mem.f32(vector_xyz + 4) * scale);
                            self.mem.set_f32(vector_xyz, self.mem.f32(vector_xyz) + current_centrid_xy[X]);
                            self.mem.set_f32(vector_xyz + 4, self.mem.f32(vector_xyz + 4) + current_centrid_xy[Y]);

                            self.mem.set_f32(frame_data, self.mem.f32(vector_xyz));
                            frame_data += 4;
                            self.mem.set_f32(frame_data, self.mem.f32(vector_xyz + 4));
                            frame_data += 4;
                        } else {
                            frame_data += 8;
                        }
                    }
                }
            }
        }
        self.mem.leave(stack);
    }

    /// This function averages the joint positions of the current frame with those of the
    /// next and last frames, provided that all of those frames use the same base model.
    /// Also interpolates shadow vertex coordinates...
    pub fn render_interpolate(&mut self, mut data: Ptr, frame: u16) {
        let data_start = data;

        let start_data = data;
        data += 3;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return;
        }
        let mut next_frame = frame + 1;
        if next_frame >= num_bone_frame {
            next_frame = frame;
        }
        let mut last_frame = frame;
        last_frame = last_frame.saturating_sub(1);
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut next_frame_data = self
            .mem
            .u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + next_frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut last_frame_data = self
            .mem
            .u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + last_frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        if self.mem[next_frame_data + 2] != base_model {
            next_frame_data = frame_data;
        }
        if self.mem[last_frame_data + 2] != base_model {
            last_frame_data = frame_data;
        }
        if self.mem[next_frame_data] != self.mem[frame_data] {
            next_frame_data = frame_data;
        }
        if self.mem[last_frame_data] != self.mem[frame_data] {
            last_frame_data = frame_data;
        }
        if next_frame_data == frame_data {
            // Find first frame of this action...
            next_frame = frame;
            let mut looking = true;
            while looking {
                if next_frame > 0 {
                    next_frame -= 1;
                    next_frame_data = self.mem.u32(
                        data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX
                            + next_frame as u32 * BONE_FRAME_ENTRY_SIZE,
                    );
                    if self.mem[next_frame_data + 2] != base_model {
                        looking = false;
                    }
                    if self.mem[next_frame_data] != self.mem[frame_data] {
                        looking = false;
                    }
                    if !looking {
                        next_frame += 1;
                        next_frame_data = self.mem.u32(
                            data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX
                                + next_frame as u32 * BONE_FRAME_ENTRY_SIZE,
                        );
                    }
                } else {
                    looking = false;
                    next_frame = frame;
                    next_frame_data = frame_data;
                }
            }
        }
        if last_frame_data == frame_data {
            // Find the final frame of this action...
            last_frame = frame;
            let mut looking = true;
            while looking {
                if (last_frame as i32) < num_bone_frame as i32 - 1 {
                    last_frame += 1;
                    last_frame_data = self.mem.u32(
                        data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX
                            + last_frame as u32 * BONE_FRAME_ENTRY_SIZE,
                    );
                    if self.mem[last_frame_data + 2] != base_model {
                        looking = false;
                    }
                    if self.mem[last_frame_data] != self.mem[frame_data] {
                        looking = false;
                    }
                    if !looking {
                        last_frame -= 1;
                        last_frame_data = self.mem.u32(
                            data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX
                                + last_frame as u32 * BONE_FRAME_ENTRY_SIZE,
                        );
                    }
                } else {
                    looking = false;
                    last_frame = frame;
                    last_frame_data = frame_data;
                }
            }
        }

        if next_frame_data == last_frame_data {
            return;
        }
        data += base_model as u32 * 20;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        base_model_data += 4;
        let mut num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let mut num_bone = self.mem.u16(base_model_data);
        frame_data += 11;
        next_frame_data += 11;
        last_frame_data += 11;

        // Interpolate bone normals
        num_bone *= 6;
        for _i in 0..num_bone {
            self.mem.set_f32(
                frame_data,
                (self.mem.f32(frame_data)
                    + self.mem.f32(frame_data)
                    + self.mem.f32(next_frame_data)
                    + self.mem.f32(last_frame_data))
                    * 0.25,
            );
            frame_data += 4;
            next_frame_data += 4;
            last_frame_data += 4;
        }

        // Interpolate joint positions
        num_joint *= 3;
        for _i in 0..num_joint {
            self.mem.set_f32(
                frame_data,
                (self.mem.f32(frame_data)
                    + self.mem.f32(frame_data)
                    + self.mem.f32(next_frame_data)
                    + self.mem.f32(last_frame_data))
                    * 0.25,
            );
            frame_data += 4;
            next_frame_data += 4;
            last_frame_data += 4;
        }

        // Do the shadow interpolations...
        for _i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
            if self.mem[next_frame_data] != 0 && self.mem[last_frame_data] != 0 && self.mem[frame_data] != 0 {
                // All are turned on...  Do an interpolation...
                let mut j = self.mem[frame_data] as u16;
                j += self.mem[frame_data] as u16;
                j += self.mem[next_frame_data] as u16;
                j += self.mem[last_frame_data] as u16;
                self.mem[frame_data] = (j >> 2) as u8;
                frame_data += 1;
                next_frame_data += 1;
                last_frame_data += 1;
                for _j in 0..8u16 {
                    self.mem.set_f32(
                        frame_data,
                        (self.mem.f32(frame_data)
                            + self.mem.f32(frame_data)
                            + self.mem.f32(next_frame_data)
                            + self.mem.f32(last_frame_data))
                            * 0.25,
                    );
                    frame_data += 4;
                    next_frame_data += 4;
                    last_frame_data += 4;
                }
            } else {
                // At least one is off...  Skip 'em...
                if self.mem[frame_data] == 0 {
                    frame_data += 1;
                } else {
                    frame_data += 33;
                }
                if self.mem[next_frame_data] == 0 {
                    next_frame_data += 1;
                } else {
                    next_frame_data += 33;
                }
                if self.mem[last_frame_data] == 0 {
                    last_frame_data += 1;
                } else {
                    last_frame_data += 33;
                }
            }
        }

        // Fix the model for bone length and stuff...
        if !self.input.key_down[SCANCODE_F] {
            self.render_fix_model_to_bone_length(start_data, frame, 9999);
        }
        self.render_generate_bone_normals(start_data, frame);
    }

    /// This function resets the shadow vertex coordinates of the given frame to those
    /// of the last frame...
    pub fn render_shadow_reset(&mut self, mut data: Ptr, frame: u16) {
        let data_start = data;

        data += 3;
        let num_base_model = self.mem[data];
        data += 1;
        let num_bone_frame = self.mem.u16(data);
        data += 2;
        if frame >= num_bone_frame {
            return;
        }
        let mut last_frame = frame;
        last_frame = last_frame.saturating_sub(1);
        data += 256;
        data += MAX_DDD_SHADOW_TEXTURE;

        // Go to the current base model
        let mut frame_data =
            self.mem.u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let mut last_frame_data = self
            .mem
            .u32(data + num_base_model as u32 * 20 * DETAIL_LEVEL_MAX + last_frame as u32 * BONE_FRAME_ENTRY_SIZE);
        let base_model = self.mem[frame_data + 2];
        if self.mem[last_frame_data + 2] != base_model {
            return;
        }
        data += base_model as u32 * 20;
        let mut base_model_data = self.rdy_read_ptr(data, data_start);
        base_model_data += 4;
        let mut num_joint = self.mem.u16(base_model_data);
        base_model_data += 2;
        let num_bone = self.mem.u16(base_model_data);
        frame_data += 11;
        last_frame_data += 11;

        // Skip the joint positions...
        num_joint = num_joint * 3 + num_bone * 6;
        frame_data += num_joint as u32 * 4;
        last_frame_data += num_joint as u32 * 4;

        // Do the shadow copy...
        for _i in 0..MAX_DDD_SHADOW_TEXTURE as u16 {
            if self.mem[last_frame_data] != 0 && self.mem[frame_data] != 0 {
                // All are turned on...  Do an interpolation...
                self.mem[frame_data] = self.mem[last_frame_data];
                frame_data += 1;
                last_frame_data += 1;
                for _j in 0..8u16 {
                    self.mem.set_f32(frame_data, self.mem.f32(last_frame_data));
                    frame_data += 4;
                    last_frame_data += 4;
                }
            } else {
                // At least one is off...  Skip 'em...
                if self.mem[frame_data] == 0 {
                    frame_data += 1;
                } else {
                    frame_data += 33;
                }
                if self.mem[last_frame_data] == 0 {
                    last_frame_data += 1;
                } else {
                    last_frame_data += 33;
                }
            }
        }
    }
}
