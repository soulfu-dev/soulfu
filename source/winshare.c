//    SoulFu - 3D Rogue-like dungeon crawler
//    Copyright (C) 2007 Aaron Bishop
//
//    This program is free software: you can redistribute it and/or modify
//    it under the terms of the GNU General Public License as published by
//    the Free Software Foundation, either version 3 of the License, or
//    (at your option) any later version.
//
//    This program is distributed in the hope that it will be useful,
//    but WITHOUT ANY WARRANTY; without even the implied warranty of
//    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//    GNU General Public License for more details.
//
//    You should have received a copy of the GNU General Public License
//    along with this program.  If not, see <http://www.gnu.org/licenses/>.
//
//    web:   http://www.aaronbishopgames.com
//    email: aaron@aaronbishopgames.com

// <ZZ> This file lets players on other computers use their windows (inventory, shops, the
//      character creation...) in a network game (see network.c).
//
//      All of the scripts run on the host, those of a client's windows too: they change the
//      game, and only the host has it.  A window belongs to the player its script names with
//      SYS_WINDOWPLAYER, or else to whoever opened it.  If that player is on another computer,
//      the host runs the script with that player's mouse, keyboard, screen size and so on in
//      place of its own (winshare_enter and winshare_leave), and instead of being drawn,
//      everything the script draws is written to a list.  The client gets the list, draws it,
//      and sends back its mouse and keyboard.
//
//      List: see the DRAW_ commands below.  It's sent whole, but only if it changed (or after
//      a while, as it may get lost).

#include "soulfu.h"
#include "mirror.h"
#include "winshare.h"

#define LIST_SIZE           60000
#define SEND_TICKS          30      // Milliseconds between lists
#define RESEND_TICKS        250     // ...and if nothing changed
#define CONFIG_SEND_TICKS   500
#define LOBBY_TIMEOUT       1500    // A client without any windows for this long goes back to its menu
#define BUTTONS             3       // Mouse buttons a client sends: left, middle, right
#define NOWHERE             -1000.0f    // Mouse position over none of the windows

#define CONFIG_CHARACTER    112     // Where CONFIG.DAT has a player's last new character (32 bytes each)
#define CONFIG_MOUSE_SHOP   284     // ...and whether shops open the inventory (one byte, 32 apart)

#define FLAG_TYPING         1       // List flags: a text input has the keyboard
#define FLAG_KEYS           2       // A window wants all keys
#define FLAG_TARGETING      4       // Picking an enchantment's target

// Drawing commands.  Positions, sizes and scales are floats, the rest as commented
enum
{
    DRAW_END = 0,
    DRAW_BORDER,                    // x y scale, u8 w, u8 h, u16 flags
    DRAW_STRING,                    // x y scale, u32 color, text
    DRAW_MINI_LIST,                 // x y scale, u8 w, u8 h, u16 value, text
    DRAW_HIGHLIGHT,                 // x y right bottom
    DRAW_SLIDER,                    // x y scale, u8 w, u8 h, u8 position
    DRAW_IMAGE,                     // x y right bottom, u32 file
    DRAW_KANJI,                     // x y w h, u16 kanji, u8 black
    DRAW_INPUT,                     // x y scale, u8 w, u8 cursor, text
    DRAW_MEGA_IMAGE,                // 4 * (x y), 4 * (x y), u32 color, u16 alpha, u32 file
    DRAW_BOOK_PAGE,                 // x y scale, u8 frame, u8 w, u8 h, u8 back, u8 number, u8 has text, w*h bytes
    DRAW_3D_START,                  // x y w h
    DRAW_3D_END,
    DRAW_3D_POSITION,               // u8 type, x y z
    DRAW_3D_MODEL,                  // u16 offset, u16 frame, u8 alpha, u8 mode, 5 * u32 file, u32 color
};

typedef struct
{
    // The player's own version of the game's variables
    float mouse_x, mouse_y, mouse_last_x, mouse_last_y;
    unsigned char mouse_down[MAX_MOUSE_BUTTON], mouse_pressed[MAX_MOUSE_BUTTON], mouse_unpressed[MAX_MOUSE_BUTTON];
    unsigned char* mouse_last_object;
    unsigned char* mouse_current_object;
    unsigned char* mouse_last_click_object;
    unsigned short mouse_last_item, mouse_current_item;
    unsigned char* last_input_object;
    unsigned short last_input_item;
    int last_input_cursor_pos;
    char mouse_text[MAX_STRING_SIZE];
    char mouse_text_timer;
    unsigned short mouse_idle_timer;
    float mouse_character_distance;
    unsigned char mouse_draw;
    unsigned char input_active;
    unsigned short block_keyboard_timer;
    unsigned char key_buffer[256], key_buffer_read, key_buffer_write;
    unsigned char key_down[MAX_KEY], window_key_pressed[MAX_KEY];
    unsigned char enchant_active, enchant_target_item;
    unsigned short enchant_character, enchant_itemindex, enchant_target;
    float virtual_x;
    float window_scale;
    unsigned char config[WINSHARE_CONFIG_SIZE];

    // Its input as it arrived
    unsigned char presses[BUTTONS], releases[BUTTONS];      // The counters
    unsigned char pressed_wait[BUTTONS], pressed_ready[BUTTONS];    // Clicks wait a frame, for scripts to see the mouse there first
    unsigned char released[BUTTONS];
    unsigned short hover;                       // The character under the mouse

    // Its list
    unsigned char list[LIST_SIZE];
    int length;
    unsigned char overflow;
    unsigned char sent[LIST_SIZE];
    int sent_length;
    Uint32 sent_time;
    unsigned char sent_config[WINSHARE_CONFIG_SIZE];
    Uint32 sent_config_time;
} WINSHARE_PLAYER;

unsigned char main_window_player[MAX_WINDOW];
static WINSHARE_PLAYER* player_list[MAX_LOCAL_PLAYER];  // NULL if there never was a client with that number
static int current_player = -1;                 // Whose variables are in place, -1 for our own
static unsigned char hover_script = FALSE;      // Running a character's script for the mouse over it
static unsigned char for_everyone = FALSE;
static NET* host_net = NULL;                    // Set while there may be clients

