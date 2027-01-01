//    SoulFu - 3D Rogue-like dungeon crawler
//
//    This program is free software: you can redistribute it and/or modify
//    it under the terms of the GNU General Public License as published by
//    the Free Software Foundation, either version 3 of the License, or
//    (at your option) any later version.

// <ZZ> Hooks for automated testing.  Everything here is driven by environment variables
//      and does nothing when they are unset, so normal play is unaffected.
//
//      SOULFU_SEED=<n>         Use a fixed game seed instead of the current time.
//      SOULFU_FIXED_STEP=1     Every drawn frame takes exactly one game tick (16 ms) and
//                              1/60 s of camera time, however long it really took, so that
//                              runs with the same seed and script draw the same pictures.
//      SOULFU_QUIT_AFTER=<n>   Quit after n game ticks (16 ms each) as a safety net.
//      SOULFU_HIDE_JOYSTICKS=1 Only virtual joysticks:  the touch screen's and the pad command's.
//      SOULFU_INPUT=<file>     Replay a test script.  One command per line, '#' starts
//                              a comment.  Each line starts with the tick at which it runs
//                              (ticks are counted from the start of the main loop):
//
//          <tick> key <name> [n]   Press a key (SDL scancode name, e.g. Return) and release
//                                  it n ticks later (default: on the next drawn frame)
//          <tick> click <x> <y>    Left click at virtual screen coordinates
//          <tick> rclick <x> <y>   Right click (uses an item in the inventory)
//          <tick> press <x> <y>    Press the left button there and keep it down (to drag)...
//          <tick> release <x> <y>  ...and let go of it there
//          <tick> move <x> <y>     Move the mouse to virtual screen coordinates
//          <tick> shot <file>      Save a screenshot of the next drawn frame (binary PPM)
//          <tick> quit             Quit the game
//          <tick> touch <finger> <down|move|up> <x> <y>
//                                  Touch screen event for finger number 0-9 at virtual screen
//                                  coordinates (see touch.c)
//          <tick> recompile        Recompile all scripts in the game and check that nothing
//                                  changed (DEVTOOL builds only)
//          <tick> say <text>       Send a chat message, as the chat bar does (network.c);
//                                  the speaker is SOULFU_NET_NAME
//          <tick> await <n>        Stop counting ticks until there are n players in the network
//                                  game, so that all of their scripts go on together.  With
//                                  -n:  until there are no more than n
//          <tick> slow <ms>        From now on, take this much longer for each drawn frame, like a
//                                  slow computer (0:  no longer)
//          <tick> players          Log where each player's character is ("Player 2 at x y z"), as
//                                  the host has it, or as a client of a network game shows it.
//                                  A client also logs how long its picture stood still so far
//          <tick> items            Log what each player's character carries, as numbers of item
//                                  types: the inventory, then what it wears and has in its
//                                  hands ("Player 2 has 0 0 12...").  Only the host knows
//          <tick> defeat           Take all of the players' characters out of the game, as if they
//                                  were defeated.  Only on the host
//          <tick> hurt <n> <hits>  Set the hits of player n's character (1-4).  Only on the host
//          <tick> texts            Log every text in the next frame ("Text: 9/11"), so also what a
//                                  client's windows show
//          <tick> pad <button> <0|1>
//                                  Let go of or press one of its buttons, by SDL's name (a, b,
//                                  leftshoulder, dpup...)
//          <tick> pad <axis> <n>   Move one of its sticks or triggers (leftx, rightx, righty,
//                                  lefttrigger...) to n, -32768 to 32767 (triggers rest at
//                                  -32768, SDL makes that 0).  A script with pad commands
//                                  has a virtual game pad that SDL knows from the start, after
//                                  the touch screen's joystick
//          <tick> joy <button|axis> <n> <value>
//                                  The same for a virtual joystick that SDL doesn't know as a
//                                  game pad, with 6 axes and 12 buttons numbered from 0 as SDL
//                                  does.  A script with joy commands has it from the start
//          <tick> controls         Log which way the camera looks and how far away it goes, and
//                                  which buttons of joystick 1 are down ("Camera turn x tilt y
//                                  distance z, buttons 1 3")
//
//      Commands must be listed in tick order.  Several commands may share a tick.

