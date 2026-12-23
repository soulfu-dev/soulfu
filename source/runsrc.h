// runsrc.h - what other files use from runsrc.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_RUNSRC_H
#define SOULFU_RUNSRC_H

extern unsigned short global_luck_timer;
extern int return_int;
void script_memory_setup(void);
extern int x, size, slot, file_index, str_length, number_of_particles;
extern unsigned char file[15], file_name[13], file_name2[9];
void call_enchantment_function();

#endif
