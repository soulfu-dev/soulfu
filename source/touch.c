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

// <ZZ> Touch screen controls, for any platform where SDL reports touch events (Android,
//      touch screen laptops and tablets).
//
//      The touch screen becomes a virtual SDL joystick, so it shows up in the Controls
//      window like any game pad (Joystk 1-4) and uses the joystick button bindings.  Its
//      stick and buttons are written straight into input.c's joystick state rather than
//      going through SDL's joystick events, which SDL drops while the window isn't focused.  When
//      the player using it is in the game, an overlay shows a stick on the lower left
//      and five buttons on the lower right:
//
//          button 1  bottom      (default binding: left hand)
//          button 2  right       (right hand)
//          button 3  left        (special 1)
//          button 4  top         (special 2)
//          button 5  small, top  (items)
//
//      and a small button on the upper right is the Escape key.
//
//      Touches anywhere else, and on any window, work like a mouse: a tap on a window
//      clicks it, holding a finger still on one is a right click (it uses an item), a drag
//      over the world turns the camera and a pinch with two fingers zooms.
//
//      What a finger does is decided where it lands, and it keeps doing that until it's
//      lifted.  Thumbs miss, so a touch next to the buttons presses the nearest one, the
//      camera only turns once a finger has moved a little, and only a clear change of the
//      distance between two fingers is a pinch.
//
//      A tap on a text field opens the system's on-screen keyboard, if it has one (Android).
//      What's typed there arrives as key events, like from a real keyboard.
//
//      While the Controls window waits for a button, the buttons show there too.
//
//      The virtual joystick is attached at startup when SDL knows a touch device, or
//      SOULFU_TOUCH=1 is set, so the default controls (player 1 on Joystk 1) pick it up
//      when no game pad is connected.  Otherwise it is attached on the first touch.
//
//      touch_setup                 - Attaches the virtual joystick if touch is available
//      touch_event                 - Handles an SDL finger event
//      touch_frame                 - Called once per drawn frame before the events
//      touch_pointer_active        - TRUE while a finger acts as the mouse
//      touch_owns_joystick         - TRUE for the touch joystick's SDL instance id
//      touch_draw                  - Draws the overlay
//      touch_note_window           - Remembers where a window is, called when it's drawn
//      touch_note_input            - The same for a text field, opens the keyboard

#include "soulfu.h"
#include "touch.h"

#define TOUCH_MAX_FINGER      10
#define TOUCH_NUM_BUTTON      5
#define TOUCH_ZONE_NONE       0
#define TOUCH_ZONE_STICK      1
#define TOUCH_ZONE_BUTTON     2     // + button number
#define TOUCH_ZONE_MENU       9     // The Escape button
#define TOUCH_ZONE_POINTER    10    // Waiting to see what's under the finger
#define TOUCH_ZONE_CLICK      11    // Mouse button held on a window
#define TOUCH_ZONE_CAMERA     12    // Turning the camera
#define TOUCH_ZONE_HELD       13    // Was a click, but became a right click
#define TOUCH_STICK_RADIUS    40.0f // In virtual screen units (the screen is 300 high)
#define TOUCH_BUTTON_RADIUS   19.0f
#define TOUCH_ITEMS_RADIUS    13.0f
#define TOUCH_MENU_RADIUS     10.0f
#define TOUCH_RIGHT_BUTTON    2     // As in mouse_down (1 is the middle one, which clears text fields)
#define TOUCH_HOLD_TIME       500   // ms until holding still is a right click
#define TOUCH_HOLD_MOVE       6.0f  // How still, in virtual units
#define TOUCH_TAP_TIME        1500  // ms a text field has to become active after a tap (network games take a while)
#define TOUCH_MAX_WINDOW      64
#define TOUCH_BUTTON_GUARD    15.0f // A touch this far from a button still presses the nearest one
#define TOUCH_CAMERA_SWIPE    32768.0f // How far a drag across the whole screen turns the camera (180 degrees)
#define TOUCH_CAMERA_GLIDE    8.0f  // After a flick the camera goes on as far as it turned in this many 60ths of a second
#define TOUCH_CAMERA_MOVE     6.0f  // Virtual units a finger has to move before it turns the camera
#define TOUCH_ZOOM_CLOSEST    20.0f // Virtual units between two fingers that count as together
#define TOUCH_ZOOM_MOVE       12.0f // Virtual units the distance of two fingers has to change before they zoom

typedef struct
{
    unsigned char used;
    unsigned char zone;
    SDL_FingerID id;
    float x, y;                     // Virtual screen position
    float start_x, start_y;
    Uint32 start_time;
    unsigned char dragging;         // Moved far enough to turn the camera
} TOUCH_FINGER;

