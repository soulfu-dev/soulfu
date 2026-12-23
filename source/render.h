// render.h - what other files use from render.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_RENDER_H
#define SOULFU_RENDER_H

#ifdef DEVTOOL
extern unsigned char global_billboard_active;
#endif
#define MOVE_MODE_MOVE      0
#define MOVE_MODE_SCALE     1
#define MOVE_MODE_ROTATE    2
#define MOVE_MODE_BRIDGE_PLOP 3
#define BORDER_DRAG         1
#define BORDER_SELECT       2
#define BORDER_POINT_PICK   3
#define BORDER_CROSS_HAIRS  4
#define BORDER_MOVE         5
#define BORDER_SPECIAL_SELECT_ALL  20
#define BORDER_SPECIAL_SELECT_INVERT  21
#define BORDER_SPECIAL_SELECT_CONNECTED  22
#define MAX_VERTEX 16384
#ifdef DEVTOOL
extern unsigned char do_anchor_swap;
#endif
#ifdef DEVTOOL
extern unsigned char triangle_lines;
#endif
void render_crunch_rdy(unsigned char* data);
void render_crunch_all(unsigned char mask);
#ifdef DEVTOOL
#define MAX_SELECT 8192
extern unsigned short select_num;
extern unsigned short select_list[MAX_SELECT];
extern float select_xyz[MAX_SELECT][3];
extern float* select_data[MAX_SELECT];
#define select_clear() { select_num = 0; }
void select_add(unsigned short item, float* item_xyz);
unsigned char select_inlist(unsigned short item);
void select_remove(unsigned short item);
void hide_vertices(unsigned char* data, unsigned short frame, unsigned char do_hide);
void render_rotate_bones(unsigned char* data, unsigned short frame, signed char rotation, unsigned char undo_rotation);
extern unsigned char selection_box_on;
extern unsigned char selection_close_type;
extern float selection_box_tl[2];
extern float selection_box_br[2];
extern float selection_box_min[2];
extern float selection_box_max[2];
extern float select_center_xyz[3];
extern float select_offset_xyz[3];
extern unsigned char select_move_on;
extern unsigned char select_pick_on;
extern unsigned char selection_view;
extern unsigned char rotation_view;
extern unsigned char selection_move;
void render_box();
void render_get_point_xy(float x, float y, float z, float* x_spot, float* y_spot);
void render_get_point_xyd(float x, float y, float z, float* x_spot, float* y_spot, float* d_spot);
extern float script_window_w;
extern float script_window_h;
#endif
void render_bone_frame(unsigned char* base_model_data, unsigned char* bone_data, unsigned char* current_frame_data);
#ifdef DEVTOOL
void render_generate_bone_normals(unsigned char* data, unsigned short frame);
#endif
#ifdef DEVTOOL
void remove_all_tex_vertex(unsigned char* data, unsigned short frame);
void render_joint_size(unsigned char* data, unsigned short frame, unsigned short joint, unsigned char size);
void render_solid_box(unsigned char* color, float tlx, float tly, float tlz, float brx, float bry, float brz);
void render_gnomify_working_direction(unsigned char* data, unsigned short frame, unsigned short joint_one, unsigned short joint_two);
void render_gnomify_affect_joint(unsigned char* data, unsigned short frame, unsigned short joint, unsigned char percent);
void render_joint_from_vertex_location(unsigned char* data, unsigned short frame);
#endif
extern unsigned char global_rdy_detail_level;
extern unsigned short global_num_bone;
extern unsigned char* global_bone_data;
void render_shadow_setup(void);
void render_rdy_character_shadow(unsigned char* data, unsigned char* character_data, unsigned char main_alpha, float scale, float z);
#ifdef DEVTOOL
unsigned char render_insert_triangle(unsigned char* data, unsigned short frame, unsigned short insert_mode, unsigned char texture);
unsigned char render_insert_vertex(unsigned char* data, unsigned short frame, float* vertex_xyz, unsigned short vertex_to_remove, unsigned short vertex_replacement);
void render_copy_selected(unsigned char* data, unsigned short frame);
void render_paste_selected(unsigned char* data, unsigned short frame, unsigned char start_texture);
#endif
void render_fill_temp_character_bone_number(unsigned char* data);
unsigned char render_bone_id(unsigned char* data, unsigned short frame, unsigned short joint_one, unsigned short joint_two, unsigned char bone_id);
#ifdef DEVTOOL
unsigned char render_insert_bone(unsigned char* data, unsigned short frame, unsigned short joint_one, unsigned short joint_two, unsigned char insert_bone, unsigned char bone_id);
unsigned char render_insert_joint(unsigned char* data, unsigned short frame, float* joint_xyz, unsigned short joint_to_remove, unsigned char joint_size);
void scale_all_joints_and_vertices(unsigned char* data, float scale);
void break_anim_joints(unsigned char* data, unsigned short frame);
void rotate_selected_vertices(unsigned char* data, unsigned short frame);
void flip_selected_vertices(unsigned char* data, unsigned short frame, unsigned char axis);
unsigned char* get_start_of_triangles(unsigned char* data, unsigned short frame, unsigned char texture);
void weld_selected_vertices(unsigned char* data, unsigned short frame, unsigned char glue_instead);
void weld_selected_tex_vertices(unsigned char* data, unsigned short frame);
void scale_selected_tex_vertices(unsigned char* data, unsigned short frame, unsigned char axis, float scale);
void render_bounding_box();
void render_axis();
unsigned short render_change_frame_base_model(unsigned char* data, unsigned short frame, unsigned short new_base_model);
unsigned char render_insert_base_model(unsigned char* data, unsigned short frame, unsigned char insert_mode);
#endif
unsigned char* get_start_of_frame(unsigned char* data, unsigned short frame);
#ifdef DEVTOOL
unsigned char* get_frame_pointer(unsigned char* data, unsigned short frame);
#endif
unsigned short get_number_of_bones(unsigned char* data);
#ifdef DEVTOOL
unsigned char* get_start_of_frame_shadows(unsigned char* data, unsigned short frame);
unsigned char render_insert_frame(unsigned char* data, unsigned short frame, unsigned char insert_mode);
void render_center_frame(unsigned char* data, unsigned short frame, unsigned char axis);
extern unsigned short render_marked_frame;
void render_copy_frame(unsigned char* data, unsigned short frame);
extern unsigned char global_autoshadow_vertex;
void render_auto_shadow(unsigned char* data, unsigned short frame, unsigned char shadow);
void render_interpolate(unsigned char* data, unsigned short frame);
void render_shadow_reset(unsigned char* data, unsigned short frame);
#endif

#endif
