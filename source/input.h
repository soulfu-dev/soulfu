// input.h - what other files use from input.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_INPUT_H
#define SOULFU_INPUT_H

#define MAX_KEY SDL_NUM_SCANCODES                       // The number of keys
extern unsigned char key_down[MAX_KEY];
extern unsigned char key_pressed[MAX_KEY];
extern unsigned char window_key_pressed[MAX_KEY];
extern unsigned char player_device_edge_pressed[MAX_LOCAL_PLAYER];
extern unsigned char player_device_edge_unpressed[MAX_LOCAL_PLAYER];
extern unsigned char key_buffer_read;
extern unsigned char key_buffer_write;
extern unsigned short last_key_pressed;
extern unsigned short last_btn_pressed;
#define MOUSE_TEXT_TIME 10                      // Number of ticks mouse text should show after taking off of character...
#define MAX_MOUSE_BUTTON 4
#define BUTTON0    0
extern char mouse_text[MAX_STRING_SIZE];
extern char mouse_text_timer;
extern float mouse_x;
extern float mouse_y;
extern float mouse_last_x;
extern float mouse_last_y;
extern float mouse_character_distance;
extern unsigned short mouse_idle_timer;
extern unsigned char mouse_alpha;
extern unsigned char mouse_down[MAX_MOUSE_BUTTON];
extern unsigned char mouse_pressed[MAX_MOUSE_BUTTON];
extern unsigned char mouse_unpressed[MAX_MOUSE_BUTTON];
extern unsigned char* mouse_last_object;
extern unsigned short mouse_last_item;
extern unsigned char* mouse_current_object;
extern unsigned short mouse_current_item;
extern unsigned char* last_input_object;
extern unsigned short last_input_item;
extern signed int last_input_cursor_pos;
extern unsigned char mouse_draw;
#define MAX_JOYSTICK 8
#define MAX_JOYSTICK_BUTTON 30
extern int num_joystick;
extern void* joystick_structure[MAX_JOYSTICK];
extern int joystick_instance_id_mapping[MAX_JOYSTICK];
extern unsigned char joystick_button_pressed[MAX_JOYSTICK][MAX_JOYSTICK_BUTTON];
extern unsigned char joystick_button_unpressed[MAX_JOYSTICK][MAX_JOYSTICK_BUTTON];
extern unsigned char joystick_button_down[MAX_JOYSTICK][MAX_JOYSTICK_BUTTON];
extern float joystick_position_xy[MAX_JOYSTICK][5];
#define input_quick_reset_key_buffer() { key_buffer_read = 0;  key_buffer_write = 0; }
#define MAX_KEY_BUFFER 256                      // Must be 256
extern unsigned char key_buffer[MAX_KEY_BUFFER];
extern unsigned char* mouse_last_click_object;
void input_update(void);
void input_update_mouse(void);
void input_setup(void);
unsigned char input_read_key_buffer(void);
void input_reset_window_key_pressed(void);
#ifndef X
#define X 0
#define Y 1
#endif
void input_read(void);
void input_camera_controls(void);

#endif