static TOUCH_FINGER touch_finger[TOUCH_MAX_FINGER];
static SDL_Joystick* touch_joystick = NULL;
static SDL_JoystickID touch_joystick_id = -1;
static unsigned char touch_seen = FALSE;            // Any finger event so far (shows the overlay)
static float touch_stick_x, touch_stick_y;          // Where the stick's base is right now
static unsigned char touch_button_held[TOUCH_NUM_BUTTON];
static unsigned char touch_click_pending = FALSE;   // Finger lifted before its click was pressed
static float touch_pinch_distance = 0.0f;           // Between two fingers on the world
static unsigned char touch_pinching = FALSE;        // It changed enough to zoom
static float touch_turn_rest[2];                    // Fractions of a turn that are still to do
static float touch_turned[2];                       // How far fingers turned the camera since the last frame
static float touch_turn_speed[2];                   // ...and lately, per 60th of a second
static unsigned char touch_stick_logged = FALSE;
static unsigned char touch_right_click = 0;         // Steps of a right click, 0 for none
static float touch_window[TOUCH_MAX_WINDOW][4];     // Where windows were in the last frame
static int touch_num_window = 0;
static float touch_new_window[TOUCH_MAX_WINDOW][4]; // And in the one that's being drawn
static int touch_num_new_window = 0;
static unsigned char touch_tapped = FALSE;          // A tap that may have been on a text field
static float touch_tap_x, touch_tap_y;
static Uint32 touch_tap_time;
static unsigned char touch_keyboard = FALSE;        // We opened the on-screen keyboard
static int touch_keyboard_unused = 0;               // Frames since a text field was active

//-----------------------------------------------------------------------------------------------
static void touch_attach(void)
{
    // <ZZ> Attaches the virtual joystick.  SDL sends a device added event for it, which
    //      makes input.c reopen its joystick list...
    int device_index;

    if(touch_joystick) return;
    device_index = SDL_JoystickAttachVirtual(SDL_JOYSTICK_TYPE_GAMECONTROLLER, 2, TOUCH_NUM_BUTTON, 0);
    if(device_index < 0)
    {
        log_message("ERROR:  Couldn't attach the touch controls joystick: %s", SDL_GetError());
        return;
    }
    touch_joystick = SDL_JoystickOpen(device_index);
    touch_joystick_id = touch_joystick ? SDL_JoystickInstanceID(touch_joystick) : -1;
    log_message("INFO:   Touch controls attached as joystick %d", device_index+1);
}

//-----------------------------------------------------------------------------------------------
void touch_setup(void)
{
    // <ZZ> Attaches the touch joystick right away when the platform has a touch screen,
    //      so the saved controls can use it from the start...
    const char* forced = getenv("SOULFU_TOUCH");
    int i;

    repeat(i, TOUCH_MAX_FINGER) { touch_finger[i].used = FALSE; }
    repeat(i, TOUCH_NUM_BUTTON) { touch_button_held[i] = FALSE; }
    if((forced && forced[0] == '1') || SDL_GetNumTouchDevices() > 0)
    {
        touch_attach();
    }
}

//-----------------------------------------------------------------------------------------------
static int touch_joystick_number(void)
{
    // <ZZ> Returns the number of the touch joystick in input.c's list, or -1...
    int i;

    if(!touch_joystick) return -1;
    repeat(i, MAX_JOYSTICK)
    {
        if(i < num_joystick && joystick_structure[i] && joystick_instance_id_mapping[i] == touch_joystick_id)
        {
            return i;
        }
    }
    return -1;
}

//-----------------------------------------------------------------------------------------------
static unsigned char touch_controls_active(void)
{
    // <ZZ> The stick and buttons only take touches when a player in the game uses them...
    int i, joystick;

    if(!play_game_active) return FALSE;
    joystick = touch_joystick_number();
    if(joystick < 0) return FALSE;
    repeat(i, MAX_LOCAL_PLAYER)
    {
        if(player_device_type[i] == PLAYER_DEVICE_JOYSTICK_1 + joystick) return TRUE;
    }
    return FALSE;
}

//-----------------------------------------------------------------------------------------------
static unsigned char touch_binding_active(void)
{
    // <ZZ> TRUE while the Controls window waits for a button of the touch joystick...
    int i, j, joystick;

    if(play_game_active) return FALSE;
    joystick = touch_joystick_number();
    if(joystick < 0) return FALSE;
    repeat(i, MAX_LOCAL_PLAYER)
    {
        if(player_device_type[i] != PLAYER_DEVICE_JOYSTICK_1 + joystick) continue;
        repeat(j, MAX_PLAYER_DEVICE_BUTTON) if(player_device_button[i][j] == 0) return TRUE;
    }
    return FALSE;
}