#include "soulfu.h"

#define TESTHOOK_MAX_COMMAND 512
#define TESTHOOK_MAX_ARG     256
#define TESTHOOK_MAX_HELD    16

#define TESTHOOK_KEY   0
#define TESTHOOK_CLICK 1
#define TESTHOOK_MOVE  2
#define TESTHOOK_SHOT  3
#define TESTHOOK_QUIT  4
#define TESTHOOK_RECOMPILE 5
#define TESTHOOK_TOUCH 6
#define TESTHOOK_RCLICK 7
#define TESTHOOK_SAY   8
#define TESTHOOK_PLAYERS 9
#define TESTHOOK_PRESS 10
#define TESTHOOK_RELEASE 11
#define TESTHOOK_AWAIT 12
#define TESTHOOK_SLOW 13
#define TESTHOOK_CONTROLS 14
#define TESTHOOK_ITEMS 15
#define TESTHOOK_DEFEAT 16
#define TESTHOOK_TEXTS 17
#define TESTHOOK_HURT 18
#define TESTHOOK_PAD 19
#define TESTHOOK_JOY 20

static const char* testhook_command_name[] = { "key", "click", "move", "shot", "quit", "recompile", "touch", "rclick", "say", "players", "press", "release", "await", "slow", "controls", "items", "defeat", "texts", "hurt", "pad", "joy" };

typedef struct
{
    unsigned int tick;
    unsigned char type;
    int x, y;               // Click position, or x is the key hold time
    int finger;             // Touch: finger number
    Uint32 touch_type;      // Touch: SDL_FINGERDOWN, SDL_FINGERMOTION or SDL_FINGERUP
    char arg[TESTHOOK_MAX_ARG];
} TESTHOOK_COMMAND;

static TESTHOOK_COMMAND testhook_command[TESTHOOK_MAX_COMMAND];
static int testhook_num_command = 0;
static int testhook_next_command = 0;
static unsigned int testhook_quit_after = 0;
static char testhook_shot_file[TESTHOOK_MAX_ARG];
static SDL_Scancode testhook_held_key[TESTHOOK_MAX_HELD];
static unsigned int testhook_held_until[TESTHOOK_MAX_HELD];
static int testhook_num_held = 0;
static unsigned char testhook_mouse_down = FALSE;
static int testhook_await = 0;                  // Players to wait for, 0 if not waiting
static unsigned int testhook_await_tick;        // When that started
unsigned char testhook_texts = FALSE;           // Log the texts of the next frame
static int testhook_slow = 0;                   // Milliseconds to waste on each drawn frame
static unsigned int testhook_waited = 0;        // Ticks spent waiting, which don't count
static unsigned char testhook_click_stage = 0;  // 1 = cursor moved, 2 = button down
static int testhook_click_x, testhook_click_y;
static Uint8 testhook_click_button = SDL_BUTTON_LEFT;
static unsigned char testhook_pad_wanted = FALSE;   // The script has pad commands
static SDL_Joystick* testhook_pad_joystick = NULL;
#define TESTHOOK_JOY_AXES 6
#define TESTHOOK_JOY_BUTTONS 12
static unsigned char testhook_joy_wanted = FALSE;   // The script has joy commands
static SDL_Joystick* testhook_joy_joystick = NULL;

//-----------------------------------------------------------------------------------------------
unsigned char testhook_seed(unsigned int* seed)
{
    // <ZZ> Writes the seed from SOULFU_SEED and returns TRUE if it is set...
    char* value = getenv("SOULFU_SEED");
    if(value == NULL || *value == 0) return FALSE;
    *seed = (unsigned int) strtoul(value, NULL, 0);
    return TRUE;
}

