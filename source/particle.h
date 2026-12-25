// particle.h - what other files use from particle.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_PARTICLE_H
#define SOULFU_PARTICLE_H

void particle_draw_below_water();
void particle_draw_above_water();
unsigned char particle_update_stuck(unsigned short particle);
void particle_update_all();

#endif
