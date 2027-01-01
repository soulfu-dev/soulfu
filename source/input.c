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

// !!!BAD!!!
// !!!BAD!!!
// !!!BAD!!!  Stuff up here
// !!!BAD!!!
// !!!BAD!!!

#include "soulfu.h"

#define JOY_TOLERANCE 5000                      // Joystick must move so much before it activates...
#define TRIGGER_THRESHOLD 1600                  // Triggers must be pressed so far...
// Sticks, triggers and the pad count as buttons, after the real ones (binding.c names them)...
#define JOY_BUTTON_DPAD_UP 20
#define JOY_BUTTON_DPAD_DOWN 21
#define JOY_BUTTON_DPAD_LEFT 22
#define JOY_BUTTON_DPAD_RIGHT 23
#define JOY_BUTTON_RSTICK_LEFT 24
#define JOY_BUTTON_RSTICK_UP 25
#define JOY_BUTTON_LTRIGGER 26
#define JOY_BUTTON_RSTICK_RIGHT 27
#define JOY_BUTTON_RSTICK_DOWN 28
#define JOY_BUTTON_RTRIGGER 29
#define JOY_RAW_AXES ((MAX_JOYSTICK_BUTTON - BINDING_FIRST_AXIS) / 2)     // Axes of other joysticks that count as buttons
#define JOY_RAW_AXIS_PUSH 12000                 // They must move so far from where they rest...


#define MAX_ASCII 128                           // Must be 128
unsigned char key_down[MAX_KEY];                // TRUE if key is held down
unsigned char key_pressed[MAX_KEY];             // TRUE if key was just pressed (updated once per timing cycle)
unsigned char key_unpressed[MAX_KEY];           // TRUE if key was just released (updated once per timing cycle)
unsigned char window_key_pressed[MAX_KEY];      // TRUE if key was just pressed (updated once per display)
unsigned char player_device_edge_pressed[MAX_LOCAL_PLAYER];    // Buttons the device pressed this frame (bits 0-3, bit 4 items)
unsigned char player_device_edge_unpressed[MAX_LOCAL_PLAYER];  // Buttons the device let go this frame (bits 0-3)
unsigned char key_buffer[MAX_KEY_BUFFER];       // For reading keyboard strings
unsigned char key_buffer_read;                  // FIFO read position
unsigned char key_buffer_write;                 // FIFO write position
unsigned char key_shift[MAX_ASCII];             // Convert an SDLK_ to ASCII caps
unsigned short last_key_pressed = 0;            // The sdlk value of the last key pressed...
unsigned short last_btn_pressed = 0;


#define BUTTON1    1
#define BUTTON2    2
#define BUTTON3    3
unsigned char* mouse_last_click_object;         // Pointer to data of object last clicked on...
char mouse_text[MAX_STRING_SIZE];               // The alternate text...  Tool tips...
char mouse_text_timer;                          // For names of mouse-over'd characters/items
float mouse_x;                                  // Left/Right cursor position, 0-399.99
float mouse_y;                                  // Up/Down cursor position, 0-299.99
float mouse_last_x;                             // Last Left/Right cursor position, 0-399.99
float mouse_last_y;                             // Last Up/Down cursor position, 0-299.99
float mouse_character_distance;                 // Distance from highlighted character (for finding nearest)
unsigned short mouse_idle_timer = 0;            // Time mouse has been unmoved...
unsigned char mouse_alpha = 255;                // Mouse transparency...
unsigned char mouse_down[MAX_MOUSE_BUTTON];     // Current button states for the mouse
unsigned char mouse_pressed[MAX_MOUSE_BUTTON];  // Button clicks...  like mouse_button
unsigned char mouse_unpressed[MAX_MOUSE_BUTTON];// Button releases...  ditto
unsigned char* mouse_last_object;               // Window the mouse cursor was last over
unsigned short mouse_last_item;                 // Last input item from that window...
unsigned char* mouse_current_object;            // Window the mouse cursor is currently over
unsigned short mouse_current_item;              // Current input item from that window...
unsigned char* last_input_object = NULL;        // For WindowInput()
unsigned short last_input_item = NO_ITEM;       // For WindowInput()
unsigned char  last_input_mouse = 0;            // For WindowInput()
signed int last_input_cursor_pos = 0;           // For WindowInput()
unsigned char mouse_draw = TRUE;                //
unsigned char mouse_camera_active = FALSE;      //


int num_joystick;
void* joystick_structure[MAX_JOYSTICK];         // Used for closing the joysticks...
static SDL_GameController* joystick_controller[MAX_JOYSTICK];  // The same joysticks, for game pads that SDL knows
static int joystick_axis_rest[MAX_JOYSTICK][JOY_RAW_AXES];      // Where the axes of the other joysticks rest (-32768 for a trigger)
int joystick_instance_id_mapping[MAX_JOYSTICK]; // used to map instance id to 0..MAX_JOYSTICK-1 range
unsigned char joystick_button_pressed[MAX_JOYSTICK][MAX_JOYSTICK_BUTTON];
unsigned char joystick_button_unpressed[MAX_JOYSTICK][MAX_JOYSTICK_BUTTON];
unsigned char joystick_button_down[MAX_JOYSTICK][MAX_JOYSTICK_BUTTON];
float joystick_position_xy[MAX_JOYSTICK][5];    // -1.0 to 1.0...


//-------------------------------------------------------------------------------------------

//-----------------------------------------------------------------------------------------------
void input_setup_key_buffer(void)
{
    // <ZZ> This function deletes all data in the key_buffer
    int i;
    key_buffer_read = 0;
    key_buffer_write = 0;
    repeat(i, MAX_KEY_BUFFER)
    {
        key_buffer[i] = 0;
    }
}

//-------------------------------------------------------------------------------------------
void input_setup_key_shift(void)
{
    // <ZZ> This function sets up a lookup table.  The table converts an SDLK_
    //      value into the corresponding ASCII value for a shifted key.
    int i;


    // Fill the table
    repeat(i, MAX_ASCII)
    {
        // Default value
        key_shift[i] = i;
        // Capital letters
        if(i >= 'a' && i <= 'z')
        {
            key_shift[i] = i - 'a' + 'A';
        }
    }
    // Shifted numbers
    key_shift['0'] = ')';
    key_shift['1'] = '!';
    key_shift['2'] = '@';
    key_shift['3'] = '#';
    key_shift['4'] = '$';
    key_shift['5'] = '%';
    key_shift['6'] = '^';
    key_shift['7'] = '&';
    key_shift['8'] = '*';
    key_shift['9'] = '(';
    // Other symbols
    key_shift['`'] = '~';
    key_shift['-'] = '_';
    key_shift['='] = '+';
    key_shift['['] = '{';
    key_shift[']'] = '}';
    key_shift[';'] = ':';
    key_shift[','] = '<';
    key_shift['.'] = '>';
    key_shift['/'] = '?';
    key_shift['\''] = '\"';
    key_shift['\\'] = '|';
}

