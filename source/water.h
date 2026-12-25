// water.h - what other files use from water.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_WATER_H
#define SOULFU_WATER_H

#define MAX_WATER_FRAME 32
extern unsigned int texture_water[MAX_WATER_FRAME];
extern unsigned int texture_shimmer[MAX_WATER_FRAME];
extern unsigned int texture_sand;
void water_setup(void);
extern unsigned char water_layers_active;
void water_draw_room(unsigned char* data);
extern unsigned char drown_delay[256];

#endif
