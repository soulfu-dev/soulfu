// binding.h - which key or joystick button each local player uses for what
//
// A player's device is the keyboard or one of the joysticks, and each of the player's
// slots (left, right, action left, action right, items, then the four moves or the
// camera buttons of a joystick) holds one key or button, or 0 when it's empty.
// Keys are SDL scancodes, the place of the key on the keyboard; joystick buttons
// are numbered as input.c does (1-19 buttons, 20-23 the pad, 24-29 the triggers and
// the right stick).  Game pads that SDL knows have the same numbers for every pad
// (A is 1, B 2...).  Other joysticks have their own buttons, and each way of each
// axis but the first two (which move) counts as a button from 32 on:  32 is axis 1
// pushed down (below where it rests), 33 axis 1 pushed up, 34 axis 2 down...
//
// Giving a key to a slot takes it away from whatever slot had it, the player's own
// or another player's on the same device, so no key ever does two things.
//
// The Controls window (WCONTROL.SRC) asks the engine to listen for a slot.  The next
// key, or button of the player's joystick, goes there, and Escape cancels.  Escape
// can't be bound, it's the game's menu key.
//
// This file doesn't include soulfu.h, so the tests can build it on its own
// (tests/test_binding.c).
#ifndef SOULFU_BINDING_H
#define SOULFU_BINDING_H

// The same as MAX_LOCAL_PLAYER, MAX_PLAYER_DEVICE_BUTTON, PLAYER_DEVICE_... and
// MAX_JOYSTICK_BUTTON in soulfu.h and input.h (soulfu.c checks)
#define BINDING_PLAYERS             4
#define BINDING_SLOTS               9
#define BINDING_DEVICE_NONE         0
#define BINDING_DEVICE_KEYBOARD     1
#define BINDING_DEVICE_JOYSTICK_1   2
#define BINDING_DEVICE_JOYSTICK_4   5
#define BINDING_MAX_BUTTON          64
#define BINDING_FIRST_AXIS          32

// Defined in soulfu.c
extern unsigned char player_device_type[BINDING_PLAYERS];
extern unsigned short player_device_button[BINDING_PLAYERS][BINDING_SLOTS];

// How to name the buttons of joysticks 1-4 (input.c sets it when it opens them)
#define BINDING_JOYSTICKS           4
#define BINDING_STYLE_NUMBERS       0   // A joystick that SDL doesn't know as a game pad, or the touch screen's
#define BINDING_STYLE_XBOX          1   // A game pad:  A, B, X, Y, LB...
#define BINDING_STYLE_PLAYSTATION   2   // Cross, Circle, Square, Triangle, L1...
extern unsigned char binding_joystick_style[BINDING_JOYSTICKS];

// The longest name binding_name gives, without the 0 at the end (the Controls
// window's column)
#define BINDING_NAME_SIZE           9
extern char binding_name_text[BINDING_NAME_SIZE + 1];

// CONFIG.DAT keeps 32 bytes for each player from here
#define BINDING_CONFIG_OFFSET       256
#define BINDING_CONFIG_SIZE         (BINDING_CONFIG_OFFSET + BINDING_PLAYERS * 32)

unsigned char binding_valid(int player, unsigned short value);
unsigned char binding_assign(int player, int slot, unsigned short value);
void binding_load(int player, const unsigned char* config);
void binding_save(int player, unsigned char* config);
const char* binding_name(int player, int slot);

void binding_listen(int player, int slot);
void binding_stop_listening(void);
int binding_listening(int player);
int binding_listening_joystick(void);
void binding_frame(void);
unsigned char binding_take_key(int scancode);
unsigned char binding_take_button(int joystick, int button);

#endif
