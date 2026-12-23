// sound.h - what other files use from sound.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_SOUND_H
#define SOULFU_SOUND_H

#define LEFT 0
#define RIGHT 1
extern unsigned char sound_flip_pan;
extern unsigned char master_sfx_volume;
extern unsigned char master_music_volume;
#define MAX_CHANNEL 64                  // Maximum number of simultaneous sounds
extern unsigned char channel_new_volume[MAX_CHANNEL][2];
#define MUSIC_STOP 0
extern int music_tempo;
void play_sound(unsigned int start_delay, unsigned char* sound_file_start, unsigned char volume, unsigned char pan, unsigned short pitch_skip, unsigned char* loop_data);
void play_sound_at(unsigned char* sound_file_start, int volume, unsigned short pitch_skip, float* xyz);
void sound_reset_channels(void);
void sound_setup(void);
void fill_sound_buffer(void);
void fill_music(void);
void play_music(unsigned char* filedata, unsigned short start_time, unsigned char mode);

#endif