//-----------------------------------------------------------------------------------------------
void touch_note_window(float x, float y, float right, float bottom)
{
    float* window;
    if(touch_num_new_window >= TOUCH_MAX_WINDOW) return;
    window = touch_new_window[touch_num_new_window++];
    window[0] = x;
    window[1] = y;
    window[2] = right;
    window[3] = bottom;
}

//-----------------------------------------------------------------------------------------------
static unsigned char touch_window_at(float x, float y)
{
    int i;

    repeat(i, touch_num_window)
    {
        if(x > touch_window[i][0] && y > touch_window[i][1] && x < touch_window[i][2] && y < touch_window[i][3]) return TRUE;
    }
    return FALSE;
}

//-----------------------------------------------------------------------------------------------
static void touch_open_keyboard(float x, float y, float w, float h)
{
    // <ZZ> The system scrolls the screen if the keyboard would cover the text field...
    SDL_Rect rect;
    int window_w, window_h;

    if(!touch_keyboard) log_message("INFO:   Opening the on-screen keyboard");
    touch_keyboard = TRUE;
    touch_keyboard_unused = 0;
    if(!SDL_HasScreenKeyboardSupport()) return;
    SDL_GetWindowSize(main_window, &window_w, &window_h);
    rect.x = (int) (x * window_w / virtual_x);
    rect.y = (int) (y * window_h / virtual_y);
    rect.w = (int) (w * window_w / virtual_x);
    rect.h = (int) (h * window_h / virtual_y);
    SDL_SetTextInputRect(&rect);
    SDL_StartTextInput();
}

//-----------------------------------------------------------------------------------------------
void touch_note_input(float x, float y, float w, float h, int active)
{
    // <ZZ> Tapping a text field makes it active; that's when it needs a keyboard...
    if(!active) return;
    touch_keyboard_unused = 0;
    if(touch_tapped && touch_tap_x > x && touch_tap_y > y && touch_tap_x < x+w && touch_tap_y < y+h)
    {
        touch_tapped = FALSE;
        touch_open_keyboard(x, y, w, h);
    }
}

//-----------------------------------------------------------------------------------------------
static void touch_tap(TOUCH_FINGER* finger)
{
    touch_tapped = TRUE;
    touch_tap_x = finger->x;
    touch_tap_y = finger->y;
    touch_tap_time = SDL_GetTicks();
}

//-----------------------------------------------------------------------------------------------
static void touch_menu_position(float* x, float* y)
{
    // <ZZ> Left of the map button...
    *x = virtual_x - 50.0f;
    *y = 14.0f;
}

//-----------------------------------------------------------------------------------------------
static unsigned char touch_menu_at(float x, float y)
{
    float menu_x, menu_y, r = TOUCH_MENU_RADIUS * 1.25f;

    if(!play_game_active) return FALSE;
    touch_menu_position(&menu_x, &menu_y);
    return ((x-menu_x)*(x-menu_x) + (y-menu_y)*(y-menu_y) <= r*r);
}

//-----------------------------------------------------------------------------------------------
static void touch_press_escape(void)
{
    SDL_Event event;

    SDL_zero(event);
    event.key.keysym.scancode = SDL_SCANCODE_ESCAPE;
    event.key.keysym.sym = SDLK_ESCAPE;
    event.type = SDL_KEYDOWN;
    event.key.state = SDL_PRESSED;
    SDL_PushEvent(&event);
    event.type = SDL_KEYUP;
    event.key.state = SDL_RELEASED;
    SDL_PushEvent(&event);
}

//-----------------------------------------------------------------------------------------------
static void touch_layout(float* stick_x, float* stick_y, float button_xy[TOUCH_NUM_BUTTON][2], float button_radius[TOUCH_NUM_BUTTON])
{
    // <ZZ> Positions of the stick's resting place and the buttons, in virtual screen units...
    float cx = virtual_x - 62.0f;
    float cy = virtual_y - 62.0f;
    float spread = 34.0f;

    *stick_x = 70.0f;
    *stick_y = virtual_y - 70.0f;
    button_xy[0][X] = cx;          button_xy[0][Y] = cy + spread;
    button_xy[1][X] = cx + spread; button_xy[1][Y] = cy;
    button_xy[2][X] = cx - spread; button_xy[2][Y] = cy;
    button_xy[3][X] = cx;          button_xy[3][Y] = cy - spread;
    button_xy[4][X] = cx + spread; button_xy[4][Y] = cy - spread - 22.0f;
    button_radius[0] = button_radius[1] = button_radius[2] = button_radius[3] = TOUCH_BUTTON_RADIUS;
    button_radius[4] = TOUCH_ITEMS_RADIUS;
}

