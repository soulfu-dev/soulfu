// Unit test for source/binding.c, which key or joystick button each local player uses for what.
#include <stdio.h>
#include <string.h>
#define SDL_MAIN_HANDLED
#include <SDL.h>

#include "../source/binding.h"

unsigned char player_device_type[BINDING_PLAYERS];
unsigned short player_device_button[BINDING_PLAYERS][BINDING_SLOTS];

static int failures = 0;
#define CHECK(what, condition) do { \
    if(condition) printf("  ok    %s\n", what); \
    else { printf("  FAIL  %s\n", what); failures++; } } while(0)

static void reset(void)
{
    memset(player_device_type, 0, sizeof(player_device_type));
    memset(player_device_button, 0, sizeof(player_device_button));
    binding_stop_listening();
}

static void set_keys(int player, const unsigned short* keys)
{
    memcpy(player_device_button[player], keys, sizeof(player_device_button[player]));
}

int main(int argc, char* argv[])
{
    static const unsigned short wasd[BINDING_SLOTS] = { SDL_SCANCODE_U, SDL_SCANCODE_I, SDL_SCANCODE_J, SDL_SCANCODE_K,
        SDL_SCANCODE_O, SDL_SCANCODE_W, SDL_SCANCODE_S, SDL_SCANCODE_A, SDL_SCANCODE_D };
    unsigned char config[BINDING_CONFIG_SIZE];
    int i;

    (void) argc;
    (void) argv;

    printf("Assigning\n");
    reset();
    player_device_type[0] = BINDING_DEVICE_KEYBOARD;
    set_keys(0, wasd);
    CHECK("a free key goes to the slot", binding_assign(0, 0, SDL_SCANCODE_Q) && player_device_button[0][0] == SDL_SCANCODE_Q);
    CHECK("the player's own key moves to the new slot", binding_assign(0, 1, SDL_SCANCODE_W) &&
        player_device_button[0][1] == SDL_SCANCODE_W && player_device_button[0][5] == 0);
    CHECK("a slot can take the key it has", binding_assign(0, 1, SDL_SCANCODE_W) && player_device_button[0][1] == SDL_SCANCODE_W);
    player_device_type[1] = BINDING_DEVICE_KEYBOARD;
    CHECK("an empty slot of another player doesn't stop emptying one", binding_assign(0, 2, 0) && player_device_button[0][2] == 0);
    CHECK("another keyboard player takes the key away", binding_assign(1, 3, SDL_SCANCODE_S) &&
        player_device_button[1][3] == SDL_SCANCODE_S && player_device_button[0][6] == 0);
    CHECK("Escape can't be bound", !binding_assign(0, 0, SDL_SCANCODE_ESCAPE) && player_device_button[0][0] == SDL_SCANCODE_Q);
    CHECK("keys the keyboard doesn't have can't be bound", !binding_assign(0, 0, SDL_NUM_SCANCODES));
    CHECK("slots past the last can't be set", !binding_assign(0, BINDING_SLOTS, SDL_SCANCODE_Z) && !binding_assign(0, -1, SDL_SCANCODE_Z));
    player_device_type[2] = BINDING_DEVICE_JOYSTICK_1;
    player_device_type[3] = BINDING_DEVICE_JOYSTICK_1 + 1;
    player_device_button[2][0] = 1;
    player_device_button[3][0] = 1;
    CHECK("joysticks don't take keys of the keyboard", binding_assign(2, 1, SDL_SCANCODE_Q) && player_device_button[0][0] == SDL_SCANCODE_Q);
    CHECK("the same button of two joysticks is two buttons", binding_assign(2, 2, 1) && player_device_button[3][0] == 1 &&
        player_device_button[2][0] == 0);
    CHECK("joysticks have only their buttons", !binding_assign(2, 0, BINDING_MAX_BUTTON));
    player_device_type[3] = BINDING_DEVICE_NONE;
    CHECK("players without a device get only empty slots", !binding_assign(3, 0, 5) && binding_assign(3, 0, 0));

    printf("Loading and saving\n");
    reset();
    memset(config, 0, sizeof(config));
    player_device_type[0] = BINDING_DEVICE_KEYBOARD;
    set_keys(0, wasd);
    player_device_button[0][8] = 300;
    binding_save(0, config);
    CHECK("keys are saved high byte first", config[256] == 0 && config[257] == SDL_SCANCODE_U &&
        config[256 + 16] == 1 && config[256 + 17] == 300 - 256);
    CHECK("saving the keyboard leaves the joystick's bytes alone", config[256 + 18] == 0 && config[256 + 24] == 0);
    memset(player_device_button[0], 0, sizeof(player_device_button[0]));
    binding_load(0, config);
    CHECK("keys load back", player_device_button[0][0] == SDL_SCANCODE_U && player_device_button[0][8] == 300);
    player_device_type[1] = BINDING_DEVICE_KEYBOARD;
    config[256 + 32 + 1] = SDL_SCANCODE_W;      // Taken by player 1
    config[256 + 32 + 3] = SDL_SCANCODE_UP;
    config[256 + 32 + 5] = SDL_SCANCODE_UP;     // Twice
    config[256 + 32 + 7] = SDL_SCANCODE_ESCAPE;
    config[256 + 32 + 8] = 0xFF;                // Not a key
    binding_load(1, config);
    CHECK("loading doesn't take another player's key", player_device_button[1][0] == 0 && player_device_button[0][5] == SDL_SCANCODE_W);
    CHECK("a key twice in the file goes to the later slot", player_device_button[1][1] == 0 && player_device_button[1][2] == SDL_SCANCODE_UP);
    CHECK("Escape and unknown keys load as empty", player_device_button[1][3] == 0 && player_device_button[1][4] == 0);
    player_device_type[2] = BINDING_DEVICE_JOYSTICK_1;
    for(i = 0; i < BINDING_SLOTS; i++) player_device_button[2][i] = (unsigned short) (i + 1);
    binding_save(2, config);
    CHECK("joystick buttons skip the device byte", config[256 + 64 + 18] == 1 && config[256 + 64 + 22] == 5 &&
        config[256 + 64 + 23] == 0 && config[256 + 64 + 24] == 6 && config[256 + 64 + 27] == 9);
    memset(player_device_button[2], 0, sizeof(player_device_button[2]));
    config[256 + 64 + 27] = 200;
    binding_load(2, config);
    CHECK("joystick buttons load back, unknown ones as empty", player_device_button[2][0] == 1 && player_device_button[2][7] == 8 &&
        player_device_button[2][8] == 0);

    printf("Listening\n");
    reset();
    player_device_type[0] = BINDING_DEVICE_KEYBOARD;
    player_device_type[1] = BINDING_DEVICE_KEYBOARD;
    player_device_type[2] = BINDING_DEVICE_JOYSTICK_1 + 1;
    set_keys(0, wasd);
    CHECK("nothing listens at first", binding_listening(0) == -1 && !binding_take_key(SDL_SCANCODE_Q));
    binding_listen(1, 4);
    CHECK("only the player's own slot listens", binding_listening(1) == 4 && binding_listening(0) == -1);
    CHECK("a key goes to the listening slot", binding_take_key(SDL_SCANCODE_W) && player_device_button[1][4] == SDL_SCANCODE_W &&
        player_device_button[0][5] == 0);
    CHECK("and then nothing listens", binding_listening(1) == -1 && !binding_take_key(SDL_SCANCODE_E));
    binding_listen(0, 0);
    CHECK("Escape cancels", binding_take_key(SDL_SCANCODE_ESCAPE) && player_device_button[0][0] == SDL_SCANCODE_U &&
        binding_listening(0) == -1);
    binding_listen(0, 0);
    binding_listen(1, 1);
    CHECK("listening for another slot stops the first", binding_listening(0) == -1 && binding_listening(1) == 1);
    binding_stop_listening();
    binding_listen(2, 3);
    CHECK("a joystick's slot says which joystick", binding_listening_joystick() == 1);
    CHECK("keys don't go to a joystick's slot", !binding_take_key(SDL_SCANCODE_Q) && binding_listening(2) == 3);
    CHECK("buttons of other joysticks don't either", !binding_take_button(0, 4) && binding_listening(2) == 3);
    CHECK("the joystick's button does", binding_take_button(1, 4) && player_device_button[2][3] == 4 && binding_listening(2) == -1);
    binding_listen(0, 0);
    CHECK("buttons don't go to a keyboard slot", binding_listening_joystick() == -1 && !binding_take_button(0, 4));
    for(i = 0; i < 20; i++) binding_frame();
    CHECK("listening stops when nobody asks", binding_listening(0) == -1);
    binding_listen(0, 0);
    for(i = 0; i < 20; i++) { binding_listening(0); binding_frame(); }
    CHECK("asking every frame keeps it listening", binding_listening(0) == 0);

    printf("Names\n");
    reset();
    player_device_type[0] = BINDING_DEVICE_KEYBOARD;
    player_device_type[1] = BINDING_DEVICE_JOYSTICK_1;
    player_device_button[0][0] = SDL_SCANCODE_Q;
    player_device_button[0][1] = SDL_SCANCODE_LSHIFT;
    player_device_button[0][2] = SDL_SCANCODE_KP_5;
    player_device_button[0][3] = SDL_SCANCODE_RCTRL;
    player_device_button[0][4] = SDL_SCANCODE_BACKSPACE;
    player_device_button[0][5] = SDL_SCANCODE_UP;
    player_device_button[1][0] = 3;
    player_device_button[1][1] = 20;
    player_device_button[1][2] = 29;
    CHECK("letters", strcmp(binding_name(0, 0), "Q") == 0);
    CHECK("left and right keys", strcmp(binding_name(0, 1), "LShift") == 0 && strcmp(binding_name(0, 3), "RCtrl") == 0);
    CHECK("keypad", strcmp(binding_name(0, 2), "KP 5") == 0);
    CHECK("long names fit", strcmp(binding_name(0, 4), "Backspace") == 0 && strlen(binding_name(0, 4)) <= BINDING_NAME_SIZE);
    CHECK("arrows", strcmp(binding_name(0, 5), "Up") == 0);
    CHECK("empty slots", strcmp(binding_name(0, 6), "-") == 0);
    CHECK("joystick buttons", strcmp(binding_name(1, 0), "Button 3") == 0 && strcmp(binding_name(1, 1), "DPad Up") == 0 &&
        strcmp(binding_name(1, 2), "RTrigger") == 0);
    binding_joystick_style[0] = BINDING_STYLE_XBOX;
    player_device_button[1][3] = 1;
    player_device_button[1][4] = 26;
    player_device_button[1][5] = 24;
    CHECK("game pad buttons", strcmp(binding_name(1, 3), "A") == 0 && strcmp(binding_name(1, 0), "X") == 0 &&
        strcmp(binding_name(1, 4), "LT") == 0 && strcmp(binding_name(1, 5), "RStick L") == 0);
    binding_joystick_style[0] = BINDING_STYLE_PLAYSTATION;
    CHECK("PlayStation buttons", strcmp(binding_name(1, 3), "Cross") == 0 && strcmp(binding_name(1, 0), "Square") == 0 &&
        strcmp(binding_name(1, 4), "L2") == 0 && strcmp(binding_name(1, 1), "DPad Up") == 0);
    player_device_button[1][6] = 19;
    CHECK("buttons without a name", strcmp(binding_name(1, 6), "Button 19") == 0);
    player_device_button[1][7] = BINDING_FIRST_AXIS + 4;
    player_device_button[1][8] = BINDING_MAX_BUTTON - 1;
    CHECK("axes of other joysticks", strcmp(binding_name(1, 7), "Axis 3-") == 0 && strcmp(binding_name(1, 8), "Axis 16+") == 0);
    for(i = 1; i < BINDING_MAX_BUTTON; i++)
    {
        player_device_button[1][0] = (unsigned short) i;
        binding_joystick_style[0] = BINDING_STYLE_XBOX;
        if(strlen(binding_name(1, 0)) > BINDING_NAME_SIZE) break;
        binding_joystick_style[0] = BINDING_STYLE_PLAYSTATION;
        if(strlen(binding_name(1, 0)) > BINDING_NAME_SIZE) break;
    }
    CHECK("every button's name fits", i == BINDING_MAX_BUTTON);
    binding_joystick_style[0] = BINDING_STYLE_NUMBERS;
    for(i = 1; i < SDL_NUM_SCANCODES; i++)
    {
        player_device_button[0][0] = (unsigned short) i;
        if(strlen(binding_name(0, 0)) > BINDING_NAME_SIZE) break;
    }
    CHECK("every key's name fits", i == SDL_NUM_SCANCODES);

    if(failures) printf("%d FAILED\n", failures);
    else printf("All passed\n");
    return failures ? 1 : 0;
}
