// common.h - what other files use from common.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_COMMON_H
#define SOULFU_COMMON_H

extern unsigned char* mainbuffer;
extern unsigned char* subbuffer;
extern unsigned char* thirdbuffer;
extern unsigned char* fourthbuffer;
extern unsigned char* roombuffer;
#define NUM_SINE_ENTRIES  4096
extern float sine_table[NUM_SINE_ENTRIES];
extern float cosine_table[NUM_SINE_ENTRIES];
void sine_table_setup();
extern unsigned int main_timer_length;
void main_timer_start();
extern float main_timer_fps;
void main_timer_end();
void make_uppercase(char *string);
signed char get_mainbuffer(void);
void cross_product(float* A_xyz, float* B_xyz, float* C_xyz);
#define dot_product(A, B) (A[X]*B[X] + A[Y]*B[Y] + A[Z]*B[Z])
float vector_length(float* A_xyz);

#endif