static unsigned char is_remote(int player)
{
    return (player >= 0 && player < MAX_LOCAL_PLAYER && player_device_type[player] == PLAYER_DEVICE_REMOTE && player_list[player] != NULL);
}


//-----------------------------------------------------------------------------------------------
// Turning to a remote player and back
//-----------------------------------------------------------------------------------------------
static void swap_memory(void* a, void* b, size_t size)
{
    unsigned char* x = a;
    unsigned char* y = b;
    unsigned char c;
    while(size > 0)
    {
        c = *x;  *x++ = *y;  *y++ = c;
        size--;
    }
}

static unsigned char* config_data(void)
{
    unsigned char* index = sdf_find_filetype("CONFIG", SDF_FILE_IS_DAT);
    return index ? sdf_index_get_data(index) : NULL;
}

static void swap_player(int player)
{
    // <ZZ> Exchanges our variables with the player's...  Twice, and all is as before.
    WINSHARE_PLAYER* p = player_list[player];
    unsigned char* config;

    #define SWAP(OURS, THEIRS) \
        { _Static_assert(sizeof(OURS) == sizeof(p->THEIRS), "sizes differ");  swap_memory(&(OURS), &p->THEIRS, sizeof(OURS)); }
    SWAP(mouse_x, mouse_x)
    SWAP(mouse_y, mouse_y)
    SWAP(mouse_last_x, mouse_last_x)
    SWAP(mouse_last_y, mouse_last_y)
    SWAP(mouse_down, mouse_down)
    SWAP(mouse_pressed, mouse_pressed)
    SWAP(mouse_unpressed, mouse_unpressed)
    SWAP(mouse_last_object, mouse_last_object)
    SWAP(mouse_current_object, mouse_current_object)
    SWAP(mouse_last_click_object, mouse_last_click_object)
    SWAP(mouse_last_item, mouse_last_item)
    SWAP(mouse_current_item, mouse_current_item)
    SWAP(last_input_object, last_input_object)
    SWAP(last_input_item, last_input_item)
    SWAP(last_input_cursor_pos, last_input_cursor_pos)
    SWAP(mouse_text, mouse_text)
    SWAP(mouse_text_timer, mouse_text_timer)
    SWAP(mouse_character_distance, mouse_character_distance)
    SWAP(mouse_idle_timer, mouse_idle_timer)
    SWAP(mouse_draw, mouse_draw)
    SWAP(input_active, input_active)
    SWAP(global_block_keyboard_timer, block_keyboard_timer)
    SWAP(key_buffer, key_buffer)
    SWAP(key_buffer_read, key_buffer_read)
    SWAP(key_buffer_write, key_buffer_write)
    SWAP(key_down, key_down)
    SWAP(window_key_pressed, window_key_pressed)
    SWAP(enchant_cursor_active, enchant_active)
    SWAP(enchant_cursor_target_item, enchant_target_item)
    SWAP(enchant_cursor_character, enchant_character)
    SWAP(enchant_cursor_itemindex, enchant_itemindex)
    SWAP(enchant_cursor_target, enchant_target)
    SWAP(virtual_x, virtual_x)
    SWAP(script_window_scale, window_scale)
    #undef SWAP

    config = config_data();
    if(config)
    {
        swap_memory(config + CONFIG_CHARACTER + (player<<5), p->config, 32);
        swap_memory(config + CONFIG_MOUSE_SHOP + (player<<5), p->config + 32, 1);
    }
}

static void winshare_enter(int player)
{
    if(current_player >= 0) return;
    swap_player(player);
    current_player = player;
}

void winshare_leave(void)
{
    if(current_player < 0) return;
    swap_player(current_player);
    current_player = -1;
}

int winshare_player(void)
{
    return current_player;
}

static int player_of_character(int character)
{
    // <ZZ> Returns the player with a character, or the player with a helper's owner...
    int i, owner;
    if(character < 0 || character >= MAX_CHARACTER) return -1;
    owner = *((unsigned short*) (main_character_data[character]+76));
    repeat(i, MAX_LOCAL_PLAYER)
    {
        if(player_device_type[i] && local_player_character[i] == character) return i;
    }
    repeat(i, MAX_LOCAL_PLAYER)
    {
        if(player_device_type[i] && local_player_character[i] < MAX_CHARACTER && local_player_character[i] == owner) return i;
    }
    return -1;
}

int winshare_enter_for_character(int character)
{
    int player = player_of_character(character);
    if(current_player >= 0 || !is_remote(player)) return FALSE;
    winshare_enter(player);
    return TRUE;
}

static int player_of_script(void)
{
    // <ZZ> Returns the player the running script works for, or -1...
    int window;
    if(current_player >= 0) return current_player;
    if(current_object_data >= main_window_data[0] && current_object_data <= main_window_data[MAX_WINDOW-1])
    {
        window = (int) (current_object_data - main_window_data[0]) / WINDOW_SIZE;
        return (main_window_player[window] < MAX_LOCAL_PLAYER) ? main_window_player[window] : -1;
    }
    if(current_object_data >= main_character_data[0] && current_object_data <= main_character_data[MAX_CHARACTER-1])
    {
        return player_of_character((int) (current_object_data - main_character_data[0]) / CHARACTER_SIZE);
    }
    return -1;
}


//-----------------------------------------------------------------------------------------------
// Whose windows are whose
//-----------------------------------------------------------------------------------------------
static void window_give(int window, int player)
{
    // <ZZ> Gives a window to a player, whose screen may be wider or narrower than ours...
    main_window_player[window] = (player >= 0) ? (unsigned char) player : 255;
    if(current_player < 0 && is_remote(player))
    {
        *((float*) main_window_data[window]) *= player_list[player]->virtual_x / virtual_x;
        winshare_enter(player);
    }
}

int winshare_window_spawned(int window)
{
    int before = current_player;
    window_give(window, player_of_script());
    return before;
}

void winshare_window_ready(int before)
{
    if(before < 0) winshare_leave();
}