//-------------------------------------------------------------------------------------------
void input_free_joysticks(void)
{
    // <ZZ> This function should be called automatically when the program ends...  Just
    //      silly SDL stuff to free up memory.
    int i;

    repeat(i, MAX_JOYSTICK)
    {
        if(joystick_controller[i] != NULL)
        {
            SDL_GameControllerClose(joystick_controller[i]);
        }
        else if(joystick_structure[i] != NULL)
        {
            SDL_JoystickClose(joystick_structure[i]);
        }
        joystick_controller[i] = NULL;
        joystick_structure[i] = NULL;
    }
}

//-------------------------------------------------------------------------------------------
static void input_open_joysticks(void)
{
    // <ZZ> Opens every joystick, after clearing their state...  Game pads that SDL knows
    //      are opened as game controllers, so that their buttons and sticks have the same
    //      numbers whatever order the pad itself reports them in (see input_controller_button).
    //      Other joysticks, and the touch screen's, give their own numbers, and the ways of
    //      their axes count as buttons (see input_raw_axis).
    int i, j, axis;
    Sint16 rest;
    char guid[33];
    SDL_GameControllerType type;

    input_free_joysticks();
    repeat(i, MAX_JOYSTICK)
    {
        joystick_instance_id_mapping[i] = -1;
        joystick_position_xy[i][X] = 0.0f;
        joystick_position_xy[i][Y] = 0.0f;
        repeat(j, MAX_JOYSTICK_BUTTON)
        {
            joystick_button_pressed[i][j] = FALSE;
            joystick_button_unpressed[i][j] = FALSE;
            joystick_button_down[i][j] = FALSE;
        }
        if(i < BINDING_JOYSTICKS) binding_joystick_style[i] = BINDING_STYLE_NUMBERS;
    }

    num_joystick = 0;
    log_message("INFO:   Turning on %d joysticks...", SDL_NumJoysticks());
    repeat(j, SDL_NumJoysticks())
    {
        if(num_joystick >= MAX_JOYSTICK) break;
        if(testhook_hide_joystick(j)) continue;
        i = num_joystick;
        if(SDL_IsGameController(j) && !touch_owns_joystick(SDL_JoystickGetDeviceInstanceID(j)))
        {
            joystick_controller[i] = SDL_GameControllerOpen(j);
        }
        if(joystick_controller[i] != NULL)
        {
            joystick_structure[i] = SDL_GameControllerGetJoystick(joystick_controller[i]);
            type = SDL_GameControllerGetType(joystick_controller[i]);
            if(i < BINDING_JOYSTICKS)
            {
                binding_joystick_style[i] = (type == SDL_CONTROLLER_TYPE_PS3 || type == SDL_CONTROLLER_TYPE_PS4 ||
                                             type == SDL_CONTROLLER_TYPE_PS5) ? BINDING_STYLE_PLAYSTATION : BINDING_STYLE_XBOX;
            }
        }
        else
        {
            joystick_structure[i] = SDL_JoystickOpen(j);
            repeat(axis, JOY_RAW_AXES)
            {
                rest = 0;
                if(joystick_structure[i] && axis < SDL_JoystickNumAxes(joystick_structure[i]))
                {
                    SDL_JoystickGetAxisInitialState(joystick_structure[i], axis, &rest);
                }
                joystick_axis_rest[i][axis] = rest;
            }
        }
        if(joystick_structure[i] == NULL)
        {
            log_message("INFO:     %d...  couldn't be opened: %s", j, SDL_GetError());
            continue;
        }
        joystick_instance_id_mapping[i] = SDL_JoystickInstanceID(joystick_structure[i]);
        // The GUID is what a mapping in GAMEPADS.TXT starts with...
        SDL_JoystickGetGUIDString(SDL_JoystickGetGUID(joystick_structure[i]), guid, sizeof(guid));
        log_message("INFO:     %d...  %s%s, GUID %s", i, SDL_JoystickName(joystick_structure[i]),
                    joystick_controller[i] ? " (game pad)" : (touch_owns_joystick(joystick_instance_id_mapping[i]) ? " (touch screen)" : ""), guid);
        num_joystick++;
    }
}

//-------------------------------------------------------------------------------------------
static void input_load_pad_mappings(void)
{
    // <ZZ> Tells SDL which axis and button of more game pads is which:  the mappings in
    //      GAMEPADS.DAT (SDL_GameControllerDB), then the player's own GAMEPADS.TXT in the
    //      .soulfu folder, which win...
    unsigned char* index;
    unsigned char* data;
    char* path;
    FILE* file;
    char line[1024];
    char* found;
    int count;

    index = sdf_find_filetype("GAMEPADS", SDF_FILE_IS_DAT);
    data = index ? sdf_index_get_data(index) : NULL;
    if(data)
    {
        count = SDL_GameControllerAddMappingsFromRW(SDL_RWFromConstMem(data, (int) (sdf_read_unsigned_int(index+4) & 0x00FFFFFF)), 1);
        log_message("INFO:   Read %d game pad mappings from GAMEPADS.DAT", count);
    }
    // SDL reads only the lines of a file that name a platform, so the player's file is read
    // here:  a mapping for another platform is left out, one without a platform is taken...
    path = get_path_from_home("GAMEPADS.TXT");
    file = path ? fopen(path, "r") : NULL;
    if(file)
    {
        count = 0;
        while(fgets(line, sizeof(line), file))
        {
            line[strcspn(line, "\r\n")] = 0;
            if(line[0] == 0 || line[0] == '#') continue;
            found = strstr(line, "platform:");
            if(found)
            {
                found += 9;
                if(strncmp(found, SDL_GetPlatform(), strlen(SDL_GetPlatform())) != 0) continue;
                found += strlen(SDL_GetPlatform());
                if(*found != ',' && *found != 0) continue;
            }
            if(SDL_GameControllerAddMapping(line) >= 0) count++;
            else log_message("INFO:   Bad game pad mapping in %s: %s", path, SDL_GetError());
        }
        fclose(file);
        log_message("INFO:   Read %d game pad mappings from %s", count, path);
    }
}

