// charact.h - what other files use from charact.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_CHARACT_H
#define SOULFU_CHARACT_H

void character_action_setup();
void character_collide_all();
void character_shadow_draw_all();
unsigned char character_alpha(unsigned char* character_data);
void character_draw_all_prime();
void character_draw_all(unsigned char after_water, unsigned char draw_only_doors);
void character_bone_frame_all();
void character_local_player_control(void);
void character_refresh_items_all();

#endif