//-----------------------------------------------------------------------------------------------
unsigned char testhook_fixed_step(void)
{
    // <ZZ> Returns TRUE if SOULFU_FIXED_STEP is set (looked up once)...
    static int fixed = -1;
    if(fixed < 0)
    {
        char* value = getenv("SOULFU_FIXED_STEP");
        fixed = (value != NULL && *value != 0 && *value != '0');
    }
    return (unsigned char) fixed;
}

//-----------------------------------------------------------------------------------------------
static unsigned char testhook_parse_line(char* line, int line_number)
{
    // <ZZ> Parses one script line into the next command slot.  Returns FALSE on errors...
    TESTHOOK_COMMAND* command;
    char name[32];
    char* comment;
    unsigned int tick;
    int used;

    comment = strchr(line, '#');
    if(comment) *comment = 0;
    if(sscanf(line, " %u %31s %n", &tick, name, &used) < 2) return TRUE;  // Blank line

    if(testhook_num_command >= TESTHOOK_MAX_COMMAND)
    {
        log_message("ERROR:  Test script has too many commands");
        return FALSE;
    }
    command = &testhook_command[testhook_num_command];
    command->tick = tick;
    command->arg[0] = 0;
    if(testhook_num_command > 0 && tick < testhook_command[testhook_num_command-1].tick)
    {
        log_message("ERROR:  Test script line %d is out of tick order", line_number);
        return FALSE;
    }

    if(strcmp(name, "key") == 0)
    {
        char *underscore;
        command->type = TESTHOOK_KEY;
        command->x = 0;
        if(sscanf(line+used, "%255s %d", command->arg, &command->x) >= 1)
        {
            // An underscore stands for a space in SDL's key names (Keypad_6)
            while((underscore = strchr(command->arg, '_')))
                *underscore = ' ';
        }
        if(command->arg[0] == 0 || SDL_GetScancodeFromName(command->arg) == SDL_SCANCODE_UNKNOWN)
        {
            log_message("ERROR:  Test script line %d has an unknown key", line_number);
            return FALSE;
        }
    }
    else if(strcmp(name, "click") == 0 || strcmp(name, "rclick") == 0 || strcmp(name, "move") == 0 || strcmp(name, "press") == 0 || strcmp(name, "release") == 0)
    {
        command->type = (name[0] == 'c') ? TESTHOOK_CLICK : (name[0] == 'm') ? TESTHOOK_MOVE : (name[0] == 'p') ? TESTHOOK_PRESS : (name[1] == 'c') ? TESTHOOK_RCLICK : TESTHOOK_RELEASE;
        if(sscanf(line+used, "%d %d", &command->x, &command->y) != 2)
        {
            log_message("ERROR:  Test script line %d needs x and y", line_number);
            return FALSE;
        }
    }
    else if(strcmp(name, "shot") == 0)
    {
        command->type = TESTHOOK_SHOT;
        if(sscanf(line+used, "%255s", command->arg) != 1)
        {
            log_message("ERROR:  Test script line %d needs a file name", line_number);
            return FALSE;
        }
    }
    else if(strcmp(name, "quit") == 0)
    {
        command->type = TESTHOOK_QUIT;
    }
    else if(strcmp(name, "recompile") == 0)
    {
        command->type = TESTHOOK_RECOMPILE;
    }
    else if(strcmp(name, "await") == 0)
    {
        command->type = TESTHOOK_AWAIT;
        if(sscanf(line+used, "%d", &command->x) != 1)
        {
            log_message("ERROR:  Test script line %d needs a number of players", line_number);
            return FALSE;
        }
    }
    else if(strcmp(name, "slow") == 0)
    {
        command->type = TESTHOOK_SLOW;
        if(sscanf(line+used, "%d", &command->x) != 1 || command->x < 0)
        {
            log_message("ERROR:  Test script line %d needs a number of milliseconds", line_number);
            return FALSE;
        }
    }
    else if(strcmp(name, "texts") == 0)
    {
        command->type = TESTHOOK_TEXTS;
    }
    else if(strcmp(name, "hurt") == 0)
    {
        command->type = TESTHOOK_HURT;
        if(sscanf(line+used, "%d %d", &command->x, &command->y) != 2 || command->x < 1 || command->x > MAX_LOCAL_PLAYER || command->y < 0 || command->y > 255)
        {
            log_message("ERROR:  Test script line %d needs a player (1-4) and hits", line_number);
            return FALSE;
        }
    }
    else if(strcmp(name, "pad") == 0)
    {
        command->type = TESTHOOK_PAD;
        command->x = 0;
        if(sscanf(line+used, "%255s %d", command->arg, &command->x) != 2 ||
           (SDL_GameControllerGetButtonFromString(command->arg) == SDL_CONTROLLER_BUTTON_INVALID &&
            SDL_GameControllerGetAxisFromString(command->arg) == SDL_CONTROLLER_AXIS_INVALID))
        {
            log_message("ERROR:  Test script line %d needs a button or axis of a game pad and a value", line_number);
            return FALSE;
        }
        testhook_pad_wanted = TRUE;
    }
    else if(strcmp(name, "joy") == 0)
    {
        command->type = TESTHOOK_JOY;
        if(sscanf(line+used, "%255s %d %d", command->arg, &command->y, &command->x) != 3 ||
           (strcmp(command->arg, "button") != 0 && strcmp(command->arg, "axis") != 0) ||
           command->y < 0 || command->y >= (strcmp(command->arg, "axis") == 0 ? TESTHOOK_JOY_AXES : TESTHOOK_JOY_BUTTONS))
        {
            log_message("ERROR:  Test script line %d needs button or axis, its number and a value", line_number);
            return FALSE;
        }
        testhook_joy_wanted = TRUE;
    }
    else if(strcmp(name, "controls") == 0)
    {
        command->type = TESTHOOK_CONTROLS;
    }
    else if(strcmp(name, "items") == 0)
    {
        command->type = TESTHOOK_ITEMS;
    }
    else if(strcmp(name, "defeat") == 0)
    {
        command->type = TESTHOOK_DEFEAT;
    }
    else if(strcmp(name, "players") == 0)
    {
        command->type = TESTHOOK_PLAYERS;
    }
    else if(strcmp(name, "say") == 0)
    {
        char* end;
        command->type = TESTHOOK_SAY;
        while(line[used] == ' ' || line[used] == '\t') used++;
        snprintf(command->arg, sizeof(command->arg), "%s", line+used);
        end = command->arg + strlen(command->arg);
        while(end > command->arg && (end[-1] == '\n' || end[-1] == '\r' || end[-1] == ' ')) *--end = 0;
        if(command->arg[0] == 0)
        {
            log_message("ERROR:  Test script line %d needs a message", line_number);
            return FALSE;
        }
    }
    else if(strcmp(name, "touch") == 0)
    {
        command->type = TESTHOOK_TOUCH;
        if(sscanf(line+used, "%d %255s %d %d", &command->finger, command->arg, &command->x, &command->y) != 4 ||
           command->finger < 0 || command->finger > 9)
        {
            log_message("ERROR:  Test script line %d needs a finger, down/move/up, x and y", line_number);
            return FALSE;
        }
        if(strcmp(command->arg, "down") == 0) command->touch_type = SDL_FINGERDOWN;
        else if(strcmp(command->arg, "move") == 0) command->touch_type = SDL_FINGERMOTION;
        else if(strcmp(command->arg, "up") == 0) command->touch_type = SDL_FINGERUP;
        else
        {
            log_message("ERROR:  Test script line %d: touch needs down, move or up", line_number);
            return FALSE;
        }
    }
    else
    {
        log_message("ERROR:  Test script line %d has unknown command %s", line_number, name);
        return FALSE;
    }
    testhook_num_command++;
    return TRUE;
}