//-------------------------------------------------------------------------------------------
static void input_joystick_button(int joystick, int button, unsigned char down)
{
    // <ZZ> A button of a joystick (or a direction of a stick, or a trigger, that counts as
    //      one) is down or up now...
    if(joystick < 0 || joystick >= MAX_JOYSTICK || button <= 0 || button >= MAX_JOYSTICK_BUTTON) return;
    if(down && !joystick_button_down[joystick][button])
    {
        joystick_button_pressed[joystick][button] = TRUE;
        joystick_button_down[joystick][button] = TRUE;
        last_btn_pressed = button;
    }
    else if(!down && joystick_button_down[joystick][button])
    {
        joystick_button_unpressed[joystick][button] = TRUE;
        joystick_button_down[joystick][button] = FALSE;
    }
}

//-------------------------------------------------------------------------------------------
static float input_stick_position(int value)
{
    // <ZZ> An axis of a stick from SDL, as -1.0 to 1.0, with the middle ignored...
    if(value < -JOY_TOLERANCE) return (value+JOY_TOLERANCE)/(32768.0f-JOY_TOLERANCE);
    if(value > JOY_TOLERANCE) return (value-JOY_TOLERANCE)/(32768.0f-JOY_TOLERANCE);
    return 0.0f;
}

//-------------------------------------------------------------------------------------------
static void input_raw_axis(int joystick, int axis, int value)
{
    // <ZZ> An axis of a joystick that SDL doesn't know as a game pad moved...  The first two
    //      move, as they're a stick's nearly always.  Each way of the others is a button, from
    //      where the axis rests:  a trigger rests at one end, so it's pushed only one way...
    int from;

    if(joystick < 0 || joystick >= MAX_JOYSTICK || axis < 0) return;
    if(axis == 0) joystick_position_xy[joystick][X] = input_stick_position(value);
    else if(axis == 1) joystick_position_xy[joystick][Y] = input_stick_position(value);
    else if(axis < JOY_RAW_AXES)
    {
        from = value - joystick_axis_rest[joystick][axis];
        input_joystick_button(joystick, BINDING_FIRST_AXIS + axis*2, from < -JOY_RAW_AXIS_PUSH);
        input_joystick_button(joystick, BINDING_FIRST_AXIS + axis*2 + 1, from > JOY_RAW_AXIS_PUSH);
    }
}

//-------------------------------------------------------------------------------------------
static int input_controller_button(int button)
{
    // <ZZ> The number of a game controller's button, as the bindings use them.  The same as
    //      an Xbox pad's numbers from SDL's joystick functions on Linux had before, so that
    //      bindings saved then still work:  A B X Y are 1-4, the shoulders 5 and 6...
    switch(button)
    {
        case SDL_CONTROLLER_BUTTON_A:               return 1;
        case SDL_CONTROLLER_BUTTON_B:               return 2;
        case SDL_CONTROLLER_BUTTON_X:               return 3;
        case SDL_CONTROLLER_BUTTON_Y:               return 4;
        case SDL_CONTROLLER_BUTTON_LEFTSHOULDER:    return 5;
        case SDL_CONTROLLER_BUTTON_RIGHTSHOULDER:   return 6;
        case SDL_CONTROLLER_BUTTON_BACK:            return 7;
        case SDL_CONTROLLER_BUTTON_START:           return 8;
        case SDL_CONTROLLER_BUTTON_GUIDE:           return 9;
        case SDL_CONTROLLER_BUTTON_LEFTSTICK:       return 10;
        case SDL_CONTROLLER_BUTTON_RIGHTSTICK:      return 11;
        case SDL_CONTROLLER_BUTTON_MISC1:           return 12;
        case SDL_CONTROLLER_BUTTON_PADDLE1:         return 13;
        case SDL_CONTROLLER_BUTTON_PADDLE2:         return 14;
        case SDL_CONTROLLER_BUTTON_PADDLE3:         return 15;
        case SDL_CONTROLLER_BUTTON_PADDLE4:         return 16;
        case SDL_CONTROLLER_BUTTON_TOUCHPAD:        return 17;
        case SDL_CONTROLLER_BUTTON_DPAD_UP:         return JOY_BUTTON_DPAD_UP;
        case SDL_CONTROLLER_BUTTON_DPAD_DOWN:       return JOY_BUTTON_DPAD_DOWN;
        case SDL_CONTROLLER_BUTTON_DPAD_LEFT:       return JOY_BUTTON_DPAD_LEFT;
        case SDL_CONTROLLER_BUTTON_DPAD_RIGHT:      return JOY_BUTTON_DPAD_RIGHT;
    }
    return 0;
}

//-------------------------------------------------------------------------------------------
int input_map_joystick_instance_id(int instance_id)
{
    // converts joystick instance_id (for example from joystick events)
    // to the range 0..MAX_JOYSTICK-1
    int i;

    repeat(i, MAX_JOYSTICK)
    {
        if (joystick_instance_id_mapping[i] == instance_id)
            return i;
    }
    return MAX_JOYSTICK;    // outside the valid range
}

//-------------------------------------------------------------------------------------------
void input_update_mouse(void)
{
    // <ZZ> This function does the part of input_update() for the mouse and the windows...  The
    //      host of a network game needs it for the other players' mice too.
    unsigned short i;


    // For WindowInput()...  Clicking outside the input box unsets it...
    if(mouse_pressed[BUTTON0])
    {
        if(mouse_current_object != last_input_object || mouse_current_item != last_input_item)
        {
            last_input_object = NULL;
            last_input_item = NO_ITEM;
        }
    }
    if(input_active > 0)
    {
        input_active--;
    }
    if(mouse_idle_timer < 65535)
    {
        mouse_idle_timer++;
    }


    // For all the window functions...
    if(mouse_pressed[BUTTON0])
    {
        mouse_last_click_object=mouse_current_object;
    }
    mouse_last_object = mouse_current_object;
    mouse_last_item = mouse_current_item;
    mouse_current_object = NULL;
    mouse_current_item = NO_ITEM;
    mouse_last_x = mouse_x;
    mouse_last_y = mouse_y;
    if(mouse_character_distance > 999999.0f)
    {
        i = mouse_text_timer;
        i -= main_frame_skip;
        if(i > 255) { mouse_text_timer = 0; }
        else { mouse_text_timer = (unsigned char) i; }
    }
    mouse_character_distance = 1000000.0f;
    repeat(i, MAX_MOUSE_BUTTON)
    {
        mouse_pressed[i] = 0;
        mouse_unpressed[i] = 0;
    }
}