//-----------------------------------------------------------------------------------------------
static int touch_button_at(float x, float y)
{
    // <ZZ> Returns the button under x,y (a little forgiving), or -1...
    float stick_x, stick_y, button_xy[TOUCH_NUM_BUTTON][2], button_radius[TOUCH_NUM_BUTTON];
    float dx, dy, r;
    int i;

    touch_layout(&stick_x, &stick_y, button_xy, button_radius);
    repeat(i, TOUCH_NUM_BUTTON)
    {
        dx = x - button_xy[i][X];
        dy = y - button_xy[i][Y];
        r = button_radius[i] * 1.25f;
        if(dx*dx + dy*dy <= r*r) return i;
    }
    return -1;
}

//-----------------------------------------------------------------------------------------------
static int touch_button_near(float x, float y)
{
    // <ZZ> Returns the button closest to x,y, if that's between or next to the buttons, or -1...
    float stick_x, stick_y, button_xy[TOUCH_NUM_BUTTON][2], button_radius[TOUCH_NUM_BUTTON];
    float dx, dy, distance, best_distance = 0.0f;
    int i, best = -1;

    touch_layout(&stick_x, &stick_y, button_xy, button_radius);
    repeat(i, TOUCH_NUM_BUTTON)
    {
        dx = x - button_xy[i][X];
        dy = y - button_xy[i][Y];
        distance = sqrtf(dx*dx + dy*dy) - button_radius[i];
        if(best < 0 || distance < best_distance)
        {
            best = i;
            best_distance = distance;
        }
    }
    if(best_distance <= TOUCH_BUTTON_GUARD) return best;
    // Nor is there room for anything else in the corner of the screen...
    if(x > button_xy[0][X] && y > button_xy[1][Y]) return best;
    return -1;
}

//-----------------------------------------------------------------------------------------------
static unsigned char touch_in_stick_area(float x, float y)
{
    // <ZZ> The stick can be grabbed anywhere in the lower left part of the screen...
    return (x < virtual_x * 0.4f && y > virtual_y * 0.45f);
}

//-----------------------------------------------------------------------------------------------
unsigned char touch_owns_joystick(SDL_JoystickID instance_id)
{
    return (touch_joystick != NULL && instance_id == touch_joystick_id);
}

//-----------------------------------------------------------------------------------------------
static void touch_set_stick(float x, float y)
{
    float dx = (x - touch_stick_x) / TOUCH_STICK_RADIUS;
    float dy = (y - touch_stick_y) / TOUCH_STICK_RADIUS;
    float length = sqrtf(dx*dx + dy*dy);
    int joystick = touch_joystick_number();

    if(length > 1.0f) { dx /= length;  dy /= length; }
    if(length < 0.15f) { dx = 0.0f;  dy = 0.0f; }  // A small dead zone...
    if(joystick >= 0)
    {
        joystick_position_xy[joystick][X] = dx;
        joystick_position_xy[joystick][Y] = dy;
    }
    if(!touch_stick_logged && length > 0.5f)
    {
        log_message("INFO:   Touch stick moved");
        touch_stick_logged = TRUE;
    }
}

//-----------------------------------------------------------------------------------------------
static void touch_update_buttons(void)
{
    // <ZZ> A button is down while any finger that started on it stays on it...
    unsigned char held[TOUCH_NUM_BUTTON];
    int i, button;
    int joystick = touch_joystick_number();

    repeat(i, TOUCH_NUM_BUTTON) { held[i] = FALSE; }
    repeat(i, TOUCH_MAX_FINGER)
    {
        if(touch_finger[i].used && touch_finger[i].zone >= TOUCH_ZONE_BUTTON && touch_finger[i].zone < TOUCH_ZONE_BUTTON + TOUCH_NUM_BUTTON)
        {
            held[touch_finger[i].zone - TOUCH_ZONE_BUTTON] = TRUE;
        }
    }
    repeat(button, TOUCH_NUM_BUTTON)
    {
        if(held[button] != touch_button_held[button])
        {
            touch_button_held[button] = held[button];
            if(joystick < 0) continue;
            // Buttons are numbered from 1 in input.c, like SDL button 0 is Btn1...
            if(held[button])
            {
                joystick_button_pressed[joystick][button+1] = TRUE;
                joystick_button_down[joystick][button+1] = TRUE;
                last_btn_pressed = button+1;
            }
            else
            {
                joystick_button_unpressed[joystick][button+1] = TRUE;
                joystick_button_down[joystick][button+1] = FALSE;
            }
        }
    }
}

//-----------------------------------------------------------------------------------------------
static TOUCH_FINGER* touch_pointer_finger(void)
{
    int i;

    repeat(i, TOUCH_MAX_FINGER)
    {
        if(touch_finger[i].used && touch_finger[i].zone >= TOUCH_ZONE_POINTER) return &touch_finger[i];
    }
    return NULL;
}