//-----------------------------------------------------------------------------------------------
unsigned char testhook_hide_joystick(int device_index)
{
    // <ZZ> With SOULFU_HIDE_JOYSTICKS=1, the game sees only virtual joysticks (the touch
    //      screen's, the pad command's), not the ones plugged into the computer that runs
    //      the tests...
    static int hide = -1;
    char* value;

    if(hide < 0)
    {
        value = getenv("SOULFU_HIDE_JOYSTICKS");
        hide = (value && *value && *value != '0');
    }
    return (hide && !SDL_JoystickIsVirtual(device_index));
}

//-----------------------------------------------------------------------------------------------
void testhook_attach_pad(void)
{
    // <ZZ> Attaches the virtual game pad and joystick if the test script uses them (input_setup calls this,
    //      before it opens the joysticks).  Its buttons and axes are SDL's game controller
    //      buttons and axes, in their order:  SDL maps it so...
    int index;

    if(testhook_pad_wanted && !testhook_pad_joystick)
    {
        index = SDL_JoystickAttachVirtual(SDL_JOYSTICK_TYPE_GAMECONTROLLER, SDL_CONTROLLER_AXIS_MAX, SDL_CONTROLLER_BUTTON_MAX, 0);
        testhook_pad_joystick = (index >= 0) ? SDL_JoystickOpen(index) : NULL;
        if(testhook_pad_joystick == NULL) log_message("ERROR:  Test hook couldn't attach a game pad: %s", SDL_GetError());
        else log_message("INFO:   Test hook attached a game pad");
    }
    if(testhook_joy_wanted && !testhook_joy_joystick)
    {
        // A flight stick:  SDL has no game pad mapping for those...
        index = SDL_JoystickAttachVirtual(SDL_JOYSTICK_TYPE_FLIGHT_STICK, TESTHOOK_JOY_AXES, TESTHOOK_JOY_BUTTONS, 0);
        testhook_joy_joystick = (index >= 0) ? SDL_JoystickOpen(index) : NULL;
        if(testhook_joy_joystick == NULL) log_message("ERROR:  Test hook couldn't attach a joystick: %s", SDL_GetError());
        else log_message("INFO:   Test hook attached a joystick");
    }
}