void winshare_set_player(int player)
{
    // <ZZ> A window's Spawn() says whose it is...
    int window;
    if(current_object_data < main_window_data[0] || current_object_data > main_window_data[MAX_WINDOW-1]) return;
    window = (int) (current_object_data - main_window_data[0]) / WINDOW_SIZE;
    if(player >= MAX_LOCAL_PLAYER) player = -1;
    window_give(window, player);
}

unsigned char winshare_has_window(int player, char* script)
{
    int i, window;
    unsigned char* index = sdf_find_filetype(script, SDF_FILE_IS_RUN);
    if(index == NULL) return FALSE;
    repeat(i, main_used_window_count)
    {
        window = main_window_order[i];
        if(main_window_player[window] == player && main_window_script_start[window] == sdf_index_get_data(index)) return TRUE;
    }
    return FALSE;
}

unsigned char winshare_same_player(int window)
{
    // <ZZ> Scripts look for open windows to close them.  One player's shouldn't close another's...
    int player = player_of_script();
    return (player < 0 || main_window_player[window] == 255 || main_window_player[window] == player);
}


//-----------------------------------------------------------------------------------------------
// The host's side: running the scripts
//-----------------------------------------------------------------------------------------------
void winshare_frame_begin(void)
{
    // <ZZ> Gets the remote players' input ready for their windows, and starts their lists...
    WINSHARE_PLAYER* p;
    int i, j;

    repeat(i, MAX_LOCAL_PLAYER)
    {
        if(!is_remote(i)) continue;
        p = player_list[i];
        p->length = 0;
        p->overflow = FALSE;
        repeat(j, BUTTONS)
        {
            p->mouse_pressed[j] = p->pressed_ready[j];
            if(p->pressed_ready[j])
            {
                p->mouse_down[j] = TRUE;
            }
            else if(p->released[j] && !p->pressed_wait[j])
            {
                p->mouse_down[j] = FALSE;
                p->mouse_unpressed[j] = TRUE;
                p->released[j] = FALSE;
            }
            p->pressed_ready[j] = p->pressed_wait[j];
            p->pressed_wait[j] = FALSE;
        }

        // As drawing the characters does for our own mouse...
        p->mouse_current_object = NULL;
        p->mouse_current_item = NO_ITEM;
        if(p->hover < MAX_CHARACTER && main_character_on[p->hover] && play_game_active)
        {
            p->mouse_current_item = p->hover;
            if(p->mouse_last_object == NULL && p->mouse_last_item == p->hover)
            {
                // Helpers wait and open their window for this...
                winshare_enter(i);
                hover_script = TRUE;
                fast_run_script(main_character_script_start[p->hover], FAST_FUNCTION_GETNAME, main_character_data[p->hover]);
                hover_script = FALSE;
                winshare_leave();
            }
        }
    }
}

void winshare_window_begin(int window)
{
    if(is_remote(main_window_player[window])) winshare_enter(main_window_player[window]);
}

void winshare_window_end(void)
{
    for_everyone = FALSE;
    winshare_leave();
}

void winshare_everyone(unsigned char on)
{
    for_everyone = (on && current_player < 0);
}

void winshare_frame_end(void)
{
    // <ZZ> Does the rest of what the main loop does with the mouse after the windows...
    int i;
    repeat(i, MAX_LOCAL_PLAYER)
    {
        if(!is_remote(i)) continue;
        winshare_enter(i);
        enchant_cursor_update();
        input_update_mouse();
        if(global_block_keyboard_timer > 0) global_block_keyboard_timer--;
        input_reset_window_key_pressed();
        winshare_leave();
    }
}


//-----------------------------------------------------------------------------------------------
// Writing lists
//-----------------------------------------------------------------------------------------------
static WINSHARE_PLAYER* write_to;               // The list being written
static float write_add_x;                       // What's for everyone is centered for our screen...

static int list_next(int last)
{
    // <ZZ> Goes through the players who should see what's drawn now.  Start with -1, ends with -1...
    int i;
    if(current_player >= 0)
    {
        if(last >= 0) return -1;
        write_to = player_list[current_player];
        write_add_x = 0.0f;
        return current_player;
    }
    if(!for_everyone) return -1;
    for(i = last+1; i < MAX_LOCAL_PLAYER; i++)
    {
        if(is_remote(i))
        {
            write_to = player_list[i];
            write_add_x = (write_to->virtual_x - virtual_x) * 0.5f;
            return i;
        }
    }
    return -1;
}

static unsigned char list_command(int command, int size)
{
    // <ZZ> Starts a command, if there's room for it...
    if(write_to->length + size + 2 > LIST_SIZE || write_to->overflow)
    {
        write_to->overflow = TRUE;
        return FALSE;
    }
    write_to->list[write_to->length++] = (unsigned char) command;
    return TRUE;
}

static void list_number(unsigned int value, int bytes)
{
    while(bytes > 0)
    {
        write_to->list[write_to->length++] = (unsigned char) value;
        value >>= 8;
        bytes--;
    }
}

static void list_float(float value)
{
    unsigned int bits;
    memcpy(&bits, &value, 4);
    list_number(bits, 4);
}

static void list_text(unsigned char* text)
{
    int length = (int) strnlen((char*) text, MAX_STRING_SIZE-1);
    memcpy(write_to->list + write_to->length, text, length);
    write_to->length += length;
    list_number(0, 1);
}

#define FOR_EACH_LIST(I)    for(I = list_next(-1); I >= 0; I = list_next(I))
#define DRAW_HERE           (current_player < 0)

void winshare_draw_border(float x, float y, int w, int h, float scale, int flags)
{
    int i;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_BORDER, 16)) continue;
        list_float(x + write_add_x);  list_float(y);  list_float(scale);
        list_number(w, 1);  list_number(h, 1);  list_number(flags, 2);
    }
    if(DRAW_HERE) display_window(x, y, (float) w, (float) h, scale, (unsigned short) flags);
}

