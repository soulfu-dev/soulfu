// dcodeddd.h - what other files use from dcodeddd.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_DCODEDDD_H
#define SOULFU_DCODEDDD_H

void ddd_generate_model_action_list(unsigned char* data);
#define USED_PERMANENT 1
unsigned char* ddd_create_strip(unsigned char* helper_data, unsigned char* new_data, unsigned short main_triangle, unsigned short num_triangle);
void ddd_magic_update_thing(unsigned char mask);

#endif