//-----------------------------------------------------------------------------------------------
static void testhook_pad(TESTHOOK_COMMAND* command)
{
    // <ZZ> Presses or lets go of a button of the virtual game pad, or moves an axis...
    SDL_GameControllerButton button;

    if(testhook_pad_joystick == NULL) return;
    button = SDL_GameControllerGetButtonFromString(command->arg);
    if(button != SDL_CONTROLLER_BUTTON_INVALID) SDL_JoystickSetVirtualButton(testhook_pad_joystick, button, command->x ? SDL_PRESSED : SDL_RELEASED);
    else SDL_JoystickSetVirtualAxis(testhook_pad_joystick, SDL_GameControllerGetAxisFromString(command->arg), (Sint16) command->x);
}

//-----------------------------------------------------------------------------------------------
unsigned char testhook_setup(void)
{
    // <ZZ> Reads the test environment variables.  Returns FALSE if the test script is bad...
    char* value;
    FILE* file;
    char line[512];
    int line_number = 0;

    value = getenv("SOULFU_QUIT_AFTER");
    if(value && *value)
    {
        testhook_quit_after = (unsigned int) strtoul(value, NULL, 0);
        log_message("INFO:   Test hook will quit after %u ticks", testhook_quit_after);
    }

    value = getenv("SOULFU_INPUT");
    if(value == NULL || *value == 0) return TRUE;
    file = fopen(value, "r");
    if(file == NULL)
    {
        log_message("ERROR:  Could not open test script %s", value);
        return FALSE;
    }
    while(fgets(line, sizeof(line), file))
    {
        line_number++;
        if(!testhook_parse_line(line, line_number))
        {
            fclose(file);
            return FALSE;
        }
    }
    fclose(file);
    log_message("INFO:   Loaded test script %s with %d commands", value, testhook_num_command);
    return TRUE;
}

