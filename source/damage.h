// damage.h - what other files use from damage.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_DAMAGE_H
#define SOULFU_DAMAGE_H

extern unsigned char* pnumber_file;
extern signed short global_damage_amount;
#define MAX_DAMAGE_TYPE 7
#define DAMAGE_ACID      2
extern unsigned char damage_color_rgb[MAX_DAMAGE_TYPE][3];
extern unsigned short global_attack_spin;
extern unsigned short global_attacker;
extern signed char global_defense_rating[MAX_DAMAGE_TYPE];
void damage_setup();
void damage_character(unsigned short character, unsigned char damage_type, unsigned short damage_amount, unsigned short wound_amount, unsigned char attacker_team);

#endif