static void draw_string(unsigned char* text, float x, float y, float scale, int color)
{
    color_temp[0] = (color>>16);
    color_temp[1] = ((color>>8)&255);
    color_temp[2] = (color&255);
    display_color(color_temp);
    if(color == 0)
    {
        // Black text should use the book texture (the copy with letters
        // where =BOOKFNT has picture tiles)...
        display_pick_texture(texture_booktxt);
    }
    else
    {
        // Normal text
        display_pick_texture(texture_ascii);
    }
    display_string(text, x, y, scale);
}

void winshare_draw_string(unsigned char* text, float x, float y, float scale, int color)
{
    int i;
    if(text == NULL) return;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_STRING, 16 + MAX_STRING_SIZE)) continue;
        list_float(x + write_add_x);  list_float(y);  list_float(scale);
        list_number(color, 4);
        list_text(text);
    }
    if(DRAW_HERE) draw_string(text, x, y, scale, color);
}

void winshare_draw_mini_list(unsigned char* options, float x, float y, int w, int h, float scale, int value)
{
    int i;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_MINI_LIST, 16 + MAX_STRING_SIZE)) continue;
        list_float(x + write_add_x);  list_float(y);  list_float(scale);
        list_number(w, 1);  list_number(h, 1);  list_number(value, 2);
        list_text(options);
    }
    if(DRAW_HERE) display_mini_list((char*) options, x, y, (unsigned char) w, (unsigned char) h, scale, (unsigned short) value);
}

void winshare_draw_highlight(float x, float y, float right, float bottom)
{
    int i;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_HIGHLIGHT, 16)) continue;
        list_float(x + write_add_x);  list_float(y);  list_float(right + write_add_x);  list_float(bottom);
    }
    if(DRAW_HERE) display_highlight(x, y, right, bottom);
}

void winshare_draw_slider(float x, float y, int w, int h, float scale, int position)
{
    int i;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_SLIDER, 15)) continue;
        list_float(x + write_add_x);  list_float(y);  list_float(scale);
        list_number(w, 1);  list_number(h, 1);  list_number(position, 1);
    }
    if(DRAW_HERE) display_slider(x, y, (unsigned char) w, (unsigned char) h, scale, ((float) position)/255.0f);
}

void winshare_draw_image(float x, float y, float right, float bottom, unsigned char* rgb_file)
{
    int i;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_IMAGE, 20)) continue;
        list_float(x + write_add_x);  list_float(y);  list_float(right + write_add_x);  list_float(bottom);
        list_number(mirror_file_id(rgb_file), 4);
    }
    if(DRAW_HERE)
    {
        display_color(white);
        display_image(x, y, right, bottom, *((unsigned int*) (rgb_file+2)));
    }
}

void winshare_draw_kanji(int kanji, float x, float y, float w, float h, unsigned char is_black)
{
    int i;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_KANJI, 19)) continue;
        list_float(x + write_add_x);  list_float(y);  list_float(w);  list_float(h);
        list_number(kanji, 2);  list_number(is_black, 1);
    }
    if(DRAW_HERE)
    {
        if(is_black)
        {
            display_color(black);
        }
        else
        {
            display_color(white);
        }
        display_kanji((unsigned short) kanji, x, y, w, h);
    }
}

void winshare_draw_input(unsigned char* text, float x, float y, int w, float scale, int cursor)
{
    int i;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_INPUT, 14 + MAX_STRING_SIZE)) continue;
        list_float(x + write_add_x);  list_float(y);  list_float(scale);
        list_number(w, 1);  list_number(cursor, 1);
        list_text(text);
    }
    if(DRAW_HERE) display_input((char*) text, x, y, (signed char) w, scale, (signed char) cursor);
}

static void draw_mega_image(float point[4][2], float texpoint[4][2], int color, int alpha, unsigned char* rgb_file)
{
    int i;
    color_temp[0] = (color>>16);
    color_temp[1] = ((color>>8)&255);
    color_temp[2] = (color&255);
    if(alpha)
    {
        color_temp[3] = (unsigned char) alpha;
        display_color_alpha(color_temp);
        if(alpha & ALPHA_LIGHT)
        {
            display_blend_light();
        }
    }
    else
    {
        display_color(color_temp);
    }
    if(rgb_file == NULL)
    {
        display_texture_off();
    }
    else
    {
        display_pick_texture(*((unsigned int*) (rgb_file+2)));
    }
    display_start_fan();
    repeat(i, 4)
    {
        if(rgb_file) display_texpos_xy(texpoint[i][X], texpoint[i][Y]);
        display_vertex_xy(point[i][X], point[i][Y]);
    }
    display_end();
    if(rgb_file == NULL)
    {
        display_texture_on();
    }
    if(alpha & ALPHA_LIGHT)
    {
        display_blend_trans();
    }
}

void winshare_draw_mega_image(float point[4][2], float texpoint[4][2], int color, int alpha, unsigned char* rgb_file)
{
    int i, j;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_MEGA_IMAGE, 74)) continue;
        repeat(j, 4)
        {
            list_float(point[j][X] + write_add_x);  list_float(point[j][Y]);
        }
        repeat(j, 4)
        {
            list_float(texpoint[j][X]);  list_float(texpoint[j][Y]);
        }
        list_number(color, 4);  list_number(alpha, 2);
        list_number(rgb_file ? mirror_file_id(rgb_file) : 0, 4);
    }
    if(DRAW_HERE) draw_mega_image(point, texpoint, color, alpha, rgb_file);
}

void winshare_draw_book_page(unsigned char* page, float x, float y, int frame, float scale, int w, int h, unsigned char back, unsigned char number)
{
    int i;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_BOOK_PAGE, 18 + (page ? w*h : 0))) continue;
        list_float(x + write_add_x);  list_float(y);  list_float(scale);
        list_number(frame, 1);  list_number(w, 1);  list_number(h, 1);
        list_number(back, 1);  list_number(number, 1);  list_number(page != NULL, 1);
        if(page)
        {
            memcpy(write_to->list + write_to->length, page, w*h);
            write_to->length += w*h;
        }
    }
    if(DRAW_HERE) display_book_page(page, x, y, page_xy[frame], scale, w, h, (signed char) back, number);
}

