// touch.h - what other files use from touch.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_TOUCH_H
#define SOULFU_TOUCH_H

void touch_note_window(float x, float y, float right, float bottom);    // A window was drawn there
void touch_note_input(float x, float y, float w, float h, int active);  // So was a text field


#endif
