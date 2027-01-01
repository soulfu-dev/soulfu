// binding.c - which key or joystick button each local player uses for what (see binding.h)
//
// This file doesn't include soulfu.h, so the tests can build it on its own
// (tests/test_binding.c).
#include <stdio.h>
#include <string.h>
#include <SDL.h>

#include "binding.h"

#define LISTEN_FRAMES 10    // Listening stops when the Controls window hasn't asked for this many frames

char binding_name_text[BINDING_NAME_SIZE + 1];
unsigned char binding_joystick_style[BINDING_JOYSTICKS];

static int listen_player = -1;
static int listen_slot = -1;
static int listen_frames = 0;

//-----------------------------------------------------------------------------------------------
static unsigned char is_joystick(int type)
{
    return (type >= BINDING_DEVICE_JOYSTICK_1 && type <= BINDING_DEVICE_JOYSTICK_4);
}

//-----------------------------------------------------------------------------------------------
unsigned char binding_valid(int player, unsigned short value)
{
    // <ZZ> TRUE if the player's device has this key or button (0, empty, is valid too)...
    int type;

    if(player < 0 || player >= BINDING_PLAYERS) return 0;
    if(value == 0) return 1;
    type = player_device_type[player];
    if(type == BINDING_DEVICE_KEYBOARD) return (value < SDL_NUM_SCANCODES && value != SDL_SCANCODE_ESCAPE);
    if(is_joystick(type)) return (value < BINDING_MAX_BUTTON);
    return 0;
}

//-----------------------------------------------------------------------------------------------
unsigned char binding_assign(int player, int slot, unsigned short value)
{
    // <ZZ> Puts a key or button in one of the player's slots, and takes it away from the
    //      slot that had it, the player's own or another player's on the same device.  A
    //      value of 0 empties the slot.  Returns 0 if the device has no such key or button.
    int i, j, type;

    if(slot < 0 || slot >= BINDING_SLOTS || !binding_valid(player, value)) return 0;
    if(value != 0)
    {
        type = player_device_type[player];
        for(i = 0; i < BINDING_PLAYERS; i++)
        {
            if(player_device_type[i] != type) continue;
            for(j = 0; j < BINDING_SLOTS; j++)
            {
                if(player_device_button[i][j] == value) player_device_button[i][j] = 0;
            }
        }
    }
    player_device_button[player][slot] = value;
    return 1;
}

//-----------------------------------------------------------------------------------------------
static unsigned char used_by_other(int player, unsigned short value)
{
    int i, j;

    for(i = 0; i < BINDING_PLAYERS; i++)
    {
        if(i == player || player_device_type[i] != player_device_type[player]) continue;
        for(j = 0; j < BINDING_SLOTS; j++)
        {
            if(player_device_button[i][j] == value) return 1;
        }
    }
    return 0;
}

//-----------------------------------------------------------------------------------------------
void binding_load(int player, const unsigned char* config)
{
    // <ZZ> Reads the player's bindings for its current device from CONFIG.DAT.  Keyboard
    //      keys are 2 bytes each (high byte first) at the start of the player's 32 bytes,
    //      joystick buttons are bytes at 18-22 and 24-27 (23 is the device).  What the
    //      device doesn't have becomes empty.  Loading never takes a key from another
    //      player:  one that's taken stays empty.  If the file has a key twice, the
    //      later slot gets it.
    int slot, type;
    unsigned short value;
    const unsigned char* data;

    if(player < 0 || player >= BINDING_PLAYERS) return;
    data = config + BINDING_CONFIG_OFFSET + player * 32;
    type = player_device_type[player];
    for(slot = 0; slot < BINDING_SLOTS; slot++)
    {
        value = 0;
        if(type == BINDING_DEVICE_KEYBOARD) value = (unsigned short) ((data[slot * 2] << 8) | data[slot * 2 + 1]);
        else if(is_joystick(type)) value = data[slot < 5 ? 18 + slot : 19 + slot];
        if(!binding_valid(player, value) || (value != 0 && used_by_other(player, value))) value = 0;
        binding_assign(player, slot, value);
    }
}