//-----------------------------------------------------------------------------------------------
static void testhook_push_mouse(Uint32 type, int x, int y)
{
    // <ZZ> Pushes a mouse event at virtual coordinates x, y...
    SDL_Event event;
    SDL_memset(&event, 0, sizeof(event));
    event.type = type;
    if(type == SDL_MOUSEMOTION)
    {
        event.motion.x = x * screen_x / virtual_x;
        event.motion.y = y * screen_y / virtual_y;
    }
    else
    {
        event.button.button = testhook_click_button;
        event.button.state = (type == SDL_MOUSEBUTTONDOWN) ? SDL_PRESSED : SDL_RELEASED;
        event.button.x = x * screen_x / virtual_x;
        event.button.y = y * screen_y / virtual_y;
    }
    SDL_PushEvent(&event);
    if(display_full_screen)
    {
        // Fullscreen mode tracks relative motion only, so place the cursor directly...
        mouse_x = (float) x;
        mouse_y = (float) y;
    }
}

//-----------------------------------------------------------------------------------------------
static void testhook_push_touch(Uint32 type, int finger, int x, int y)
{
    // <ZZ> Pushes a touch screen event at virtual coordinates x, y...
    SDL_Event event;
    SDL_memset(&event, 0, sizeof(event));
    event.type = type;
    event.tfinger.touchId = 1;
    event.tfinger.fingerId = finger;
    event.tfinger.x = (float) x / virtual_x;
    event.tfinger.y = (float) y / virtual_y;
    event.tfinger.pressure = (type == SDL_FINGERUP) ? 0.0f : 1.0f;
    SDL_PushEvent(&event);
}

//-----------------------------------------------------------------------------------------------
static void testhook_push_key(Uint32 type, SDL_Scancode scancode)
{
    // <ZZ> Pushes a keyboard event...
    SDL_Event event;
    SDL_memset(&event, 0, sizeof(event));
    event.type = type;
    event.key.state = (type == SDL_KEYDOWN) ? SDL_PRESSED : SDL_RELEASED;
    event.key.keysym.scancode = scancode;
    event.key.keysym.sym = SDL_GetKeyFromScancode(scancode);
    SDL_PushEvent(&event);
}

//-----------------------------------------------------------------------------------------------
unsigned char testhook_mouse_held(void)
{
    // <ZZ> Returns TRUE if a test script is holding the mouse button down...
    return testhook_mouse_down;
}

unsigned char testhook_key_held(unsigned short scancode)
{
    // <ZZ> Returns TRUE if a test script is holding the given key down...
    int i;
    repeat(i, testhook_num_held)
    {
        if(testhook_held_key[i] == scancode) return TRUE;
    }
    return FALSE;
}