//-----------------------------------------------------------------------------------------------
static int touch_camera_fingers(TOUCH_FINGER** first, TOUCH_FINGER** second)
{
    // <ZZ> Returns how many fingers turn the camera, and the first two of them...
    int i, count = 0;

    *first = *second = NULL;
    repeat(i, TOUCH_MAX_FINGER)
    {
        if(touch_finger[i].used && touch_finger[i].zone == TOUCH_ZONE_CAMERA)
        {
            if(count == 0) *first = &touch_finger[i];
            if(count == 1) *second = &touch_finger[i];
            count++;
        }
    }
    return count;
}

//-----------------------------------------------------------------------------------------------
static float touch_finger_moved(TOUCH_FINGER* finger)
{
    float dx = finger->x - finger->start_x;
    float dy = finger->y - finger->start_y;
    return sqrtf(dx*dx + dy*dy);
}

//-----------------------------------------------------------------------------------------------
static void touch_camera_start(TOUCH_FINGER* finger)
{
    // <ZZ> A finger landed on the world...
    TOUCH_FINGER* first;
    TOUCH_FINGER* second;
    int i;

    finger->zone = TOUCH_ZONE_CAMERA;
    finger->dragging = FALSE;
    if(touch_camera_fingers(&first, &second) == 1)
    {
        // It catches a camera that still glides...
        repeat(i, 2)
        {
            camera_rotation_add_xy[i] = 0;
            touch_turn_rest[i] = touch_turned[i] = touch_turn_speed[i] = 0.0f;
        }
    }
    else
    {
        touch_pinching = FALSE;
        touch_pinch_distance = sqrtf((first->x-second->x)*(first->x-second->x) + (first->y-second->y)*(first->y-second->y));
    }
}

//-----------------------------------------------------------------------------------------------
static void touch_camera_turn(float dx, float dy)
{
    // <ZZ> Turns the camera along with a finger, right away...
    float rate = TOUCH_CAMERA_SWIPE / virtual_x;
    float turn[2];
    int i, whole, tilt;

    turn[X] = dx * rate;
    turn[Y] = -dy * rate;
    repeat(i, 2)
    {
        touch_turned[i] += turn[i];
        touch_turn_rest[i] += turn[i];
        whole = (int) touch_turn_rest[i];
        touch_turn_rest[i] -= whole;
        if(i == X)
        {
            camera_rotation_xy[X] += whole;
        }
        else
        {
            tilt = camera_rotation_xy[Y] + whole;
            clip(MIN_CAMERA_Y, tilt, MAX_CAMERA_Y);
            camera_rotation_xy[Y] = (unsigned short) tilt;
        }
    }
}

//-----------------------------------------------------------------------------------------------
static void touch_camera_move(TOUCH_FINGER* finger, float dx, float dy)
{
    // <ZZ> A finger on the world moved...  One turns the camera, two zoom.
    TOUCH_FINGER* first;
    TOUCH_FINGER* second;
    TOUCH_FINGER* late;
    float distance;

    if(touch_camera_fingers(&first, &second) >= 2)
    {
        distance = sqrtf((first->x-second->x)*(first->x-second->x) + (first->y-second->y)*(first->y-second->y));
        if(!touch_pinching)
        {
            // While one finger turns the camera, another that just rests there isn't a pinch...
            late = first->dragging ? second : (second->dragging ? first : NULL);
            if(fabsf(distance - touch_pinch_distance) > TOUCH_ZOOM_MOVE && (late == NULL || touch_finger_moved(late) > TOUCH_CAMERA_MOVE))
            {
                touch_pinching = TRUE;
                touch_pinch_distance = distance;
            }
        }
        if(touch_pinching)
        {
            // Fingers twice as far apart bring everything twice as close, and it stays like that...
            if(distance < TOUCH_ZOOM_CLOSEST) distance = TOUCH_ZOOM_CLOSEST;
            if(touch_pinch_distance < TOUCH_ZOOM_CLOSEST) touch_pinch_distance = TOUCH_ZOOM_CLOSEST;
            camera_to_distance *= touch_pinch_distance / distance;
            clip(MIN_CAMERA_DISTANCE, camera_to_distance, MAX_CAMERA_DISTANCE);
            camera_rest_distance = camera_to_distance;
            touch_pinch_distance = distance;
            return;
        }
        if(!finger->dragging) return;
    }
    if(finger->dragging)
    {
        touch_camera_turn(dx, dy);
    }
    else if(touch_finger_moved(finger) > TOUCH_CAMERA_MOVE)
    {
        // From here on, so that the camera doesn't jump...
        finger->dragging = TRUE;
    }
}

