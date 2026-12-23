// tool.h - what other files use from tool.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_TOOL_H
#define SOULFU_TOOL_H

extern unsigned short kanji_copy_from;
#ifdef DEVTOOL
int tool_tracker(float tlx, float tly, float brx, float bry, unsigned char* mus_data, int position, int snap, int instrument, int volume, unsigned char pan);
void tool_kanjiedit(unsigned short kanji, float x, float y, float scale, unsigned short edit_mode);
#endif

#endif