//-------------------------------------------------------------------------------------------
void input_update(void)
{
    // <ZZ> This function helps in doing the mouse/window interface & stuff...
    unsigned short i, j, button;
    unsigned short joystick;


    input_update_mouse();


    // For player controls...
    repeat(i, MAX_LOCAL_PLAYER)
    {
        player_device_inventory_toggle[i] = FALSE;
        player_device_edge_pressed[i] = 0;
        player_device_edge_unpressed[i] = 0;
        if(player_device_type[i] == PLAYER_DEVICE_REMOTE)
        {
            // A network player: network_update() sets its stick and buttons as input arrives,
            // and keeps the items button held state...
        }
        else if(PLAYER_DEVICE_IS_JOYSTICK(player_device_type[i]))
        {
            player_device_inventory_down[i] = FALSE;
            // Joystick controls...
            joystick = (player_device_type[i]-2) & (MAX_JOYSTICK-1);
            player_device_xy[i][X] = joystick_position_xy[joystick][X];
            player_device_xy[i][Y] = joystick_position_xy[joystick][Y];


            // Fill in button presses...  Only set 'em (don't unset 'em here...  unset when used...)
            // buttons: LEFT, RIGHT, SPECIAL1, SPECIAL2...
            repeat(j, 4)
            {
                button = player_device_button[i][j];
                player_device_button_pressed[i][j] = FALSE;
                player_device_button_unpressed[i][j] = FALSE;
                if(button < MAX_JOYSTICK_BUTTON)
                {
                    player_device_button_pressed[i][j] |= joystick_button_pressed[joystick][button];
                    if(joystick_button_pressed[joystick][button] && player_device_button_unpressed[i][j])
                    {
                        player_device_button_unpressed[i][j] = FALSE;
                    }
                    player_device_button_unpressed[i][j] |= joystick_button_unpressed[joystick][button];
                    player_device_edge_pressed[i] |= (joystick_button_pressed[joystick][button] ? 1 : 0) << j;
                    player_device_edge_unpressed[i] |= (joystick_button_unpressed[joystick][button] ? 1 : 0) << j;
                }
            }
            button = player_device_button[i][PLAYER_DEVICE_BUTTON_ITEMS];
            if(button < MAX_JOYSTICK_BUTTON)
            {
                player_device_inventory_toggle[i] = joystick_button_pressed[joystick][button];
                player_device_inventory_down[i] = joystick_button_down[joystick][button];
                player_device_edge_pressed[i] |= (player_device_inventory_toggle[i] ? 16 : 0);
            }
        }
        else
        {
            player_device_inventory_down[i] = FALSE;
            player_device_xy[i][X] = 0.0f;
            player_device_xy[i][Y] = 0.0f;
            if(player_device_type[i] == 1)
            {
                if(global_block_keyboard_timer > 0 || input_active > 0)
                {
                    // Keyboard controls don't work right now...  (Rogue book window is open or typing in a message window...)
                    repeat(j, 4)
                    {
                        player_device_button_unpressed[i][j] = FALSE;
                        if(player_device_button_pressed[i][j])
                        {
                            player_device_button_unpressed[i][j] = TRUE;
                        }
                        player_device_button_pressed[i][j] = FALSE;
                    }
                }
                else
                {
                    // Keyboard controls...
                    if(key_down[player_device_button[i][PLAYER_DEVICE_BUTTON_MOVE_UP] % MAX_KEY])
                    {
                        player_device_xy[i][Y]-=1.0f;
                    }
                    if(key_down[player_device_button[i][PLAYER_DEVICE_BUTTON_MOVE_DOWN] % MAX_KEY])
                    {
                        player_device_xy[i][Y]+=1.0f;
                    }
                    if(key_down[player_device_button[i][PLAYER_DEVICE_BUTTON_MOVE_LEFT] % MAX_KEY])
                    {
                        player_device_xy[i][X]-=1.0f;
                    }
                    if(key_down[player_device_button[i][PLAYER_DEVICE_BUTTON_MOVE_RIGHT] % MAX_KEY])
                    {
                        player_device_xy[i][X]+=1.0f;
                    }


                    // Button presses...
                    repeat(j, 4)
                    {
                        button = player_device_button[i][j] % MAX_KEY;
                        player_device_button_pressed[i][j] |= key_pressed[button];
                        if(key_pressed[button] && player_device_button_unpressed[i][j])
                        {
                            player_device_button_unpressed[i][j] = FALSE;
                        }
                        player_device_button_unpressed[i][j] |= key_unpressed[button];
                        player_device_edge_pressed[i] |= (key_pressed[button] ? 1 : 0) << j;
                        player_device_edge_unpressed[i] |= (key_unpressed[button] ? 1 : 0) << j;
                    }
                    button = player_device_button[i][PLAYER_DEVICE_BUTTON_ITEMS] % MAX_KEY;
                    player_device_inventory_toggle[i] = key_pressed[button];
                    player_device_inventory_down[i] = key_down[button];
                    player_device_edge_pressed[i] |= (player_device_inventory_toggle[i] ? 16 : 0);
                }
            }
        }
        player_device_button_pressed_copy[i][0] = player_device_button_pressed[i][0];
        player_device_button_pressed_copy[i][1] = player_device_button_pressed[i][1];
        player_device_button_pressed_copy[i][2] = player_device_button_pressed[i][2];
        player_device_button_pressed_copy[i][3] = player_device_button_pressed[i][3];
    }


    // Block keyboard input for players...
    if(global_block_keyboard_timer > 0)
    {
        global_block_keyboard_timer--;
    }
}

