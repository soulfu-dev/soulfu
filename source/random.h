// random.h - what other files use from random.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_RANDOM_H
#define SOULFU_RANDOM_H

extern unsigned short next_random;
extern unsigned short and_random;
signed char random_setup(int seed);
#define random_number  (random_table[next_random&and_random]);  { next_random++; }
unsigned short random_dice(unsigned char number, unsigned short sides);
unsigned char* random_name(unsigned char* filedata);

#endif
