// network.h - what other files use from network.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_NETWORK_H
#define SOULFU_NETWORK_H

extern unsigned char network_on;
extern unsigned short num_remote;
// For the menus (WNETGAME.SRC), as in DEFINE.TXT
#define NETWORK_GAME_LEAVE      0       // SYS_NETWORKGAME, to set...
#define NETWORK_GAME_HOST       1
#define NETWORK_GAME_JOIN       2
#define NETWORK_GAME_INTERNET   3       // While hosting:  lets others join over the internet
#define NETWORK_GAME_NONE       0       // ...and to get
#define NETWORK_GAME_HOSTING    1
#define NETWORK_GAME_JOINING    2
#define NETWORK_GAME_JOINED     3
#define NETWORK_NOTICE_NONE     0       // SYS_NETWORKNOTICE
#define NETWORK_NOTICE_NO_HOST  1
#define NETWORK_NOTICE_NO_JOIN  2
#define NETWORK_NOTICE_OVER     3
#define NETWORK_NUM_TEXT        8       // SYS_NETWORKTEXT:  our name, the address to join, our own address, the one on the internet, and the players' names
#define NETWORK_TEXT_SIZE       32
extern unsigned char network_text[NETWORK_NUM_TEXT][NETWORK_TEXT_SIZE];
void network_menu(int what);            // Hosts, joins or leaves a game
int network_menu_state(void);
int network_internet_state(void);       // PORTMAP_
int network_menu_text(int number);      // Script address of a text, or 0
int network_get_notice(int which);      // Why we're not in a network game:  0 for what happened, 1 for the NET_REASON_
void network_save_names(FILE* file);                // At the end of a saved game:  whose characters they are
void network_load_names(FILE* file);
int network_slot_state(int player);                 // For SYS_NETWORKSLOT
unsigned char network_party_member(int player, int viewer);     // For SYS_NETWORKPARTY
unsigned char network_party_needed(int viewer);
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

// Message types (net.h)
#define NETWORK_MSG_CHAT        32  // u8 speaker class, speaker name, text
#define NETWORK_MSG_INPUT       33  // Client -> host, unreliable, every frame: see network_send_input
#define NETWORK_MSG_ROOM        34  // Host -> client: see mirror.c
#define NETWORK_MSG_SNAPSHOT    35  // Host -> client, unreliable: see mirror.c
#define NETWORK_MSG_MUSIC       36  // Host -> client: see mirror.c
#define NETWORK_MSG_MAP         37  // Host -> client: see mirror.c
// These are for winshare.c...
#define NETWORK_MSG_WINDOWS     38  // Host -> client, unreliable: what the client's windows look like
#define NETWORK_MSG_SOUND       39  // Host -> client: u32 file, u8 volume, u8 pan, u16 pitch
#define NETWORK_MSG_TEXT        40  // Host -> client: speaker name, text for the message window
#define NETWORK_MSG_FADE        41  // Host -> client: u8 type, u8 red, green, blue
#define NETWORK_MSG_KEYS        42  // Client -> host: for each key u8 0, u16 character or u8 1, u16 scancode
#define NETWORK_MSG_CONFIG      43  // Both ways: the client's part of CONFIG.DAT

void network_setup(void);
void network_leave(void);
int network_player_number(void);
void network_player_side(int player, float* side_xy);
void network_update(void);
void network_send_chat(unsigned char speaker_class, unsigned char* speaker_name, unsigned char* message);

#endif
