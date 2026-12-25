// map.h - what other files use from map.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_MAP_H
#define SOULFU_MAP_H

#define MAP_ROOM_FLAG_BOSS        16
#define MAP_ROOM_FLAG_OUTSIDE     4
#define MAX_MAP_ROOM 4000
extern unsigned short num_map_room;
extern unsigned char map_room_data[MAX_MAP_ROOM][40];
extern unsigned short map_current_room;
extern unsigned short map_last_town_room;
extern float map_room_door_pushback;
void map_clear();
extern unsigned char* map_add_srf_file;
extern float map_add_x;
extern float map_add_y;
extern unsigned short map_add_rotation;
extern unsigned char map_add_seed;
extern unsigned char map_add_twset;
extern unsigned char map_add_level;
extern unsigned char map_add_flags;
extern unsigned char map_add_difficulty;
extern unsigned char map_add_area;
extern unsigned short map_add_from_room;
extern unsigned char map_add_multi_connect;
unsigned char map_add_room(unsigned char* srf_file, float x, float y, unsigned short rotation, unsigned char seed, unsigned char twset, unsigned char level, unsigned char flags, unsigned char difficulty, unsigned char area, unsigned short from_room, unsigned char multi_connect);
void map_remove_room(void);
void map_automap_prime(float centerx, float centery, unsigned char level, float tolerance);
void map_automap_draw();

#endif