//-----------------------------------------------------------------------------------------------
void testhook_update(unsigned int tick)
{
    // <ZZ> Called once per drawn frame, before input is read.  Runs every command whose
    //      tick has come, and releases keys and buttons pressed on an earlier frame...
    TESTHOOK_COMMAND* command;
    unsigned int real_tick = tick;
    int i;

    if((testhook_await > 0 && num_remote + 1 >= testhook_await) || (testhook_await < 0 && num_remote + 1 <= -testhook_await))
    {
        testhook_waited = real_tick - testhook_await_tick;      // (With earlier waits, as that's a script tick)
        testhook_await = 0;
    }
    tick = (testhook_await != 0) ? testhook_await_tick : real_tick - testhook_waited;

    i = 0;
    while(i < testhook_num_held)
    {
        if(testhook_held_until[i] <= tick)
        {
            testhook_push_key(SDL_KEYUP, testhook_held_key[i]);
            testhook_num_held--;
            testhook_held_key[i] = testhook_held_key[testhook_num_held];
            testhook_held_until[i] = testhook_held_until[testhook_num_held];
        }
        else
        {
            i++;
        }
    }
    // A click takes three frames: the window scripts only accept a press on a button
    //      the cursor was already hovering over on the frame before...
    if(testhook_click_stage == 1)
    {
        testhook_push_mouse(SDL_MOUSEBUTTONDOWN, testhook_click_x, testhook_click_y);
        testhook_click_stage = testhook_mouse_down ? 0 : 2;     // "press" keeps it down
        return;
    }
    if(testhook_click_stage == 2)
    {
        testhook_push_mouse(SDL_MOUSEBUTTONUP, testhook_click_x, testhook_click_y);
        testhook_click_stage = 0;
        return;
    }

    while(testhook_next_command < testhook_num_command && testhook_command[testhook_next_command].tick <= tick)
    {
        command = &testhook_command[testhook_next_command];
        testhook_next_command++;
        log_message("INFO:   Test hook tick %u: %s %s", tick, testhook_command_name[command->type], command->arg);
        switch(command->type)
        {
            case TESTHOOK_PAD:
            case TESTHOOK_JOY:
                // One change of the pad for each drawn frame, so that none is missed when the
                // game is slow and the ticks of a press and its release come in one frame...
                if(command->type == TESTHOOK_PAD) testhook_pad(command);
                else if(testhook_joy_joystick && strcmp(command->arg, "axis") == 0) SDL_JoystickSetVirtualAxis(testhook_joy_joystick, command->y, (Sint16) command->x);
                else if(testhook_joy_joystick) SDL_JoystickSetVirtualButton(testhook_joy_joystick, command->y, command->x ? SDL_PRESSED : SDL_RELEASED);
                return;
            case TESTHOOK_KEY:
                if(testhook_num_held >= TESTHOOK_MAX_HELD)
                {
                    log_message("ERROR:  Test script holds too many keys");
                    break;
                }
                testhook_held_key[testhook_num_held] = SDL_GetScancodeFromName(command->arg);
                // A release on the next frame at the earliest, so the press is seen...
                testhook_held_until[testhook_num_held] = tick + ((command->x > 0) ? command->x : 1);
                testhook_push_key(SDL_KEYDOWN, testhook_held_key[testhook_num_held]);
                testhook_num_held++;
                break;
            case TESTHOOK_CLICK:
            case TESTHOOK_RCLICK:
                testhook_click_button = (command->type == TESTHOOK_RCLICK) ? SDL_BUTTON_RIGHT : SDL_BUTTON_LEFT;
                testhook_click_x = command->x;
                testhook_click_y = command->y;
                testhook_push_mouse(SDL_MOUSEMOTION, command->x, command->y);
                testhook_click_stage = 1;
                return;
            case TESTHOOK_MOVE:
                testhook_push_mouse(SDL_MOUSEMOTION, command->x, command->y);
                break;
            case TESTHOOK_PRESS:
            case TESTHOOK_RELEASE:
                testhook_mouse_down = (command->type == TESTHOOK_PRESS);
                testhook_click_button = SDL_BUTTON_LEFT;
                testhook_click_x = command->x;
                testhook_click_y = command->y;
                testhook_push_mouse(SDL_MOUSEMOTION, command->x, command->y);
                testhook_click_stage = testhook_mouse_down ? 1 : 2;
                return;
            case TESTHOOK_SHOT:
                strcpy(testhook_shot_file, command->arg);
                break;
            case TESTHOOK_QUIT:
                log_message("INFO:   Test script asked to quit");
                quitgame = TRUE;
                break;
            case TESTHOOK_TOUCH:
                testhook_push_touch(command->touch_type, command->finger, command->x, command->y);
                break;
            case TESTHOOK_SAY:
                {
                    char* speaker = getenv("SOULFU_NET_NAME");
                    network_send_chat(0, (unsigned char*) ((speaker && *speaker) ? speaker : "Player"), (unsigned char*) command->arg);
                }
                break;
            case TESTHOOK_AWAIT:
                testhook_await = command->x;
                testhook_await_tick = tick;
                return;
            case TESTHOOK_ITEMS:
                {
                    char items[24*4 + 1];
                    int i, j;
                    repeat(i, MAX_LOCAL_PLAYER)
                    {
                        if(local_player_character[i] >= MAX_CHARACTER || !main_character_on[local_player_character[i]]) continue;
                        items[0] = 0;
                        repeat(j, 24) sprintf(items + strlen(items), " %d", main_character_data[local_player_character[i]][224+j]);
                        log_message("INFO:   Player %d has%s", i+1, items);
                    }
                }
                break;
            case TESTHOOK_DEFEAT:
                {
                    int i;
                    repeat(i, MAX_LOCAL_PLAYER)
                    {
                        if(player_device_type[i] && local_player_character[i] < MAX_CHARACTER) main_character_on[local_player_character[i]] = FALSE;
                    }
                }
                break;
            case TESTHOOK_CONTROLS:
                {
                    char buttons[4*MAX_JOYSTICK_BUTTON + 1] = "";
                    int i;
                    repeat(i, MAX_JOYSTICK_BUTTON)
                    {
                        if(joystick_button_down[0][i]) sprintf(buttons + strlen(buttons), " %d", i);
                    }
                    log_message("INFO:   Camera turn %.2f tilt %.2f distance %.2f, buttons%s",
                        camera_rotation_xy[X]*360.0f/65536.0f, camera_rotation_xy[Y]*360.0f/65536.0f, camera_to_distance, buttons);
                }
                break;
            case TESTHOOK_TEXTS:
                testhook_texts = TRUE;
                break;
            case TESTHOOK_HURT:
                if(local_player_character[command->x-1] < MAX_CHARACTER)
                {
                    main_character_data[local_player_character[command->x-1]][82] = command->y;
                }
                break;
            case TESTHOOK_SLOW:
                testhook_slow = command->x;
                break;
            case TESTHOOK_PLAYERS:
                {
                    int i;
                    repeat(i, MAX_LOCAL_PLAYER)
                    {
                        unsigned short character = mirror_active ? mirror_player_character[i] : local_player_character[i];
                        if(character < MAX_CHARACTER && main_character_on[character])
                        {
                            float* xyz = (float*) main_character_data[character];
                            log_message("INFO:   Player %d at %.2f %.2f %.2f", i+1, xyz[X], xyz[Y], xyz[Z]);
                        }
                        else
                        {
                            log_message("INFO:   Player %d has no character", i+1);
                        }
                    }
                    mirror_client_log_still();
                }
                break;
            case TESTHOOK_RECOMPILE:
                #ifdef DEVTOOL
                    src_recompile_check();
                #else
                    log_message("ERROR:  The recompile test command needs a DEVTOOL build");
                #endif
                break;
        }
    }

    if(testhook_quit_after > 0 && real_tick >= testhook_quit_after && !quitgame)
    {
        log_message("INFO:   Test hook quit after %u ticks", tick);
        quitgame = TRUE;
    }
}