//-----------------------------------------------------------------------------------------------
static void touch_camera_stop(TOUCH_FINGER* finger)
{
    // <ZZ> A finger on the world was lifted (and isn't used any more)...
    TOUCH_FINGER* first;
    TOUCH_FINGER* second;
    int i;

    if(touch_pinching)
    {
        // The other one has to start again to turn the camera, as it's likely to be lifted too...
        touch_pinching = FALSE;
        if(touch_camera_fingers(&first, &second) > 0)
        {
            first->dragging = FALSE;
            first->start_x = first->x;
            first->start_y = first->y;
        }
    }
    else if(finger->dragging)
    {
        // Let the camera glide on if the finger was still moving...
        repeat(i, 2) { camera_rotation_add_xy[i] = (int) (touch_turn_speed[i] * TOUCH_CAMERA_GLIDE); }
    }
}

//-----------------------------------------------------------------------------------------------
static void touch_camera_measure(void)
{
    // <ZZ> Works out how fast fingers turn the camera, called once per drawn frame...
    static Uint64 last = 0;
    Uint64 now = SDL_GetPerformanceCounter();
    float frames = testhook_fixed_step() ? 1.0f : (float) ((double) (now - last) * 60.0 / (double) SDL_GetPerformanceFrequency());
    float keep;
    int i;

    last = now;
    if(frames <= 0.0f) return;
    keep = (float) pow(0.6f, frames);
    repeat(i, 2)
    {
        touch_turn_speed[i] = touch_turn_speed[i]*keep + (touch_turned[i]/frames)*(1.0f-keep);
        touch_turned[i] = 0.0f;
    }
}

//-----------------------------------------------------------------------------------------------
unsigned char touch_pointer_active(void)
{
    // <ZZ> TRUE while a finger holds the mouse button, so input.c doesn't let the real
    //      mouse's state undo it...
    return (touch_pointer_finger() != NULL || touch_click_pending || touch_right_click);
}

//-----------------------------------------------------------------------------------------------
void touch_frame(void)
{
    // <ZZ> Called once per drawn frame, before the events.  A finger that just went down
    //      on the world or a window has had a frame for the windows to see the cursor under
    //      it, so now we know which it is: a click on a window, or a camera drag...
    TOUCH_FINGER* finger;

    memcpy(touch_window, touch_new_window, sizeof(touch_window));
    touch_num_window = touch_num_new_window;
    touch_num_new_window = 0;
    touch_camera_measure();

    if(touch_tapped && SDL_GetTicks() - touch_tap_time > TOUCH_TAP_TIME) touch_tapped = FALSE;
    if(touch_keyboard && ++touch_keyboard_unused > 10)
    {
        log_message("INFO:   Closing the on-screen keyboard");
        touch_keyboard = FALSE;
        if(SDL_HasScreenKeyboardSupport()) SDL_StopTextInput();
    }

    if(touch_right_click)
    {
        // The left button went up, which puts down a dragged item.  Give the windows time for that...
        touch_right_click++;
        if(touch_right_click == 4)
        {
            mouse_pressed[TOUCH_RIGHT_BUTTON] = TRUE;
            mouse_down[TOUCH_RIGHT_BUTTON] = TRUE;
        }
        if(touch_right_click == 5)
        {
            mouse_down[TOUCH_RIGHT_BUTTON] = FALSE;
            mouse_unpressed[TOUCH_RIGHT_BUTTON] = TRUE;
            touch_right_click = 0;
        }
        return;
    }

    if(touch_click_pending)
    {
        // A quick tap: press on the frame after the cursor moved, release on the next...
        if(!mouse_down[BUTTON0])
        {
            mouse_pressed[BUTTON0] = TRUE;
            mouse_down[BUTTON0] = TRUE;
        }
        else
        {
            mouse_down[BUTTON0] = FALSE;
            mouse_unpressed[BUTTON0] = TRUE;
            touch_click_pending = FALSE;
        }
        return;
    }

    finger = touch_pointer_finger();
    if(finger && finger->zone == TOUCH_ZONE_POINTER)
    {
        if(mouse_last_object == NULL && play_game_active)
        {
            touch_camera_start(finger);
        }
        else
        {
            finger->zone = TOUCH_ZONE_CLICK;
            mouse_pressed[BUTTON0] = TRUE;
            mouse_down[BUTTON0] = TRUE;
        }
    }
    else if(finger && finger->zone == TOUCH_ZONE_CLICK && mouse_last_item != DRAG_ITEM && SDL_GetTicks() - finger->start_time > TOUCH_HOLD_TIME &&
            fabsf(finger->x - finger->start_x) < TOUCH_HOLD_MOVE && fabsf(finger->y - finger->start_y) < TOUCH_HOLD_MOVE)
    {
        finger->zone = TOUCH_ZONE_HELD;
        mouse_down[BUTTON0] = FALSE;
        mouse_unpressed[BUTTON0] = TRUE;
        touch_right_click = 1;
        log_message("INFO:   Touch held for a right click");
    }
}

