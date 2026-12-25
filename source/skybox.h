// skybox.h - what other files use from skybox.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_SKYBOX_H
#define SOULFU_SKYBOX_H

extern unsigned int g_skyTexID[];
extern unsigned int g_skyTexIDs[10][6];
void LoadSkyBoxTextures(unsigned int texIds[6],unsigned int texSrc[6]);
void DrawSkyBox(unsigned int  texIds[6]);

#endif
