// winshare.h - what other files use from winshare.c: windows of players on other computers
#ifndef SOULFU_WINSHARE_H
#define SOULFU_WINSHARE_H

#include "net.h"

#define WINSHARE_INPUT_SIZE 15      // What a client adds to its input message
#define WINSHARE_CONFIG_SIZE 33     // What a client sends of its CONFIG.DAT

// Whose windows are whose
extern unsigned char main_window_player[MAX_WINDOW];    // The player slot a window belongs to, 255 for none
int  winshare_window_spawned(int window);               // Before its Spawn() runs: it belongs to whoever opens it...
void winshare_window_ready(int before);                 // ...and after it, with what that returned
void winshare_set_player(int player);                   // ...unless its script says otherwise
unsigned char winshare_has_window(int player, char* script);    // Does a player have a window with this script open?
unsigned char winshare_same_player(int window);         // Could the running script mean this window?

// The host's side
void winshare_frame_begin(void);                        // Around all of the windows' Refresh() scripts
void winshare_frame_end(void);
void winshare_window_begin(int window);                 // Around one of them
void winshare_window_end(void);
int  winshare_player(void);                             // The remote player whose window is running, or -1
int  winshare_enter_for_character(int character);       // If it's a remote player's, turns to that player.  Returns TRUE if it did,
void winshare_leave(void);                              // and this turns back
void winshare_everyone(unsigned char on);               // Clients see what's drawn now too
unsigned char winshare_play_sound(unsigned char* sound_file, int volume, int pan, unsigned short pitch_skip);  // TRUE if it's not for this computer
void winshare_sound_for_all(unsigned char* sound_file, int volume, int pan, unsigned short pitch_skip);
unsigned char winshare_message(unsigned char* speaker, unsigned char* text);    // TRUE if it's not for this computer
void winshare_fade(unsigned char type, unsigned char* color);
void winshare_client_joined(int client);
void winshare_input_arrived(int client, const unsigned char* data, unsigned char first);
void winshare_host_message(int client, int type, const unsigned char* data, int length);
void winshare_host_update(NET* net);

// A client's side
extern unsigned char winshare_targeting;                // Show the cursor for picking an enchantment's target
void winshare_write_input(unsigned char* data);
void winshare_client_update(NET* net);                  // Once per frame, sends keys
void winshare_client_connected(NET* net);
void winshare_client_message(int type, const unsigned char* data, int length);
void winshare_client_draw(void);
void winshare_client_forget(void);

// Drawing for the Window...() script functions: here, or on the computer of the window's player
void winshare_draw_border(float x, float y, int w, int h, float scale, int flags);
void winshare_draw_string(unsigned char* text, float x, float y, float scale, int color);
void winshare_draw_mini_list(unsigned char* options, float x, float y, int w, int h, float scale, int value);
void winshare_draw_highlight(float x, float y, float right, float bottom);
void winshare_draw_slider(float x, float y, int w, int h, float scale, int position);
void winshare_draw_image(float x, float y, float right, float bottom, unsigned char* rgb_file);
void winshare_draw_kanji(int kanji, float x, float y, float w, float h, unsigned char is_black);
void winshare_draw_input(unsigned char* text, float x, float y, int w, float scale, int cursor);
void winshare_draw_mega_image(float point[4][2], float texpoint[4][2], int color, int alpha, unsigned char* rgb_file);
void winshare_draw_book_page(unsigned char* page, float x, float y, int frame, float scale, int w, int h, unsigned char back, unsigned char number);
void winshare_draw_3d_start(float x, float y, float w, float h);
void winshare_draw_3d_end(void);
void winshare_draw_3d_position(int type, float x, float y, float z);
void winshare_draw_3d_model(unsigned char* block, int offset, int frame, int alpha, int mode);

// The 3D ones for this computer, in runsrc.c
void window3d_start(float x, float y, float w, float h);
void window3d_end(void);
void window3d_position(int type, float x, float y, float z);
void window3d_model(unsigned char* block, int offset, int frame, int alpha, int mode);

#endif
