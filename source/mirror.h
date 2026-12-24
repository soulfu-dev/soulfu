// mirror.h - what other files use from mirror.c: showing the host's game on the clients of a
// network game
#ifndef SOULFU_MIRROR_H
#define SOULFU_MIRROR_H

#include "net.h"

#define MIRROR_WATER    0       // mirror_water_texture: which one
#define MIRROR_SHIMMER  1
#define MIRROR_SAND     2

// The game tells these what the host's clients need to know, network game or not (a client can
// join at any time)...
void mirror_room_loaded(unsigned char* srf_file, unsigned char* ddd_file, int map_room);
void mirror_room_texture(int texture, unsigned char* rgb_file);
void mirror_water_texture(int which, int frame, unsigned char* rgb_file);
void mirror_camera_turned(unsigned short turn);
void mirror_sound(unsigned char* sound_file, int volume, unsigned short pitch_skip, float* xyz);
void mirror_music(unsigned char* music_file, unsigned short start_time, unsigned char mode);

// Files by a number that is the same on every computer (0 if there's no such file)
unsigned int mirror_file_id(unsigned char* data);
unsigned int mirror_file_id_at(int address);                // From and to script addresses
unsigned char* mirror_file_find(unsigned int id, unsigned char type);
int mirror_file_address(unsigned int id, unsigned char type);

// The host's side (network.c calls these)
void mirror_host_client_joined(int client);
void mirror_host_client_confirmed(int client, unsigned int snapshot);
void mirror_host_update(NET* net);                          // Once per frame, sends what's due
unsigned short mirror_host_turn_since(unsigned char room);  // How far the camera turned if a client is still in that room

// A client's side
extern unsigned char mirror_active;                         // TRUE while we're showing the host's game instead of our own
extern unsigned char mirror_in_lobby;                       // TRUE while we only have windows from the host, no game yet
void mirror_client_enter_lobby(void);
void mirror_client_leave_lobby(void);
extern unsigned short mirror_player_character[MAX_LOCAL_PLAYER];    // Everyone's characters, as local_player_character on the host
void mirror_client_message(int type, const unsigned char* data, int length);
void mirror_client_frame(void);                             // Moves everything to where it should be drawn now
void mirror_client_leave(unsigned char open_menu);          // Back to our own (or to the main menu)
void mirror_client_forget(void);                            // After leaving the network game
void mirror_client_log_still(void);
void mirror_client_restart(void);                           // Lost the connection, but trying to get it back
unsigned int mirror_client_snapshot(void);                  // The newest snapshot we have
unsigned char mirror_client_room(void);

#endif
