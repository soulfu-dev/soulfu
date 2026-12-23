// datafile.h - what other files use from datafile.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_DATAFILE_H
#define SOULFU_DATAFILE_H

#define SDF_ALL            255  // For decompressing all files...
#define SDF_FLAG_WAS_UPDATED 128  // Upper 4 bits...
#define SDF_FLAG_NO_UPDATE  64  // Upper 4 bits...
  #define SDF_FILE_IS_UNUSED 0  // Lower 4 bits...  File was deleted (don't save index to disk)
  #define SDF_FILE_IS_TXT    1  // Lower 4 bits...  File is a text or random naming file
  #define SDF_FILE_IS_RGB    4  // Lower 4 bits...  File is a decompressed texture (don't save)
  #define SDF_FILE_IS_RAW    5  // Lower 4 bits...  File is a decompressed sound (don't save)
  #define SDF_FILE_IS_SRF    6  // Lower 4 bits...  File is a Supercool Room Format File
  #define SDF_FILE_IS_MUS    7  // Lower 4 bits...  File is a Music file (my format)
  #define SDF_FILE_IS_DAT    8  // Lower 4 bits...  File is a Data file (raw data)
  #define SDF_FILE_IS_SRC    9  // Lower 4 bits...  File is a script source file
  #define SDF_FILE_IS_RUN   10  // Lower 4 bits...  File is a compiled script file
  #define SDF_FILE_IS_DDD   13  // Lower 4 bits...  File is a 3D model file
  #define SDF_FILE_IS_RDY   14  // Lower 4 bits...  File is a 3D model file, ready for use
extern int sdf_extra_files;
extern int sdf_can_save;
extern unsigned int sdf_hash;  // FNV-1a of datafile.sdf as loaded; network games check it
#define TEXT_SIZE 131072
extern int sdf_dev_size[16];
float sdf_read_float(unsigned char* location);
unsigned int sdf_read_unsigned_int(unsigned char* location);
void sdf_write_unsigned_int(unsigned char* location, unsigned int value);
unsigned short sdf_read_unsigned_short(unsigned char* location);
void sdf_write_unsigned_short(unsigned char* location, unsigned short value);
void sdf_flag_clear(unsigned char flag);
unsigned char* sdf_find_index(char* filename);
unsigned char* sdf_find_filetype(char* filename, char filetype);
signed char sdf_delete_file(char* filename);
unsigned char * sdf_get_new_index();
signed char sdf_new_file(char* filename);
void sdf_decode(unsigned char mask, unsigned char draw_loadin);
#ifdef DEVTOOL
signed char sdf_insert_data(unsigned char* file_pos, unsigned char* data_to_add, int bytes_to_add);
#endif
void sdf_flag_set(unsigned char *filename, unsigned char flag);
void sdf_reorganize_index(void);

#endif
