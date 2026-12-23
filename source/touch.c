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
//      Touches anywhere else work like a mouse: a tap on a window clicks it, a drag over
//      the world turns the camera and a pinch with two fingers zooms.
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

#include "soulfu.h"

#define TOUCH_MAX_FINGER      10
#define TOUCH_NUM_BUTTON      5
#define TOUCH_ZONE_NONE       0
#define TOUCH_ZONE_STICK      1
#define TOUCH_ZONE_BUTTON     2     // + button number
#define TOUCH_ZONE_POINTER    10    // Waiting to see what's under the finger
#define TOUCH_ZONE_CLICK      11    // Mouse button held on a window
#define TOUCH_ZONE_CAMERA     12    // Turning the camera
#define TOUCH_STICK_RADIUS    40.0f // In virtual screen units (the screen is 300 high)
#define TOUCH_BUTTON_RADIUS   19.0f
#define TOUCH_ITEMS_RADIUS    13.0f
#define TOUCH_CAMERA_RATE     6.0f  // Camera turn per virtual unit dragged
#define TOUCH_ZOOM_RATE       1.5f  // Camera distance per virtual unit pinched

typedef struct
{
    unsigned char used;
    unsigned char zone;
    SDL_FingerID id;
    float x, y;                     // Virtual screen position
} TOUCH_FINGER;

static TOUCH_FINGER touch_finger[TOUCH_MAX_FINGER];
static SDL_Joystick* touch_joystick = NULL;
static SDL_JoystickID touch_joystick_id = -1;
static unsigned char touch_seen = FALSE;            // Any finger event so far (shows the overlay)
static float touch_stick_x, touch_stick_y;          // Where the stick's base is right now
static unsigned char touch_button_held[TOUCH_NUM_BUTTON];
static unsigned char touch_click_pending = FALSE;   // Finger lifted before its click was pressed
static float touch_pinch_distance = 0.0f;
static unsigned char touch_stick_logged = FALSE;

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
unsigned char touch_pointer_active(void)
{
    // <ZZ> TRUE while a finger holds the mouse button, so input.c doesn't let the real
    //      mouse's state undo it...
    return (touch_pointer_finger() != NULL || touch_click_pending);
}

//-----------------------------------------------------------------------------------------------
void touch_frame(void)
{
    // <ZZ> Called once per drawn frame, before the events.  A finger that just went down
    //      on the world or a window has had a frame for the windows to see the cursor under
    //      it, so now we know which it is: a click on a window, or a camera drag...
    TOUCH_FINGER* finger;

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
            finger->zone = TOUCH_ZONE_CAMERA;
            touch_pinch_distance = 0.0f;
        }
        else
        {
            finger->zone = TOUCH_ZONE_CLICK;
            mouse_pressed[BUTTON0] = TRUE;
            mouse_down[BUTTON0] = TRUE;
        }
    }
}

//-----------------------------------------------------------------------------------------------
void touch_event(SDL_Event* event)
{
    // <ZZ> Handles SDL_FINGERDOWN, SDL_FINGERMOTION and SDL_FINGERUP...
    TOUCH_FINGER* finger = NULL;
    TOUCH_FINGER* first;
    TOUCH_FINGER* second;
    float x, y, dx, dy, distance;
    int i, button;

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
        finger->zone = TOUCH_ZONE_NONE;
        button = touch_controls_active() ? touch_button_at(x, y) : -1;
        if(button >= 0)
        {
            finger->zone = TOUCH_ZONE_BUTTON + button;
            touch_update_buttons();
        }
        else if(touch_controls_active() && touch_in_stick_area(x, y))
        {
            // The stick's base jumps to where the thumb lands...
            finger->zone = TOUCH_ZONE_STICK;
            touch_stick_x = x;
            touch_stick_y = y;
            touch_set_stick(x, y);
        }
        else if(touch_camera_fingers(&first, &second) > 0)
        {
            // A second finger on the world: pinch to zoom...
            finger->zone = TOUCH_ZONE_CAMERA;
            touch_pinch_distance = 0.0f;
        }
        else if(touch_pointer_finger() == NULL && !touch_click_pending)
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
            if(touch_camera_fingers(&first, &second) >= 2)
            {
                distance = sqrtf((first->x-second->x)*(first->x-second->x) + (first->y-second->y)*(first->y-second->y));
                if(touch_pinch_distance > 0.0f)
                {
                    camera_to_distance -= (distance - touch_pinch_distance) * TOUCH_ZOOM_RATE;
                    clip(MIN_CAMERA_DISTANCE, camera_to_distance, MAX_CAMERA_DISTANCE);
                }
                touch_pinch_distance = distance;
            }
            else
            {
                camera_rotation_add_xy[X] += (signed int) (dx * TOUCH_CAMERA_RATE);
                camera_rotation_add_xy[Y] -= (signed int) (dy * TOUCH_CAMERA_RATE);
            }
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
    }
    else if(finger->zone == TOUCH_ZONE_CLICK)
    {
        mouse_x = x;
        mouse_y = y;
        if(mouse_down[BUTTON0])
        {
            mouse_down[BUTTON0] = FALSE;
            mouse_unpressed[BUTTON0] = TRUE;
        }
    }
    else if(finger->zone == TOUCH_ZONE_CAMERA)
    {
        touch_pinch_distance = 0.0f;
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
    //      in the game uses the touch joystick...
    static const char* labels[TOUCH_NUM_BUTTON] = { "1", "2", "3", "4", "5" };
    float stick_x, stick_y, button_xy[TOUCH_NUM_BUTTON][2], button_radius[TOUCH_NUM_BUTTON];
    float knob_x, knob_y, scale;
    int i, joystick;
    TOUCH_FINGER* stick_finger = NULL;

    if(!touch_seen || !touch_controls_active()) return;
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
    knob_x = stick_x + joystick_position_xy[joystick][X] * TOUCH_STICK_RADIUS;
    knob_y = stick_y + joystick_position_xy[joystick][Y] * TOUCH_STICK_RADIUS;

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

    touch_draw_circle(stick_x, stick_y, TOUCH_STICK_RADIUS, 1.0f, 1.0f, 1.0f, 0.2f);
    touch_draw_circle(knob_x, knob_y, TOUCH_STICK_RADIUS * 0.4f, 1.0f, 1.0f, 1.0f, 0.5f);
    repeat(i, TOUCH_NUM_BUTTON)
    {
        touch_draw_circle(button_xy[i][X], button_xy[i][Y], button_radius[i], 0.2f, 0.7f, 1.0f, touch_button_held[i] ? 0.8f : 0.3f);
    }

    // Button numbers, as the Controls window shows bindings (Btn1-Btn5)...
    display_texture_on();
    display_pick_texture(texture_ascii);
    gfx_color4f(1.0f, 1.0f, 1.0f, 0.8f);
    repeat(i, TOUCH_NUM_BUTTON)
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
