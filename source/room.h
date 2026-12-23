// room.h - what other files use from room.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_ROOM_H
#define SOULFU_ROOM_H

extern unsigned short global_room_active_group;
#define ROOM_CEILING_BUMP_Z 18.0f
#define ROOM_HEIGHTMAP_Z  40.0f
#define ROOM_HEIGHTMAP_SCALE 0.00244140625f // ROOM_HEIGHTMAP_Z / 16384...  for the heightmap return function...
#define ROOM_HEIGHTMAP_SIZE 1024            // Heightmap is 2048x2048, 16 values per square foot
#define ROOM_HEIGHTMAP_PRECISION 4.0f       // Each foot of room is sampled this many times (square for a square foot)
#define ROOM_HEIGHTMAP_BIAS      0.125f     // Should be 0.5/precision...  Used to help out with rounding...
#define ROOM_PIT_HIGH_LEVEL -14.0f
#define ROOM_PIT_HURT_LEVEL -28.0f
#define ROOM_PIT_LOW_LEVEL -30.0f
#define ONE_OVER_512 0.001953125f
#define ONE_OVER_256 0.00390625f
#define MAX_ROOM_TEXTURE 32
#define WALL_TEXTURE_SCALE   0.050f   // Wall texture repeats every 20ft...
#ifdef DEVTOOL
#define MAX_ROOM_SELECT 8192
extern unsigned short room_select_num;
extern unsigned short room_select_list[MAX_ROOM_SELECT];
extern float room_select_xyz[MAX_ROOM_SELECT][3];
extern unsigned char* room_select_data[MAX_ROOM_SELECT];
extern unsigned short room_autotrim_select_count[3];
#define room_select_clear() { room_select_num = 0; }
void room_select_add(unsigned short item, unsigned char* item_xyz, unsigned char axes);
unsigned char room_select_inlist(unsigned short item);
#endif
#define room_heightmap_height(DATA, FX, FY)   ((*(((signed short*) (DATA + (*((unsigned int*) (DATA+SRF_HEIGHTMAP_OFFSET)))))+((((signed short) (((FY+ROOM_HEIGHTMAP_BIAS)*ROOM_HEIGHTMAP_PRECISION) + (ROOM_HEIGHTMAP_SIZE>>1))) & (ROOM_HEIGHTMAP_SIZE-1))*ROOM_HEIGHTMAP_SIZE)+(((signed short) (((FX+ROOM_HEIGHTMAP_BIAS)*ROOM_HEIGHTMAP_PRECISION) + (ROOM_HEIGHTMAP_SIZE>>1))) & (ROOM_HEIGHTMAP_SIZE-1))))*ROOM_HEIGHTMAP_SCALE)
#define room_draw_srf_vertex_helper(VERTEX)             \
{                                                       \
    temp_xyz[X] = (((signed short) sdf_read_unsigned_short(vertex_data+(VERTEX*6))) * ONE_OVER_256);  \
    temp_xyz[Y] = (((signed short) sdf_read_unsigned_short(vertex_data+(VERTEX*6)+2)) * ONE_OVER_256);  \
    temp_xyz[Z] = (((signed short) sdf_read_unsigned_short(vertex_data+(VERTEX*6)+4)) * ONE_OVER_256);  \
    vertex_xyz[X] = (cosine*temp_xyz[X]) - (sine*temp_xyz[Y]) + x; \
    vertex_xyz[Y] = (sine*temp_xyz[X]) + (cosine*temp_xyz[Y]) + y; \
    vertex_xyz[Z] = temp_xyz[Z] + z; \
}
void room_restock_monsters(unsigned char* srf_file, unsigned char* object_defeated_list, unsigned char difficulty, unsigned short seed, unsigned short object_group);
extern unsigned char room_spawn_objects;
unsigned char room_uncompress(unsigned char* srf_file, unsigned char* destination_buffer, unsigned char* ddd_wall_door_file, unsigned short rotation, unsigned char* door_wall_list, unsigned char* object_defeated_list, unsigned char difficulty, unsigned short seed, unsigned short object_group);
#ifdef DEVTOOL
void room_srf_clear_exterior(unsigned char* data, unsigned short vertex, unsigned char force_clear);
unsigned char room_srf_add_next_exterior_wall(unsigned char* data, unsigned short vertex);
unsigned char room_srf_exterior_wall_flags(unsigned char* data, unsigned short vertex_a, unsigned short vertex_b, unsigned char overwrite_flags, unsigned char new_flags);
unsigned char room_srf_delete_triangle(unsigned char* data, unsigned short vertex_a, unsigned short vertex_b, unsigned short vertex_c);
unsigned char room_srf_add_waypoint(unsigned char* data, float x, float y);
unsigned char room_srf_link_waypoint(unsigned char* data, unsigned char first, unsigned char second);
unsigned char room_srf_unlink_waypoint(unsigned char* data, unsigned char first, unsigned char second);
unsigned char room_srf_delete_waypoint(unsigned char* data, unsigned char waypoint);
unsigned char room_srf_delete_bridge(unsigned char* data, unsigned char bridge_to_delete);
void room_srf_minimap_build(unsigned char* data);
unsigned char room_srf_add_texture_triangle(unsigned char* data, unsigned char texture, unsigned short va, unsigned short vb, unsigned short vc, float* tvaxy, float* tvbxy, float* tvcxy);
unsigned char room_srf_textureflags(unsigned char* data, unsigned char texture, unsigned char set_flags, unsigned char new_flags);
void room_srf_autotexture(unsigned char* data);
extern float autotrim_length;
extern float autotrim_offset;
extern float autotrim_scaling;
void room_srf_autotrim(unsigned char* data);
unsigned char room_srf_add_vertex(unsigned char* data, float x, float y, float z, unsigned char select_add);
unsigned char room_srf_delete_vertex(unsigned char* data, unsigned short vertex);
void room_srf_weld_selected_vertices(unsigned char* data);
extern unsigned short global_room_active_object;
extern unsigned char* global_room_active_object_data;
void room_group_set(unsigned char* srf_file, unsigned short new_group_number);
void room_group_add(unsigned char* srf_file, unsigned char delete_instead);
void room_object_set(unsigned char* srf_file, unsigned short new_object_number);
void room_object_add(unsigned char* srf_file, unsigned char delete_instead);
void room_srf_hardplopper(unsigned char* srf_file, unsigned char width, unsigned char normalize, unsigned char type, unsigned char base_vertex_ledge, unsigned char randomize_ledge, unsigned char ledge_height);
void room_srf_copy(unsigned char* data);
void room_srf_paste(unsigned char* data);
#endif
unsigned char room_find_wall_center(unsigned char* data, unsigned short rotation, unsigned short wall, float* center_xyz, float* offset_xyz, float normal_add);
unsigned char room_find_best_wall(unsigned char* data, unsigned char allow_bottom_doors, unsigned short rotation, float* vector_xy, unsigned char* walls_to_not_use);
#ifdef DEVTOOL
extern unsigned int room_editor_texture[MAX_ROOM_TEXTURE];
#endif
void room_draw_srf(float x, float y, float z, unsigned char* data, unsigned char* color_rgb, unsigned short rotation, unsigned char mode);
void room_draw(unsigned char* data);
unsigned char room_findpath(unsigned char* data, float* from_xy, float* to_xy, float* write_xy, unsigned char* character_data);

#endif