//-----------------------------------------------------------------------------------------------
void touch_event(SDL_Event* event)
{
    // <ZZ> Handles SDL_FINGERDOWN, SDL_FINGERMOTION and SDL_FINGERUP...
    TOUCH_FINGER* finger = NULL;
    TOUCH_FINGER* first;
    TOUCH_FINGER* second;
    TOUCH_FINGER* pointer;
    float x, y, dx, dy;
    int i, button;
    unsigned char on_window;

    if(!touch_seen)
    {
        touch_seen = TRUE;
        touch_attach();
    }
    x = event->tfinger.x * virtual_x;
    y = event->tfinger.y * virtual_y;
    repeat(i, TOUCH_MAX_FINGER)
    {
        if(touch_finger[i].used && touch_finger[i].id == event->tfinger.fingerId) finger = &touch_finger[i];
    }

    if(event->type == SDL_FINGERDOWN)
    {
        if(finger == NULL)
        {
            repeat(i, TOUCH_MAX_FINGER)
            {
                if(!touch_finger[i].used) { finger = &touch_finger[i];  break; }
            }
            if(finger == NULL) return;
        }
        finger->used = TRUE;
        finger->id = event->tfinger.fingerId;
        finger->x = x;
        finger->y = y;
        finger->start_x = x;
        finger->start_y = y;
        finger->start_time = SDL_GetTicks();
        finger->zone = TOUCH_ZONE_NONE;
        // Windows go first, or whatever is in them couldn't be clicked...
        on_window = touch_window_at(x, y);
        button = touch_binding_active() ? touch_button_at(x, y) : -1;
        if(touch_controls_active() && !on_window) button = touch_button_near(x, y);
        pointer = touch_pointer_finger();
        if(!on_window && touch_menu_at(x, y))
        {
            finger->zone = TOUCH_ZONE_MENU;
            touch_press_escape();
        }
        else if(button >= 0)
        {
            finger->zone = TOUCH_ZONE_BUTTON + button;
            touch_update_buttons();
        }
        else if(touch_controls_active() && !on_window && touch_in_stick_area(x, y))
        {
            // The stick's base jumps to where the thumb lands...
            finger->zone = TOUCH_ZONE_STICK;
            touch_stick_x = x;
            touch_stick_y = y;
            touch_set_stick(x, y);
        }
        else if(!on_window && touch_camera_fingers(&first, &second) > 0)
        {
            // A second finger on the world, maybe a pinch to zoom...
            touch_camera_start(finger);
        }
        else if(!on_window && play_game_active && pointer && pointer->zone == TOUCH_ZONE_POINTER && !touch_window_at(pointer->x, pointer->y))
        {
            // Both landed since the last frame...
            touch_camera_start(pointer);
            touch_camera_start(finger);
        }
        else if(pointer == NULL && !touch_click_pending && !touch_right_click)
        {
            // This finger is the mouse...  Move the cursor now, decide in touch_frame()...
            finger->zone = TOUCH_ZONE_POINTER;
            mouse_idle_timer = 0;
            mouse_x = x;
            mouse_y = y;
        }
        return;
    }

    if(finger == NULL) return;

    if(event->type == SDL_FINGERMOTION)
    {
        dx = x - finger->x;
        dy = y - finger->y;
        finger->x = x;
        finger->y = y;
        if(finger->zone == TOUCH_ZONE_STICK)
        {
            touch_set_stick(x, y);
        }
        else if(finger->zone == TOUCH_ZONE_POINTER || finger->zone == TOUCH_ZONE_CLICK)
        {
            mouse_idle_timer = 0;
            mouse_x = x;
            mouse_y = y;
        }
        else if(finger->zone == TOUCH_ZONE_CAMERA)
        {
            touch_camera_move(finger, dx, dy);
        }
        return;
    }

    // SDL_FINGERUP...
    finger->used = FALSE;
    if(finger->zone == TOUCH_ZONE_STICK)
    {
        touch_set_stick(touch_stick_x, touch_stick_y);  // Back to the middle...
    }
    else if(finger->zone >= TOUCH_ZONE_BUTTON && finger->zone < TOUCH_ZONE_BUTTON + TOUCH_NUM_BUTTON)
    {
        touch_update_buttons();
    }
    else if(finger->zone == TOUCH_ZONE_POINTER)
    {
        // Lifted before touch_frame() decided...  Treat it as a tap on whatever is there...
        mouse_x = x;
        mouse_y = y;
        touch_click_pending = TRUE;
        touch_tap(finger);
    }
    else if(finger->zone == TOUCH_ZONE_CLICK)
    {
        mouse_x = x;
        mouse_y = y;
        touch_tap(finger);
        if(mouse_down[BUTTON0])
        {
            mouse_down[BUTTON0] = FALSE;
            mouse_unpressed[BUTTON0] = TRUE;
        }
    }
    else if(finger->zone == TOUCH_ZONE_CAMERA)
    {
        touch_camera_stop(finger);
    }
}

