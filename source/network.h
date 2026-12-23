// network.h - what other files use from network.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_NETWORK_H
#define SOULFU_NETWORK_H

extern unsigned char network_on;
extern unsigned short num_remote;
extern unsigned char global_version_error;
extern unsigned short required_executable_version;
extern unsigned short required_data_version;
extern unsigned char network_script_newly_spawned;
extern unsigned char network_script_extra_data;
extern unsigned char network_script_remote_index;
extern unsigned char network_script_netlist_index;
extern unsigned short network_script_x;
extern unsigned short network_script_y;
extern unsigned char network_script_z;
extern unsigned char network_script_facing;
extern unsigned char network_script_action;
extern unsigned char network_script_team;
extern unsigned char network_script_poison;
extern unsigned char network_script_petrify;
extern unsigned char network_script_alpha;
extern unsigned char network_script_deflect;
extern unsigned char network_script_haste;
extern unsigned char network_script_other_enchant;
extern unsigned char network_script_eqleft;
extern unsigned char network_script_eqright;
extern unsigned char network_script_eqcol01;
extern unsigned char network_script_eqcol23;
extern unsigned char network_script_eqspec1;
extern unsigned char network_script_eqspec2;
extern unsigned char network_script_eqhelm;
extern unsigned char network_script_eqbody;
extern unsigned char network_script_eqlegs;
extern unsigned char network_script_class;
extern unsigned short network_script_mount_index;
void network_setup(void);
void network_update(void);
void network_send_chat(unsigned char speaker_class, unsigned char* speaker_name, unsigned char* message);

#endif