//-------------------------------------------------------------------------------------------
void input_setup(void)
{
    // <ZZ> This function sets up all of our Human Interface Devices...
    int i, j;


    // Setup keyboard information
    repeat(i, MAX_KEY)
    {
        key_down[i] = FALSE;
        key_pressed[i] = FALSE;
        key_unpressed[i] = FALSE;
        window_key_pressed[i] = FALSE;
    }
    input_setup_key_buffer();
    input_setup_key_shift();


    // Setup mouse information
    mouse_last_click_object = NULL;
    mouse_x = virtual_x / 2;
    mouse_y = virtual_y / 2;
    if(main_window) SDL_WarpMouseInWindow(main_window, screen_x / 2, screen_y / 2);  // The cursor starts where the pointer is
    repeat(i, MAX_MOUSE_BUTTON)
    {
        mouse_down[i] = 0;
        mouse_pressed[i] = 0;
        mouse_unpressed[i] = 0;
    }
    mouse_current_object = NULL;
    mouse_current_item = NO_ITEM;
    mouse_last_object = NULL;
    mouse_last_item = NO_ITEM;
    mouse_text[0] = 0;
    mouse_idle_timer = 0;
    mouse_alpha = 255;


    // Turn on the joysticks
    repeat(i, MAX_JOYSTICK)
    {
        joystick_structure[i] = NULL;
        joystick_controller[i] = NULL;
    }
    SDL_JoystickEventState(SDL_ENABLE);
    SDL_GameControllerEventState(SDL_ENABLE);
    touch_setup();  // The touch screen's virtual joystick, if there is a touch screen...
    testhook_attach_pad();
    input_load_pad_mappings();
    input_open_joysticks();
    atexit(input_free_joysticks);

    // Turn off all of the player devices...
    repeat(i, MAX_LOCAL_PLAYER)
    {
        player_device_type[i] = PLAYER_DEVICE_NONE;
        player_device_inventory_toggle[i] = FALSE;
        player_device_inventory_down[i] = FALSE;
        player_device_controls_active[i] = TRUE;
        local_player_character[i] = MAX_CHARACTER;
    }
}

//-------------------------------------------------------------------------------------------
unsigned char input_read_key_buffer(void)
{
    // <ZZ> This function returns the next character in the key_buffer, or 0 if there is
    //      is no data
    unsigned char returnvalue;


    // Is there data?
    returnvalue = 0;
    if(key_buffer_read != key_buffer_write)
    {
        returnvalue = key_buffer[key_buffer_read];
        key_buffer_read++;
    }
    return returnvalue;
}

//-------------------------------------------------------------------------------------------
void input_write_key_buffer(unsigned char keytowrite)
{
    // <ZZ> This function adds a character to the key_buffer
    key_buffer_write++;
    if(key_buffer_read == key_buffer_write)
    {
        // Wasn't room in the buffer, so back up
        key_buffer_write--;
    }
    else
    {
        // Tested okay, so backup and add the key
        key_buffer_write--;
        key_buffer[key_buffer_write] = keytowrite;
        key_buffer_write++;
    }
}

//-------------------------------------------------------------------------------------------
void input_reset_window_key_pressed(void)
{
    // <ZZ> This function clears out all of the keypresses for windows
    int i;


    // Unpress all of the keys
    repeat(i, MAX_KEY)
    {
        window_key_pressed[i] = FALSE;
    }
}


#ifndef X
#endif