//-----------------------------------------------------------------------------------------------
static void touch_draw_circle(float cx, float cy, float r, float red, float green, float blue, float alpha)
{
    int i;
    float theta;

    gfx_color4f(red, green, blue, alpha);
    display_start_fan();
        gfx_vertex2f(cx, cy);
        for(i = 0; i <= 24; i++)
        {
            theta = 2.0f * 3.1415926f * (float) i / 24.0f;
            gfx_vertex2f(cx + r * cosf(theta), cy + r * sinf(theta));
        }
    display_end();
}

//-----------------------------------------------------------------------------------------------
void touch_draw(void)
{
    // <ZZ> Draws the stick and buttons once a finger has touched the screen, while a player
    //      in the game uses the touch joystick, and the menu button for anybody in the game...
    static const char* labels[TOUCH_NUM_BUTTON] = { "1", "2", "3", "4", "5" };
    float stick_x, stick_y, button_xy[TOUCH_NUM_BUTTON][2], button_radius[TOUCH_NUM_BUTTON];
    float knob_x, knob_y, scale, menu_x, menu_y;
    int i, joystick;
    unsigned char pad, buttons;
    TOUCH_FINGER* stick_finger = NULL;

    pad = touch_controls_active();
    buttons = (pad || touch_binding_active());
    if(!touch_seen || (!buttons && !play_game_active)) return;
    joystick = touch_joystick_number();
    touch_layout(&stick_x, &stick_y, button_xy, button_radius);
    repeat(i, TOUCH_MAX_FINGER)
    {
        if(touch_finger[i].used && touch_finger[i].zone == TOUCH_ZONE_STICK) stick_finger = &touch_finger[i];
    }
    if(stick_finger)
    {
        stick_x = touch_stick_x;
        stick_y = touch_stick_y;
    }
    knob_x = stick_x;
    knob_y = stick_y;
    if(joystick >= 0)
    {
        knob_x += joystick_position_xy[joystick][X] * TOUCH_STICK_RADIUS;
        knob_y += joystick_position_xy[joystick][Y] * TOUCH_STICK_RADIUS;
    }

    gfx_matrix_mode(GFX_PROJECTION);
    gfx_push_matrix();
    gfx_load_identity();
    gfx_ortho(0.0, virtual_x, virtual_y, 0.0, -1.0, 1.0);
    gfx_matrix_mode(GFX_MODELVIEW);
    gfx_push_matrix();
    gfx_load_identity();
    display_zbuffer_off();
    display_texture_off();
    display_blend_trans();

    if(pad)
    {
        touch_draw_circle(stick_x, stick_y, TOUCH_STICK_RADIUS, 1.0f, 1.0f, 1.0f, 0.2f);
        touch_draw_circle(knob_x, knob_y, TOUCH_STICK_RADIUS * 0.4f, 1.0f, 1.0f, 1.0f, 0.5f);
    }
    if(play_game_active)
    {
        // Three bars, like the menu button of most apps...
        touch_menu_position(&menu_x, &menu_y);
        touch_draw_circle(menu_x, menu_y, TOUCH_MENU_RADIUS, 0.2f, 0.7f, 1.0f, 0.3f);
        gfx_color4f(1.0f, 1.0f, 1.0f, 0.8f);
        for(i = -1; i <= 1; i++)
        {
            display_start_fan();
                gfx_vertex2f(menu_x - 5.0f, menu_y + i*4.0f - 1.0f);
                gfx_vertex2f(menu_x + 5.0f, menu_y + i*4.0f - 1.0f);
                gfx_vertex2f(menu_x + 5.0f, menu_y + i*4.0f + 1.0f);
                gfx_vertex2f(menu_x - 5.0f, menu_y + i*4.0f + 1.0f);
            display_end();
        }
    }
    repeat(i, (buttons ? TOUCH_NUM_BUTTON : 0))
    {
        touch_draw_circle(button_xy[i][X], button_xy[i][Y], button_radius[i], 0.2f, 0.7f, 1.0f, touch_button_held[i] ? 0.8f : 0.3f);
    }

    // Button numbers, as the Controls window shows bindings (Btn1-Btn5)...
    display_texture_on();
    display_pick_texture(texture_ascii);
    gfx_color4f(1.0f, 1.0f, 1.0f, 0.8f);
    repeat(i, (buttons ? TOUCH_NUM_BUTTON : 0))
    {
        scale = (i < 4) ? 10.0f : 8.0f;
        display_font(labels[i][0], button_xy[i][X] - scale*0.5f, button_xy[i][Y] - scale*0.5f, scale);
    }

    display_blend_off();
    display_zbuffer_on();
    gfx_pop_matrix();
    gfx_matrix_mode(GFX_PROJECTION);
    gfx_pop_matrix();
    gfx_matrix_mode(GFX_MODELVIEW);
}