void winshare_draw_3d_start(float x, float y, float w, float h)
{
    int i;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_3D_START, 16)) continue;
        list_float(x + write_add_x);  list_float(y);  list_float(w);  list_float(h);
    }
    if(DRAW_HERE) window3d_start(x, y, w, h);
}

void winshare_draw_3d_end(void)
{
    int i;
    FOR_EACH_LIST(i)
    {
        list_command(DRAW_3D_END, 0);
    }
    if(DRAW_HERE) window3d_end();
}

void winshare_draw_3d_position(int type, float x, float y, float z)
{
    int i;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_3D_POSITION, 13)) continue;
        list_number(type, 1);
        list_float(x);  list_float(y);  list_float(z);
    }
    if(DRAW_HERE) window3d_position(type, x, y, z);
}

void winshare_draw_3d_model(unsigned char* block, int offset, int frame, int alpha, int mode)
{
    // <ZZ> Block is one slot of a model: RDY file, 4 textures and a color...
    int i, j;
    unsigned int value;
    FOR_EACH_LIST(i)
    {
        if(!list_command(DRAW_3D_MODEL, 30)) continue;
        list_number(offset, 2);  list_number(frame, 2);  list_number(alpha, 1);  list_number(mode, 1);
        repeat(j, 6)
        {
            memcpy(&value, block + (j<<2), 4);
            list_number((j == 5) ? value : mirror_file_id_at((int) value), 4);
        }
    }
    if(DRAW_HERE) window3d_model(block, offset, frame, alpha, mode);
}


//-----------------------------------------------------------------------------------------------
// The host's side: sounds, messages and fades
//-----------------------------------------------------------------------------------------------
static void send_to(int player, int type, const unsigned char* data, int length)
{
    // <ZZ> Sends to a player, or to all of the remote ones (-1)...
    int i;
    if(host_net == NULL) return;
    repeat(i, MAX_LOCAL_PLAYER)
    {
        if(is_remote(i) && (player < 0 || player == i)) net_send(host_net, i, NET_RELIABLE, type, data, length);
    }
}

static void send_sound(int player, unsigned char* sound_file, int volume, int pan, unsigned short pitch_skip)
{
    unsigned char data[8];
    unsigned int id = mirror_file_id(sound_file);
    int i;
    if(id == 0) return;
    repeat(i, 4)
    {
        data[i] = (unsigned char) (id >> (i*8));
    }
    data[4] = (unsigned char) volume;
    data[5] = (unsigned char) pan;
    data[6] = (unsigned char) pitch_skip;
    data[7] = (unsigned char) (pitch_skip >> 8);
    send_to(player, NETWORK_MSG_SOUND, data, sizeof(data));
}

unsigned char winshare_play_sound(unsigned char* sound_file, int volume, int pan, unsigned short pitch_skip)
{
    // <ZZ> A window, or an item used in one, makes a sound: the player hears it, not we...
    if(current_player < 0) return FALSE;
    if(!hover_script) send_sound(current_player, sound_file, volume, pan, pitch_skip);
    return TRUE;    // (With the mouse over a character, the client runs that script too)
}

void winshare_sound_for_all(unsigned char* sound_file, int volume, int pan, unsigned short pitch_skip)
{
    if(host_net) send_sound(-1, sound_file, volume, pan, pitch_skip);
}

unsigned char winshare_message(unsigned char* speaker, unsigned char* text)
{
    // <ZZ> Something is said in the message window.  Everyone reads it, unless a player's own
    //      window said it...
    unsigned char data[2*MAX_STRING_SIZE];
    int speaker_length, text_length;
    if(host_net == NULL || text == NULL) return FALSE;
    speaker_length = speaker ? (int) strnlen((char*) speaker, MAX_STRING_SIZE-1) : 0;
    text_length = (int) strnlen((char*) text, MAX_STRING_SIZE-1);
    if(speaker_length) memcpy(data, speaker, speaker_length);
    data[speaker_length] = 0;
    memcpy(data+speaker_length+1, text, text_length);
    data[speaker_length+1+text_length] = 0;
    send_to(current_player, NETWORK_MSG_TEXT, data, speaker_length+text_length+2);
    return (current_player >= 0);
}

void winshare_fade(unsigned char type, unsigned char* color)
{
    unsigned char data[4];
    data[0] = type;
    memcpy(data+1, color, 3);
    send_to(-1, NETWORK_MSG_FADE, data, sizeof(data));
}


//-----------------------------------------------------------------------------------------------
// The host's side: messages from and to clients
//-----------------------------------------------------------------------------------------------
void winshare_client_joined(int client)
{
    // <ZZ> A client takes the player slot with its number...
    WINSHARE_PLAYER* p;
    if(client <= 0 || client >= MAX_LOCAL_PLAYER) return;
    if(player_list[client] == NULL) player_list[client] = malloc(sizeof(WINSHARE_PLAYER));
    p = player_list[client];
    if(p == NULL) return;
    memset(p, 0, sizeof(*p));
    p->mouse_x = p->mouse_y = p->mouse_last_x = p->mouse_last_y = NOWHERE;
    p->mouse_last_item = p->mouse_current_item = p->last_input_item = NO_ITEM;
    p->mouse_character_distance = 1000000.0f;
    p->mouse_draw = TRUE;
    p->hover = MAX_CHARACTER;
    p->enchant_character = MAX_CHARACTER;
    p->enchant_target = MAX_CHARACTER;
    p->virtual_x = virtual_x;
    p->window_scale = script_window_scale;
}

void winshare_input_arrived(int client, const unsigned char* data, unsigned char first)
{
    // <ZZ> The end of a client's input message, see winshare_write_input...  first is TRUE if
    //      there was none before it.
    WINSHARE_PLAYER* p;
    unsigned char count;
    float wide, scale;
    int i;

    if(!is_remote(client)) return;
    p = player_list[client];
    wide = (data[0] | (data[1] << 8)) / 16.0f;
    scale = (data[2] | (data[3] << 8)) / 256.0f;
    if(wide >= 100.0f) p->virtual_x = wide;
    if(scale >= 1.0f && scale < 40.0f) p->window_scale = scale;
    p->mouse_x = ((signed short) (data[4] | (data[5] << 8))) / 16.0f;
    p->mouse_y = ((signed short) (data[6] | (data[7] << 8))) / 16.0f;
    p->hover = (data[8] < MAX_CHARACTER) ? data[8] : MAX_CHARACTER;
    repeat(i, BUTTONS)
    {
        count = (unsigned char) (data[9+i] - p->presses[i]);
        if(!first && count > 0 && count < 128) p->pressed_wait[i] = TRUE;
        count = (unsigned char) (data[9+BUTTONS+i] - p->releases[i]);
        if(!first && count > 0 && count < 128) p->released[i] = TRUE;
        p->presses[i] = data[9+i];
        p->releases[i] = data[9+BUTTONS+i];
    }
}