//-----------------------------------------------------------------------------------------------
void input_read(void)
{
    // <ZZ> This function asks SDL what's happening, and translates that into something more
    //      useful.  It fills up lots of input arrays...  This new version will hopefully
    //      not have the same trouble with stuck keys...
    SDL_Event event;
    unsigned char button_state, button_down;
    unsigned short i, j, num_keys;
    SDL_Scancode key;
    const unsigned char* key_state;
    int temp;



    // Unpress all of the keys
    repeat(i, MAX_KEY)
    {
        key_pressed[i] = FALSE;
        key_unpressed[i] = FALSE;
    }


    // Unpress all of the joystick buttons...
    repeat(i, num_joystick)
    {
        repeat(j, MAX_JOYSTICK_BUTTON)
        {
            joystick_button_pressed[i][j] = FALSE;
            joystick_button_unpressed[i][j] = FALSE;
        }
    }



    // A slot of the Controls window stops listening once the window is gone...
    binding_frame();


    // A finger that went down last frame becomes a click or a camera drag...
    touch_frame();


    // Handle events that we've gotten since last update...
    while(SDL_PollEvent(&event))
    {
        switch(event.type)
        {
            case SDL_KEYDOWN:
                if(event.key.keysym.sym == SDLK_AC_BACK) {
                    SDL_Event escEvent;
                    SDL_memset(&escEvent, 0, sizeof(escEvent)); // Clear memory

                    escEvent.type = SDL_KEYDOWN;
                    escEvent.key.type = SDL_KEYDOWN;
                    escEvent.key.state = SDL_PRESSED;
                    escEvent.key.repeat = 0;
                    escEvent.key.keysym.sym = SDLK_ESCAPE;
                    escEvent.key.keysym.scancode = SDL_SCANCODE_ESCAPE;

                    // Push the simulated keydown event to SDL's event queue
                    SDL_PushEvent(&escEvent);
                    break;
                }
                key = (unsigned short) event.key.keysym.scancode;
                if(key < MAX_KEY)
                {
                    if(!key_down[key] && binding_take_key(key))
                    {
                        // The Controls window took it for a binding...
                        key_down[key] = TRUE;
                        break;
                    }
                    if(!key_down[key])
                    {
                        key_down[key] = TRUE;
                        key_pressed[key] = TRUE;
                        window_key_pressed[key] = TRUE;


                        // Remember the key...
                        last_key_pressed = key;
                    }


                    // If it's an ASCII character, add it to the key_buffer...
                    SDL_Keycode kc = SDL_GetKeyFromScancode(key);
                    if((kc < MAX_ASCII && kc >= ' ') || kc == SDLK_BACKSPACE || kc == SDLK_RETURN)
                    {
                        if(event.key.keysym.mod & (KMOD_LSHIFT | KMOD_RSHIFT))
                        {
                            // Write a shifted character
                            input_write_key_buffer(key_shift[kc]);
                        }
                        else
                        {
                            // Write a lowercase character
                            input_write_key_buffer((unsigned char) kc);
                        }
                    }
//                    if(key == SDLK_ESCAPE)
//                    {
//                        quitgame = TRUE;
//                        log_message("INFO:   Escape key pressed...");
//                    }
                }
                break;
            case SDL_KEYUP:
                key = (unsigned short) event.key.keysym.scancode;
                if(key < MAX_KEY)
                {
                    if(key_down[key])
                    {
                        key_down[key] = FALSE;
                        key_unpressed[key] = TRUE;
                    }
                }
                break;
            case SDL_QUIT:
                quitgame = TRUE;
                break;
            case SDL_WINDOWEVENT:
                if(event.window.event == SDL_WINDOWEVENT_RESIZED)
                {
                    display_handle_resize(event.window.data1, event.window.data2);
                }
                break;
            case SDL_MOUSEMOTION:
                if(event.motion.which == SDL_TOUCH_MOUSEID) break;  // Touches are handled by touch.c
                mouse_idle_timer = 0;
                // Where the system's pointer is, also in fullscreen:  adding up its motion
                // left the cursor short of the edges once the pointer had reached one...
                mouse_x = event.motion.x * virtual_x / screen_x;
                mouse_y = event.motion.y * virtual_y / screen_y;
                clip(0.0f, mouse_x, virtual_x);
                clip(0.0f, mouse_y, virtual_y);
                break;
            case SDL_JOYAXISMOTION:
                // Joysticks that SDL doesn't know as game pads...
                if(touch_owns_joystick(event.jaxis.which)) break;  // touch.c sets its state itself
                i = input_map_joystick_instance_id(event.jaxis.which);
                if(i >= MAX_JOYSTICK || joystick_controller[i]) break;
                input_raw_axis(i, event.jaxis.axis, event.jaxis.value);
                break;
            case SDL_JOYBUTTONUP:
            case SDL_JOYBUTTONDOWN:
                if(touch_owns_joystick(event.jbutton.which)) break;  // touch.c sets its state itself
                i = input_map_joystick_instance_id(event.jbutton.which);
                if(i >= MAX_JOYSTICK || joystick_controller[i]) break;
                if(event.jbutton.button+1 < JOY_BUTTON_DPAD_UP) input_joystick_button(i, event.jbutton.button+1, event.type == SDL_JOYBUTTONDOWN);
                break;
            case SDL_JOYHATMOTION:
                if(touch_owns_joystick(event.jhat.which)) break;  // touch.c sets its state itself
                i = input_map_joystick_instance_id(event.jhat.which);
                if(i >= MAX_JOYSTICK || joystick_controller[i] || event.jhat.hat != 0) break;
                input_joystick_button(i, JOY_BUTTON_DPAD_UP, (event.jhat.value & SDL_HAT_UP) != 0);
                input_joystick_button(i, JOY_BUTTON_DPAD_DOWN, (event.jhat.value & SDL_HAT_DOWN) != 0);
                input_joystick_button(i, JOY_BUTTON_DPAD_LEFT, (event.jhat.value & SDL_HAT_LEFT) != 0);
                input_joystick_button(i, JOY_BUTTON_DPAD_RIGHT, (event.jhat.value & SDL_HAT_RIGHT) != 0);
                break;
            case SDL_CONTROLLERAXISMOTION:
                // Game pads that SDL knows:  the same numbers for every pad...
                if(touch_owns_joystick(event.caxis.which)) break;
                i = input_map_joystick_instance_id(event.caxis.which);
                if(i >= MAX_JOYSTICK || !joystick_controller[i]) break;
                switch(event.caxis.axis)
                {
                    case SDL_CONTROLLER_AXIS_LEFTX:  joystick_position_xy[i][X] = input_stick_position(event.caxis.value);  break;
                    case SDL_CONTROLLER_AXIS_LEFTY:  joystick_position_xy[i][Y] = input_stick_position(event.caxis.value);  break;
                    case SDL_CONTROLLER_AXIS_TRIGGERLEFT:  input_joystick_button(i, JOY_BUTTON_LTRIGGER, event.caxis.value > TRIGGER_THRESHOLD);  break;
                    case SDL_CONTROLLER_AXIS_TRIGGERRIGHT:  input_joystick_button(i, JOY_BUTTON_RTRIGGER, event.caxis.value > TRIGGER_THRESHOLD);  break;
                    case SDL_CONTROLLER_AXIS_RIGHTX:
                        input_joystick_button(i, JOY_BUTTON_RSTICK_LEFT, event.caxis.value < -JOY_TOLERANCE);
                        input_joystick_button(i, JOY_BUTTON_RSTICK_RIGHT, event.caxis.value > JOY_TOLERANCE);
                        break;
                    case SDL_CONTROLLER_AXIS_RIGHTY:
                        input_joystick_button(i, JOY_BUTTON_RSTICK_UP, event.caxis.value < -JOY_TOLERANCE);
                        input_joystick_button(i, JOY_BUTTON_RSTICK_DOWN, event.caxis.value > JOY_TOLERANCE);
                        break;
                }
                break;
            case SDL_CONTROLLERBUTTONUP:
            case SDL_CONTROLLERBUTTONDOWN:
                if(touch_owns_joystick(event.cbutton.which)) break;
                i = input_map_joystick_instance_id(event.cbutton.which);
                if(i >= MAX_JOYSTICK || !joystick_controller[i]) break;
                input_joystick_button(i, input_controller_button(event.cbutton.button), event.type == SDL_CONTROLLERBUTTONDOWN);
                break;
            case SDL_JOYDEVICEADDED:
            case SDL_JOYDEVICEREMOVED:
                // refresh joystick mapping
                input_open_joysticks();
                break;

            case SDL_FINGERDOWN:
            case SDL_FINGERMOTION:
            case SDL_FINGERUP:
                touch_event(&event);
                break;

            case SDL_MOUSEBUTTONUP:
                if(event.button.which == SDL_TOUCH_MOUSEID) break;
                mouse_idle_timer = 0;
                i = (event.button.button-1);
                if(i < MAX_MOUSE_BUTTON)
                {
                    if(mouse_down[i])
                    {
                        mouse_unpressed[i] = TRUE;
                        mouse_down[i] = FALSE;
                    }
                }
                break;
            case SDL_MOUSEBUTTONDOWN:
                if(event.button.which == SDL_TOUCH_MOUSEID) break;
                mouse_idle_timer = 0;
                i = (event.button.button-1);
                if(i < MAX_MOUSE_BUTTON)
                {
                    if(mouse_draw)
                    {
                        if(!mouse_down[i])
                        {
                            mouse_pressed[i] = TRUE;
                            mouse_down[i] = TRUE;
                        }
                    }
                }
                break;
            default:
                break;
        }
    }


    // A button of the joystick that a slot of the Controls window listens for goes there,
    // and nothing else sees it...
    temp = binding_listening_joystick();
    if(temp >= 0 && temp < MAX_JOYSTICK)
    {
        repeat(j, MAX_JOYSTICK_BUTTON)
        {
            if(joystick_button_pressed[temp][j] && binding_take_button(temp, j))
            {
                joystick_button_pressed[temp][j] = FALSE;
                break;
            }
        }
    }


    // Do a device state check on the keyboard every 16 drawn frames to make sure our
    // information is accurate (just in case we still get a stuck key)...
    if((main_video_frame & 15) == 0)
    {
        key_state = SDL_GetKeyboardState(&temp);
        num_keys = (unsigned short) temp;
        if(num_keys > MAX_KEY)
        {
            // Shouldn't happen...
            num_keys = MAX_KEY;
        }
        repeat(key, num_keys)
        {
            // Keys held by a test script aren't down on the real keyboard...
            if(key_state[key] != key_down[key] && !testhook_key_held(key))
            {
                if(key_state[key] && binding_take_key(key))
                {
                    // The Controls window took it for a binding...
                }
                else if(key_state[key])
                {
                    // Key is newly pressed...
                    key_pressed[key] = TRUE;
                    window_key_pressed[key] = TRUE;
                    last_key_pressed = key;
                }
                else
                {
                    // Key was just let up...
                    key_unpressed[key] = TRUE;
                }
                key_down[key] = key_state[key];
            }
        }
    }


    // Do a device state check on the mouse every 16 drawn frames to make sure our
    // information is accurate (just in case we still get a stuck button)...  Not while
    // a finger or a test script holds the button...
    if((main_video_frame & 15) == 8 && !touch_pointer_active() && !testhook_mouse_held())
    {
        button_state = SDL_GetMouseState(NULL, NULL);
        repeat(i, MAX_MOUSE_BUTTON)
        {
            button_down = (button_state >> i) & 1;
            if(button_down != mouse_down[i])
            {
                if(button_down)
                {
                    if(mouse_draw)
                    {
                        // Mouse button is newly pressed...
                        mouse_pressed[i] = TRUE;
                    }
                }
                else
                {
                    // Mouse button was just let up...
                    mouse_unpressed[i] = TRUE;
                }
                mouse_down[i] = button_down;
            }
        }
    }
}