//-----------------------------------------------------------------------------------------------
void binding_save(int player, unsigned char* config)
{
    // <ZZ> Writes the player's bindings for its current device to CONFIG.DAT (see above)...
    int slot, type;
    unsigned short value;
    unsigned char* data;

    if(player < 0 || player >= BINDING_PLAYERS) return;
    data = config + BINDING_CONFIG_OFFSET + player * 32;
    type = player_device_type[player];
    for(slot = 0; slot < BINDING_SLOTS; slot++)
    {
        value = player_device_button[player][slot];
        if(type == BINDING_DEVICE_KEYBOARD)
        {
            data[slot * 2] = (unsigned char) (value >> 8);
            data[slot * 2 + 1] = (unsigned char) value;
        }
        else if(is_joystick(type))
        {
            data[slot < 5 ? 18 + slot : 19 + slot] = (unsigned char) value;
        }
    }
}

//-----------------------------------------------------------------------------------------------
static void key_name(unsigned short scancode, char* out)
{
    // <ZZ> The name on the key, for the keyboard layout in use ("Q", "Left Shift",
    //      "Keypad 5"), made to fit:  "LShift", "KP 5"...  Names the game font doesn't have
    //      (other alphabets) fall back to the name on a US keyboard.
    const char* name;
    char text[64];
    const char* from;
    int i, j;

    name = SDL_GetKeyName(SDL_GetKeyFromScancode((SDL_Scancode) scancode));
    for(i = 0; name[i]; i++)
    {
        if((unsigned char) name[i] >= 128) { name = ""; break; }
    }
    if(name[0] == 0) name = SDL_GetScancodeName((SDL_Scancode) scancode);
    if(name[0] == 0)
    {
        sprintf(out, "Key %d", scancode);
        return;
    }

    j = 0;
    from = name;
    if(strncmp(from, "Keypad ", 7) == 0) { strcpy(text, "KP "); j = 3; from += 7; }
    else if(strncmp(from, "Left ", 5) == 0) { text[0] = 'L'; j = 1; from += 5; }
    else if(strncmp(from, "Right ", 6) == 0) { text[0] = 'R'; j = 1; from += 6; }
    while(*from && j < BINDING_NAME_SIZE)
    {
        text[j++] = *from++;
    }
    text[j] = 0;
    strcpy(out, text);
}

//-----------------------------------------------------------------------------------------------
static void button_name(int joystick, unsigned short button, char* out)
{
    // <ZZ> The name of a joystick's button (joystick 0 is joystick 1)...  Game pads have the
    //      names on their buttons (input.c numbers them), other joysticks only numbers, and
    //      their axes count as buttons ("Axis 3-")...
    static const char* const xbox[] = { "", "A", "B", "X", "Y", "LB", "RB", "Back", "Start", "Guide",
        "LStick", "RStick", "Misc", "Paddle 1", "Paddle 2", "Paddle 3", "Paddle 4", "Touchpad" };
    static const char* const playstation[] = { "", "Cross", "Circle", "Square", "Triangle", "L1", "R1",
        "Share", "Options", "PS", "L3", "R3", "Misc", "Paddle 1", "Paddle 2", "Paddle 3", "Paddle 4", "Touchpad" };
    static const char* const others[] = { "DPad Up", "DPad Down", "DPad Left", "DPadRight", "RStick L",
        "RStick Up", "LTrigger", "RStick R", "RStick Dn", "RTrigger" };
    int style;

    style = (joystick >= 0 && joystick < BINDING_JOYSTICKS) ? binding_joystick_style[joystick] : BINDING_STYLE_NUMBERS;
    if(style == BINDING_STYLE_PLAYSTATION && button == 26) strcpy(out, "L2");
    else if(style == BINDING_STYLE_PLAYSTATION && button == 29) strcpy(out, "R2");
    else if(style == BINDING_STYLE_XBOX && button == 26) strcpy(out, "LT");
    else if(style == BINDING_STYLE_XBOX && button == 29) strcpy(out, "RT");
    else if(button >= BINDING_FIRST_AXIS) sprintf(out, "Axis %d%c", (button - BINDING_FIRST_AXIS) / 2 + 1, (button & 1) ? '+' : '-');
    else if(button >= 20 && button < 30) strcpy(out, others[button - 20]);
    else if(style == BINDING_STYLE_XBOX && button < sizeof(xbox) / sizeof(xbox[0])) strcpy(out, xbox[button]);
    else if(style == BINDING_STYLE_PLAYSTATION && button < sizeof(playstation) / sizeof(playstation[0])) strcpy(out, playstation[button]);
    else sprintf(out, "Button %d", button);
}