void winshare_host_message(int client, int type, const unsigned char* data, int length)
{
    // <ZZ> A client typed something, or tells us its settings...
    WINSHARE_PLAYER* p;
    int i, key;
    if(!is_remote(client)) return;
    p = player_list[client];
    if(type == NETWORK_MSG_KEYS)
    {
        for(i = 0; i+3 <= length; i += 3)
        {
            key = data[i+1] | (data[i+2] << 8);
            if(data[i] == 0)
            {
                if((unsigned char) (p->key_buffer_write+1) != p->key_buffer_read)
                {
                    p->key_buffer[p->key_buffer_write++] = (unsigned char) key;
                }
            }
            else if(key < MAX_KEY)
            {
                p->window_key_pressed[key] = TRUE;
            }
        }
    }
    if(type == NETWORK_MSG_CONFIG && length == WINSHARE_CONFIG_SIZE)
    {
        memcpy(p->config, data, WINSHARE_CONFIG_SIZE);
        p->config[15] = 0;          // The end of the name
        p->config[18] = 0;          // Monsters are for developers only
        memcpy(p->sent_config, p->config, WINSHARE_CONFIG_SIZE);
    }
}

void winshare_host_update(NET* net)
{
    // <ZZ> Sends the clients their lists...
    static unsigned char message[LIST_SIZE + MAX_STRING_SIZE + 8];
    WINSHARE_PLAYER* p;
    Uint32 now = SDL_GetTicks();
    int i, length, text_length;

    host_net = net;
    repeat(i, MAX_LOCAL_PLAYER)
    {
        if(!is_remote(i)) continue;
        p = player_list[i];
        if(now - p->sent_time >= SEND_TICKS)
        {
            message[0] = (p->input_active ? FLAG_TYPING : 0) | (p->block_keyboard_timer ? FLAG_KEYS : 0) | (p->enchant_active ? FLAG_TARGETING : 0);
            text_length = (int) strnlen(p->mouse_text, MAX_STRING_SIZE-1);
            memcpy(message+1, p->mouse_text, text_length);
            message[1+text_length] = 0;
            length = 2+text_length;
            memcpy(message+length, p->list, p->length);
            length += p->length;
            message[length++] = DRAW_END;
            if(length <= LIST_SIZE && (length != p->sent_length || now - p->sent_time >= RESEND_TICKS || memcmp(message, p->sent, length) != 0))
            {
                net_send(net, i, NET_UNRELIABLE, NETWORK_MSG_WINDOWS, message, length);
                memcpy(p->sent, message, length);
                p->sent_length = length;
                p->sent_time = now;
            }
        }
        if(p->mouse_text_timer == 0) p->mouse_text[0] = 0;
        if(now - p->sent_config_time >= CONFIG_SEND_TICKS && memcmp(p->config, p->sent_config, WINSHARE_CONFIG_SIZE) != 0)
        {
            // It chose another character: its own computer remembers that...
            net_send(net, i, NET_RELIABLE, NETWORK_MSG_CONFIG, p->config, WINSHARE_CONFIG_SIZE);
            memcpy(p->sent_config, p->config, WINSHARE_CONFIG_SIZE);
            p->sent_config_time = now;
        }
    }
}


//-----------------------------------------------------------------------------------------------
// A client's side
//-----------------------------------------------------------------------------------------------
unsigned char winshare_targeting = FALSE;
static unsigned char client_list[LIST_SIZE];
static int client_length = 0;
static unsigned char client_flags = 0;
static Uint32 client_busy_time = 0;             // When we last had windows
static unsigned char client_presses[BUTTONS];
static unsigned char client_releases[BUTTONS];
static unsigned char client_marker;             // mouse_last_object while the mouse is over one of these windows

typedef struct
{
    const unsigned char* read;
    const unsigned char* end;
    unsigned char bad;
} LIST_READER;

static unsigned int read_number(LIST_READER* reader, int bytes)
{
    unsigned int value = 0;
    int i;
    if(reader->end - reader->read < bytes)
    {
        reader->bad = TRUE;
        reader->read = reader->end;
        return 0;
    }
    repeat(i, bytes)
    {
        value |= ((unsigned int) *reader->read++) << (i*8);
    }
    return value;
}

static float read_float(LIST_READER* reader)
{
    unsigned int bits = read_number(reader, 4);
    float value;
    memcpy(&value, &bits, 4);
    return value;
}

static void read_text(LIST_READER* reader, unsigned char* text)
{
    // <ZZ> Text has room for MAX_STRING_SIZE...
    int length = 0;
    unsigned char c;
    do
    {
        c = (unsigned char) read_number(reader, 1);
        text[length] = c;
        length++;
    }
    while(c && length < MAX_STRING_SIZE);
    text[MAX_STRING_SIZE-1] = 0;
}