//-------------------------------------------------------------------------------------------
/* <ZZ> Old input_read() with stuck keys
void input_read(void)
{
    // <ZZ> This function asks SDL what's happening, and translates that into something more
    //      useful.  It fills up lots of input arrays...
    SDL_Event event;
    int i, j, num_event;



    // Unpress all of the keys
    repeat(i, MAX_KEY)
    {
        key_pressed[i] = FALSE;
        key_unpressed[i] = FALSE;
    }


    // Unpress all of the joystick buttons...
    repeat(i, num_joystick)
    {
        repeat(j, MAX_JOYSTICK_BUTTON)
        {
            joystick_button_pressed[i][j] = FALSE;
            joystick_button_unpressed[i][j] = FALSE;
        }
    }


    // Handle events that we've gotten since last update...
    while(SDL_PollEvent(&event))
    {
        switch(event.type)
        {
            case SDL_KEYDOWN:
                key_down[event.key.keysym.sym] = TRUE;
                key_pressed[event.key.keysym.sym] = TRUE;
                window_key_pressed[event.key.keysym.sym] = TRUE;


                // Remember the key...
                last_key_pressed = (unsigned short) event.key.keysym.sym;


                // If it's an ASCII character, add it to the key_buffer...
                if((event.key.keysym.sym < MAX_ASCII && event.key.keysym.sym >= ' ') || event.key.keysym.sym == SDLK_BACKSPACE || event.key.keysym.sym == SDLK_RETURN)
                {
                    if(event.key.keysym.mod & (KMOD_LSHIFT | KMOD_RSHIFT))
                    {
                        // Write a shifted character
                        input_write_key_buffer(key_shift[(unsigned char) event.key.keysym.sym]);
                    }
                    else
                    {
                        // Write a lowercase character
                        input_write_key_buffer((unsigned char) event.key.keysym.sym);
                    }
                }
// !!!BAD!!!
// !!!BAD!!!
// !!!BAD!!!
//                #ifdef DEVTOOL
// !!!BAD!!!
// !!!BAD!!!
// !!!BAD!!!
                    if(event.key.keysym.sym == SDLK_ESCAPE)
                    {
                        quitgame = TRUE;
                        log_message("INFO:   Escape key pressed (DEVTOOL only)");
                    }
// !!!BAD!!!
// !!!BAD!!!
// !!!BAD!!!
//                #endif
// !!!BAD!!!
// !!!BAD!!!
// !!!BAD!!!
                break;
            case SDL_KEYUP:
                key_down[event.key.keysym.sym] = FALSE;
                key_unpressed[event.key.keysym.sym] = TRUE;
                break;
            case SDL_QUIT:
                quitgame = TRUE;
                break;
            case SDL_MOUSEMOTION:
                if(display_full_screen)
                {
                    mouse_x += event.motion.xrel * 0.625f;
                    mouse_y += event.motion.yrel * 0.625f;
                    clip(0.0f, mouse_x, 400.0f);
                    clip(0.0f, mouse_y, 300.0f);
                }
                else
                {
                    mouse_x = event.motion.x * 400.0f / screen_x;
                    mouse_y = event.motion.y * 300.0f / screen_y;
                }
                break;
            case SDL_JOYAXISMOTION:
                if(event.jaxis.which < MAX_JOYSTICK)
                {
                    if(event.jaxis.axis == X || event.jaxis.axis == Y)
                    {
                        joystick_position_xy[event.jaxis.which][event.jaxis.axis] = 0.0f;
                        if(event.jaxis.value < -JOY_TOLERANCE)
                        {
                            joystick_position_xy[event.jaxis.which][event.jaxis.axis] = (event.jaxis.value+JOY_TOLERANCE)/(32768.0f-JOY_TOLERANCE);
                        }
                        else if(event.jaxis.value > JOY_TOLERANCE)
                        {
                            joystick_position_xy[event.jaxis.which][event.jaxis.axis] = (event.jaxis.value-JOY_TOLERANCE)/(32768.0f-JOY_TOLERANCE);
                        }
                    }
                }    
                break;
            case SDL_JOYBUTTONUP:
                if(event.jbutton.which < MAX_JOYSTICK)
                {
                    if(event.jbutton.button < MAX_JOYSTICK_BUTTON)
                    {
                        joystick_button_unpressed[event.jbutton.which][event.jbutton.button] = TRUE;
                        joystick_button_down[event.jbutton.which][event.jbutton.button] = FALSE;
                    }
                }
                break;
            case SDL_JOYBUTTONDOWN:
                if(event.jbutton.which < MAX_JOYSTICK)
                {
                    if(event.jbutton.button < MAX_JOYSTICK_BUTTON)
                    {
                        joystick_button_pressed[event.jbutton.which][event.jbutton.button] = TRUE;
                        joystick_button_down[event.jbutton.which][event.jbutton.button] = TRUE;
                    }
                }
                break;
            case SDL_MOUSEBUTTONUP:
            case SDL_MOUSEBUTTONDOWN:
                i = (event.button.button-1);
                if(i < MAX_MOUSE_BUTTON)
                {
                    if(event.button.state == SDL_PRESSED)
                    {
                        if(mouse_draw)
                        {
                            mouse_pressed[i] = TRUE;
                            mouse_down[i] = TRUE;
                        }
                    }
                    if(event.button.state == SDL_RELEASED)
                    {
                        mouse_unpressed[i] = TRUE;
                        mouse_down[i] = FALSE;
                    }
                }
                break;
            default:
                break;
        }
    }
}
*/