//-----------------------------------------------------------------------------------------------
const char* binding_name(int player, int slot)
{
    // <ZZ> What to show for one of the player's slots:  the key or button, or "-" when
    //      it's empty.  The text is in binding_name_text, until the next call.
    unsigned short value;
    int type;

    strcpy(binding_name_text, "-");
    if(player < 0 || player >= BINDING_PLAYERS || slot < 0 || slot >= BINDING_SLOTS) return binding_name_text;
    value = player_device_button[player][slot];
    type = player_device_type[player];
    if(value == 0) return binding_name_text;
    if(type == BINDING_DEVICE_KEYBOARD) key_name(value, binding_name_text);
    else if(is_joystick(type)) button_name(type - BINDING_DEVICE_JOYSTICK_1, value, binding_name_text);
    else sprintf(binding_name_text, "%d", value);
    return binding_name_text;
}

//-----------------------------------------------------------------------------------------------
void binding_listen(int player, int slot)
{
    // <ZZ> The next key or button of the player's device goes to this slot.  Only one
    //      slot listens at a time.
    if(player < 0 || player >= BINDING_PLAYERS || slot < 0 || slot >= BINDING_SLOTS) return;
    listen_player = player;
    listen_slot = slot;
    listen_frames = LISTEN_FRAMES;
}

//-----------------------------------------------------------------------------------------------
void binding_stop_listening(void)
{
    listen_player = -1;
    listen_slot = -1;
    listen_frames = 0;
}

//-----------------------------------------------------------------------------------------------
int binding_listening(int player)
{
    // <ZZ> The slot that listens for the player, or -1.  The Controls window asks every
    //      frame, which keeps it listening; when the window's gone, binding_frame stops.
    if(listen_player < 0 || player != listen_player) return -1;
    listen_frames = LISTEN_FRAMES;
    return listen_slot;
}

//-----------------------------------------------------------------------------------------------
int binding_listening_joystick(void)
{
    // <ZZ> The joystick (0 for joystick 1) a slot listens for, or -1...
    if(listen_player < 0 || !is_joystick(player_device_type[listen_player])) return -1;
    return player_device_type[listen_player] - BINDING_DEVICE_JOYSTICK_1;
}

//-----------------------------------------------------------------------------------------------
void binding_frame(void)
{
    // <ZZ> Called once for each drawn frame...
    if(listen_player < 0) return;
    if(listen_frames > 0) listen_frames--;
    if(listen_frames == 0) binding_stop_listening();
}

//-----------------------------------------------------------------------------------------------
unsigned char binding_take_key(int scancode)
{
    // <ZZ> A key was pressed.  Returns TRUE if it was for a listening slot, so nothing
    //      else should see it.  Escape cancels listening, whatever the device.
    if(listen_player < 0) return 0;
    if(scancode == SDL_SCANCODE_ESCAPE)
    {
        binding_stop_listening();
        return 1;
    }
    if(scancode <= 0 || player_device_type[listen_player] != BINDING_DEVICE_KEYBOARD) return 0;
    if(!binding_assign(listen_player, listen_slot, (unsigned short) scancode)) return 0;
    binding_stop_listening();
    return 1;
}

//-----------------------------------------------------------------------------------------------
unsigned char binding_take_button(int joystick, int button)
{
    // <ZZ> A joystick button was pressed (joystick 0 is joystick 1).  Returns TRUE if it was
    //      for a listening slot.
    if(listen_player < 0 || button <= 0 || joystick != binding_listening_joystick()) return 0;
    if(!binding_assign(listen_player, listen_slot, (unsigned short) button)) return 0;
    binding_stop_listening();
    return 1;
}