void winshare_write_input(unsigned char* data)
{
    // <ZZ> Our mouse, for the host...
    //      width       u16, virtual_x * 16
    //      scale       u16, script_window_scale * 256
    //      x, y        s16 each, * 16
    //      character   u8, the one under the mouse, or 255
    //      presses     3 * u8, how many times each mouse button was pressed, wrapping around
    //      releases    3 * u8, the same for letting go
    float x = mouse_x, y = mouse_y;
    unsigned char hover = 255;
    int value, i;

    memset(data, 0, WINSHARE_INPUT_SIZE);
    if(mouse_last_object != NULL && mouse_last_object != &client_marker)
    {
        // Over a window of our own...
        x = y = NOWHERE;
    }
    else if(mouse_last_object == NULL && mouse_last_item < MAX_CHARACTER)
    {
        hover = (unsigned char) mouse_last_item;
    }
    value = (int) (virtual_x * 16.0f);
    data[0] = (unsigned char) value;  data[1] = (unsigned char) (value >> 8);
    value = (int) (script_window_scale * 256.0f);
    data[2] = (unsigned char) value;  data[3] = (unsigned char) (value >> 8);
    value = (int) (x * 16.0f);
    data[4] = (unsigned char) value;  data[5] = (unsigned char) (value >> 8);
    value = (int) (y * 16.0f);
    data[6] = (unsigned char) value;  data[7] = (unsigned char) (value >> 8);
    data[8] = hover;
    repeat(i, BUTTONS)
    {
        if(mouse_pressed[i]) client_presses[i]++;
        if(mouse_unpressed[i]) client_releases[i]++;
        data[9+i] = client_presses[i];
        data[9+BUTTONS+i] = client_releases[i];
    }
}

void winshare_client_connected(NET* net)
{
    // <ZZ> Tells the host what our player 1 looked like last time...
    unsigned char data[WINSHARE_CONFIG_SIZE];
    unsigned char* config = config_data();
    client_busy_time = SDL_GetTicks();
    if(config == NULL) return;
    memcpy(data, config + CONFIG_CHARACTER, 32);
    data[32] = config[CONFIG_MOUSE_SHOP];
    net_send(net, NET_HOST, NET_RELIABLE, NETWORK_MSG_CONFIG, data, WINSHARE_CONFIG_SIZE);
}

void winshare_client_update(NET* net)
{
    // <ZZ> Sends what's typed into a window...
    unsigned char data[3*64];
    int i, length = 0;
    unsigned char key;

    if((client_flags & FLAG_TYPING) && last_input_object == NULL)
    {
        input_active = 3;           // Doesn't move our character...
        while(length < (int) sizeof(data) && (key = input_read_key_buffer()) != 0)
        {
            data[length] = 0;
            data[length+1] = key;
            data[length+2] = 0;
            length += 3;
        }
    }
    else if(client_flags & FLAG_KEYS)
    {
        global_block_keyboard_timer = 5;
        for(i = 0; i < MAX_KEY && length < (int) sizeof(data); i++)
        {
            if(!window_key_pressed[i]) continue;
            data[length] = 1;
            data[length+1] = (unsigned char) i;
            data[length+2] = (unsigned char) (i >> 8);
            length += 3;
        }
    }
    if(length > 0) net_send(net, NET_HOST, NET_RELIABLE, NETWORK_MSG_KEYS, data, length);

    // The host has no windows for us any more, and no game either...
    if(client_length > 1) client_busy_time = SDL_GetTicks();
    if(SDL_GetTicks() - client_busy_time > LOBBY_TIMEOUT) mirror_client_leave_lobby();
}

void winshare_client_message(int type, const unsigned char* data, int length)
{
    // <ZZ> The host sent us something...
    LIST_READER reader = {data, data + length, FALSE};
    unsigned char speaker[MAX_STRING_SIZE];
    unsigned char text[MAX_STRING_SIZE];
    unsigned char* file;
    unsigned char* config;
    int volume, pan;

    switch(type)
    {
        case NETWORK_MSG_WINDOWS:
            if(length < 3 || length > LIST_SIZE) break;
            client_flags = (unsigned char) read_number(&reader, 1);
            memcpy(client_list, reader.read, length-1);
            client_length = length-1;
            // Without a tool tip or a window, it's two zeros...
            if(client_length <= 2) client_length = 0;
            if(client_length > 0) mirror_client_enter_lobby();
            break;
        case NETWORK_MSG_SOUND:
            file = mirror_file_find(read_number(&reader, 4), SDF_FILE_IS_RAW);
            volume = (int) read_number(&reader, 1);
            pan = (int) read_number(&reader, 1);
            if(file) play_sound(0, file, (unsigned char) ((volume*master_sfx_volume)>>8), (unsigned char) pan, (unsigned short) read_number(&reader, 2), NULL);
            break;
        case NETWORK_MSG_TEXT:
            read_text(&reader, speaker);
            read_text(&reader, text);
            if(!reader.bad) message_add((char*) text, speaker[0] ? (char*) speaker : NULL, FALSE);
            break;
        case NETWORK_MSG_FADE:
            if(length < 4) break;
            memcpy(text, data+1, 3);
            text[3] = 255;
            if(data[0] == 255) display_start_fade(FADE_TYPE_FULL, FADE_OUT*16, 200.0f, 150.0f, text);
            else display_start_fade(data[0], FADE_OUT, 200.0f, 150.0f, text);
            break;
        case NETWORK_MSG_CONFIG:
            config = config_data();
            if(config && length == WINSHARE_CONFIG_SIZE) memcpy(config + CONFIG_CHARACTER, data, 32);
            break;
    }
}

static unsigned char mouse_inside(float x, float y, float right, float bottom)
{
    return (mouse_x > x && mouse_y > y && mouse_x < right && mouse_y < bottom);
}