//-------------------------------------------------------------------------------------------
void input_camera_controls(void)
{
    // <ZZ> This function allows the players to rotate the camera and zoom in and out...
    signed short off_x, off_y;
    unsigned char count;
    unsigned short i;
    unsigned char joystick;
    unsigned short button;
    SDL_Event event;



    if(play_game_active)
    {
        // Make sure the mouse isn't over a window...
        if(mouse_last_object == NULL)
        {
            // Also that camera control isn't turn'd off...
            if(mouse_camera_active)
            {
                if(mouse_down[BUTTON0] || mouse_down[BUTTON1] || mouse_down[BUTTON2])
                {
                    // Motion...
                    off_x = (signed short) (mouse_x - mouse_last_x);
                    off_y = (signed short) (mouse_y - mouse_last_y);


                    // Keep the mouse in one spot...
                    SDL_WarpMouseInWindow(main_window,
                        (Uint16) (mouse_last_x * screen_x / virtual_x),
                        (Uint16) (mouse_last_y * screen_y / virtual_y));
                    mouse_x = mouse_last_x;
                    mouse_y = mouse_last_y;
                    // Flush out that last mouse event...
                    while(SDL_PollEvent(&event));


                    // Count number of buttons pressed...
                    count = 0;
                    if(mouse_down[BUTTON0]) count++;
                    if(mouse_down[BUTTON1]) count++;
                    if(mouse_down[BUTTON2]) count++;
                    if(mouse_down[BUTTON3]) count++;


                    // Zoom control if two buttons held...
                    if(count > 1)
                    {
                        // Zoom control...
                        camera_to_distance += (off_y*CAMERA_ZOOM_RATE);
                        if(camera_to_distance < MIN_CAMERA_DISTANCE)
                        {
                            camera_to_distance = MIN_CAMERA_DISTANCE;
                        }
                        if(camera_to_distance > MAX_CAMERA_DISTANCE)
                        {
                            camera_to_distance = MAX_CAMERA_DISTANCE;
                        }
                    }
                    else
                    {
                        // Rotational control...
                        camera_rotation_add_xy[X] += (signed int) (off_x * CAMERA_ROTATION_RATE);
                        camera_rotation_add_xy[Y] -= (signed int) (off_y * CAMERA_ROTATION_RATE);
                    }
                }
                else
                {
                    // No buttons down means we're done moving the camera...
                    mouse_camera_active = FALSE;
                }
            }
            else
            {
                // Check for initiation of mouse camera control (clicking on empty area)...
                if(mouse_pressed[BUTTON0] || mouse_pressed[BUTTON1] || mouse_pressed[BUTTON2])
                {
                    // Allow camera movement next time...
                    mouse_camera_active = TRUE;
                }
            }
        }


        // Allow special +/- zoom controls...  Also 7 and 9 on keypad for rotation...
        if(input_active == 0 && global_block_keyboard_timer == 0)
        {
            // Zoom in
            if(key_down[SDL_SCANCODE_KP_PLUS] || key_down[SDL_SCANCODE_EQUALS])
            {
                camera_to_distance -= (CAMERA_ZOOM_RATE*main_frame_skip);
                if(camera_to_distance < MIN_CAMERA_DISTANCE)
                {
                    camera_to_distance = MIN_CAMERA_DISTANCE;
                }
            }


            // Zoom out
            if(key_down[SDL_SCANCODE_KP_MINUS] || key_down[SDL_SCANCODE_MINUS])
            {
                camera_to_distance += (CAMERA_ZOOM_RATE*main_frame_skip);
                if(camera_to_distance > MAX_CAMERA_DISTANCE)
                {
                    camera_to_distance = MAX_CAMERA_DISTANCE;
                }
            }


            // Rotation
            off_x = 0;
            if(key_down[SDL_SCANCODE_KP_7]) { off_x += 3; }
            if(key_down[SDL_SCANCODE_KP_9]) { off_x -= 3; }
            camera_rotation_add_xy[X] += (signed int) (off_x * CAMERA_ROTATION_RATE * main_frame_skip);
        }


        // Allow joystick players to move camera too...
        repeat(i, MAX_LOCAL_PLAYER)
        {
            // Is the player a joystick player?
            if(PLAYER_DEVICE_IS_JOYSTICK(player_device_type[i]))
            {
                // Yup...  Check buttons
                joystick = player_device_type[i] - PLAYER_DEVICE_JOYSTICK_1;


                // Zoom in button...
                button = player_device_button[i][PLAYER_DEVICE_BUTTON_MOVE_UP];
                if(button < MAX_JOYSTICK_BUTTON)
                {
                    if(joystick_button_down[joystick][button])
                    {
                        camera_to_distance -= (CAMERA_ZOOM_RATE*main_frame_skip);
                        if(camera_to_distance < MIN_CAMERA_DISTANCE)
                        {
                            camera_to_distance = MIN_CAMERA_DISTANCE;
                        }
                    }
                }


                // Zoom out button...
                button = player_device_button[i][PLAYER_DEVICE_BUTTON_MOVE_DOWN];
                if(button < MAX_JOYSTICK_BUTTON)
                {
                    if(joystick_button_down[joystick][button])
                    {
                        camera_to_distance += (CAMERA_ZOOM_RATE*main_frame_skip);
                        if(camera_to_distance > MAX_CAMERA_DISTANCE)
                        {
                            camera_to_distance = MAX_CAMERA_DISTANCE;
                        }
                    }
                }


                // Rotate buttons...
                off_x = 0;
                button = player_device_button[i][PLAYER_DEVICE_BUTTON_MOVE_LEFT];
                if(button < MAX_JOYSTICK_BUTTON) { if(joystick_button_down[joystick][button]) { off_x += 3; } }
                button = player_device_button[i][PLAYER_DEVICE_BUTTON_MOVE_RIGHT];
                if(button < MAX_JOYSTICK_BUTTON) { if(joystick_button_down[joystick][button]) { off_x -= 3; } }
                camera_rotation_add_xy[X] += (signed int) (off_x * CAMERA_ROTATION_RATE * main_frame_skip);
            }
        }
    }
}

//-----------------------------------------------------------------------------------------------
