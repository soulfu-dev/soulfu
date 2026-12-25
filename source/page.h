// page.h - what other files use from page.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_PAGE_H
#define SOULFU_PAGE_H

#define PAGE_COL (25+2)                     // The number of columns in the page animation
#define PAGE_FRAME 32                       // The number of frames in the page animation
extern float page_xy[PAGE_FRAME][PAGE_COL*2];
void page_setup(void);

#endif