void winshare_client_draw(void)
{
    // <ZZ> Draws the windows the host sent us...
    LIST_READER reader = {client_list, client_list + client_length, FALSE};
    unsigned char text[MAX_STRING_SIZE];
    float f[16];
    unsigned int n[6];
    unsigned char* file;
    int command, i, address, in_3d = FALSE, num_3d = 0;

    winshare_targeting = FALSE;
    if(client_length < 1) return;
    winshare_targeting = (client_flags & FLAG_TARGETING) ? TRUE : FALSE;
    read_text(&reader, text);
    if(text[0] && mouse_last_object == &client_marker) strcpy(mouse_text, (char*) text);

    #define READ_FLOATS(NUM)    repeat(i, NUM) { f[i] = read_float(&reader); }
    #define READ_U8(TO)         TO = read_number(&reader, 1);
    while(!reader.bad)
    {
        command = (int) read_number(&reader, 1);
        if(command == DRAW_END) break;
        file = NULL;
        switch(command)
        {
            case DRAW_BORDER:
                READ_FLOATS(3)
                READ_U8(n[0])
                READ_U8(n[1])
                n[2] = read_number(&reader, 2);
                if(reader.bad) break;
                if(n[0] > 0 && mouse_inside(f[0]-f[2], f[1]-f[2], f[0]+f[2]*(n[0]+1), f[1]+f[2]*(n[1]+1)))
                {
                    mouse_current_object = &client_marker;
                    mouse_current_item = NO_ITEM;
                }
                display_window(f[0], f[1], (float) n[0], (float) n[1], f[2], (unsigned short) n[2]);
                break;
            case DRAW_STRING:
                READ_FLOATS(3)
                n[0] = read_number(&reader, 4);
                read_text(&reader, text);
                if(!reader.bad) draw_string(text, f[0], f[1], f[2], (int) n[0]);
                break;
            case DRAW_MINI_LIST:
                READ_FLOATS(3)
                READ_U8(n[0])
                READ_U8(n[1])
                n[2] = read_number(&reader, 2);
                read_text(&reader, text);
                if(!reader.bad) display_mini_list((char*) text, f[0], f[1], (unsigned char) n[0], (unsigned char) n[1], f[2], (unsigned short) n[2]);
                break;
            case DRAW_HIGHLIGHT:
                READ_FLOATS(4)
                if(!reader.bad) display_highlight(f[0], f[1], f[2], f[3]);
                break;
            case DRAW_SLIDER:
                READ_FLOATS(3)
                READ_U8(n[0])
                READ_U8(n[1])
                READ_U8(n[2])
                if(!reader.bad) display_slider(f[0], f[1], (unsigned char) n[0], (unsigned char) n[1], f[2], n[2]/255.0f);
                break;
            case DRAW_IMAGE:
                READ_FLOATS(4)
                file = mirror_file_find(read_number(&reader, 4), SDF_FILE_IS_RGB);
                if(file == NULL) break;
                if(mouse_inside(f[0], f[1], f[2], f[3]))
                {
                    mouse_current_object = &client_marker;
                    mouse_current_item = NO_ITEM;
                }
                display_color(white);
                display_image(f[0], f[1], f[2], f[3], *((unsigned int*) (file+2)));
                break;
            case DRAW_KANJI:
                READ_FLOATS(4)
                n[0] = read_number(&reader, 2);
                READ_U8(n[1])
                if(reader.bad) break;
                if(n[1])
                {
                    display_color(black);
                }
                else
                {
                    display_color(white);
                }
                display_kanji((unsigned short) n[0], f[0], f[1], f[2], f[3]);
                break;
            case DRAW_INPUT:
                READ_FLOATS(3)
                READ_U8(n[0])
                READ_U8(n[1])
                read_text(&reader, text);
                if(!reader.bad) display_input((char*) text, f[0], f[1], (signed char) n[0], f[2], (signed char) n[1]);
                break;
            case DRAW_MEGA_IMAGE:
                READ_FLOATS(16)
                n[0] = read_number(&reader, 4);
                n[1] = read_number(&reader, 2);
                n[2] = read_number(&reader, 4);
                if(n[2]) file = mirror_file_find(n[2], SDF_FILE_IS_RGB);
                if(reader.bad || (n[2] && file == NULL)) break;
                draw_mega_image((float (*)[2]) f, (float (*)[2]) (f+8), (int) n[0], (int) n[1], file);
                break;
            case DRAW_BOOK_PAGE:
                READ_FLOATS(3)
                repeat(i, 6)
                {
                    READ_U8(n[i])
                }
                // The page's shape only has so many columns, with 2 more for the edges...
                if(n[0] >= PAGE_FRAME || n[1] + 2 > PAGE_COL) reader.bad = TRUE;
                if(n[5] && !reader.bad)
                {
                    if(reader.end - reader.read < (long) (n[1]*n[2])) { reader.bad = TRUE;  break; }
                    file = (unsigned char*) reader.read;
                    reader.read += n[1]*n[2];
                }
                if(!reader.bad) display_book_page(file, f[0], f[1], page_xy[n[0]], f[2], (int) n[1], (int) n[2], (signed char) n[3], (unsigned char) n[4]);
                break;
            case DRAW_3D_START:
                READ_FLOATS(4)
                if(reader.bad) break;
                window3d_order = (unsigned char) (MAX_WINDOW - (num_3d % MAX_WINDOW));
                num_3d++;
                window3d_start(f[0], f[1], f[2], f[3]);
                in_3d = TRUE;
                break;
            case DRAW_3D_END:
                window3d_end();
                in_3d = FALSE;
                break;
            case DRAW_3D_POSITION:
                READ_U8(n[0])
                READ_FLOATS(3)
                if(!reader.bad) window3d_position((int) n[0], f[0], f[1], f[2]);
                break;
            case DRAW_3D_MODEL:
                {
                    unsigned char block[24];
                    int offset = (int) read_number(&reader, 2);
                    int frame = (int) read_number(&reader, 2);
                    int alpha = (int) read_number(&reader, 1);
                    int mode = (int) read_number(&reader, 1);
                    repeat(i, 6)
                    {
                        n[i] = read_number(&reader, 4);
                        address = (int) n[i];
                        if(i < 5) address = mirror_file_address(n[i], (i == 0) ? SDF_FILE_IS_RDY : SDF_FILE_IS_RGB);
                        memcpy(block + (i<<2), &address, 4);
                    }
                    // Weapons and riders go on the bones of the model before them, so there has to be one...
                    if(!reader.bad && in_3d) window3d_model(block, offset, frame, alpha, mode);
                }
                break;
            default:
                reader.bad = TRUE;
                break;
        }
    }
    #undef READ_FLOATS
    #undef READ_U8
    if(in_3d) window3d_end();
}

void winshare_client_forget(void)
{
    // <ZZ> We're not in that network game any more, or it's not ours...
    client_length = 0;
    client_flags = 0;
    winshare_targeting = FALSE;
    host_net = NULL;
}

//-----------------------------------------------------------------------------------------------