//-----------------------------------------------------------------------------------------------
void testhook_frame_drawn(void)
{
    // <ZZ> Called after a frame is drawn, before it is swapped.  Saves a pending screenshot...
    unsigned char* pixels;
    FILE* file;
    int row;

    testhook_texts = FALSE;
    if(testhook_slow > 0) SDL_Delay(testhook_slow);
    if(testhook_shot_file[0] == 0) return;
    gfx_flush();
    pixels = malloc(screen_x * screen_y * 3);
    file = fopen(testhook_shot_file, "wb");
    if(pixels && file)
    {
        glPixelStorei(GL_PACK_ALIGNMENT, 1);
        glReadPixels(0, 0, screen_x, screen_y, GL_RGB, GL_UNSIGNED_BYTE, pixels);
        fprintf(file, "P6\n%d %d\n255\n", screen_x, screen_y);
        // OpenGL rows start at the bottom...
        for(row = screen_y - 1; row >= 0; row--)
        {
            fwrite(pixels + row * screen_x * 3, 3, screen_x, file);
        }
        log_message("INFO:   Saved screenshot %s", testhook_shot_file);
    }
    else
    {
        log_message("ERROR:  Could not save screenshot %s", testhook_shot_file);
    }
    if(file) fclose(file);
    free(pixels);
    testhook_shot_file[0] = 0;
}

//-----------------------------------------------------------------------------------------------
