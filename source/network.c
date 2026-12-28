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
//
//    web:   http://www.aaronbishopgames.com
//    email: aaron@aaronbishopgames.com


// <ZZ> This file connects the game to the network transport (net.c)...
//      network_setup         - Hosts or joins a game if the environment asks for it
//      network_update        - Handles what arrived; once per frame
//      network_send_chat     - Sends a chat message to everyone in the game
//      network_leave         - Leaves the host's game, when a script goes back to the menu
//      network_menu          - Hosts, joins or leaves a game, for the menu
//      network_slot_state    - What a player who joined or left needs, for the scripts
//      network_save_names    - Adds the names of the players to a saved game
//      network_load_names    - Reads them again
//      network_player_number - Which player we are on the host (0 for player 1), or -1
//      network_player_side   - Which way is right for a player on another computer
//
//      One player's game hosts, the others join it (see net.h), from the menu (WNETGAME.SRC)
//      or the environment (SOULFU_NET_HOST, SOULFU_NET_JOIN).  The menu hosts on SOULFU_NET_PORT
//      if that's set.  Behind a router, others can only join over the internet if it lets them
//      in:  portmap.c asks it to, in a thread, when the menu's button is used (or
//      SOULFU_NET_INTERNET is set).  Never without being told to, as it opens a port to everyone.
//
//      Players: the host plays as player 1 with its own devices. A client is the player
//      with its peer number (peer 1 is player 2, and so on): the host gives that player
//      slot the PLAYER_DEVICE_REMOTE device while the client is there, and the client
//      sends what its player 1 device does every frame (NETWORK_MSG_INPUT). A local
//      player the host had in that slot gets it back when the client leaves.
//
//      Joining and leaving is possible at any time.  The slot keeps the character of a
//      client that left (NETSLOT.SRC puts it away), and remembers the client's name, so
//      that it gets both back when it returns.  Saved games have the characters and the
//      names too.  Characters of a save without names go to whoever joins first.
//
//      What clients see: while the host plays, mirror.c shows its game on the clients
//      instead of their own, and winshare.c their windows.
//
//      This replaced an unfinished peer-to-peer design from 2007 (each computer owned its
//      own characters and broadcast them to the room); it's in git history before this
//      file was rewritten.  The NETLIST.DAT lookup and the network_script_ values the
//      scripts can read (EVENT_NETWORK_UPDATE in STANDARD.SRC) are kept from it.

#include "soulfu.h"
#include "net.h"
#include "portmap.h"

#define NETWORK_INPUT_SIZE  (19 + WINSHARE_INPUT_SIZE)
#define NETWORK_NOTICE_TICKS 20000               // How long the main menu shows a notice
#define NETWORK_SETTINGS_FILE "NETWORK.TXT"      // Next to CONFIG.DAT
#define NETWORK_NAMES_MAGIC "NETN"
#define NETWORK_GOODBYE     1500                // ms at most until the others know that we leave: time to say it again if it's lost
#define NETWORK_AGAIN_TIME  60                  // Seconds a client that lost the connection tries to get back in
#define NETWORK_AGAIN_PAUSE (NET_SILENT + 500)  // ms before each try:  the host must see that our old connection is dead, or we'd be a new player
#define NETWORK_INPUT_STALE 250                 // ms without input before a remote player's stick lets go


unsigned char network_on = FALSE;               // TRUE when networking can be used at all (menus check it)
unsigned short num_remote = 0;                  // Players in the network game besides us
static NET* network_game = NULL;                // The game we host or joined, if any
#define TEXT_NAME       0       // The scripts change these two themselves
#define TEXT_ADDRESS    1
#define TEXT_OWN        2
#define TEXT_INTERNET   3
#define TEXT_PLAYER     4       // And the other three
unsigned char network_text[NETWORK_NUM_TEXT][NETWORK_TEXT_SIZE];
static int network_notice = NETWORK_NOTICE_NONE;
static int network_notice_reason = 0;
static Uint32 network_notice_time;
static unsigned char network_welcomed = FALSE;  // Client: the host let us in
static unsigned char network_again = FALSE;     // Client: lost the connection, and tries to join again
static Uint32 network_again_start;              // Since when
static Uint32 network_again_pause;              // When the last try ended
static char network_again_address[64];
static char network_joined_name[NET_NAME_SIZE]; // The name we joined with
static char network_slot_name[NET_MAX_PEERS][NET_NAME_SIZE];    // Who has, or last had, each slot

// Client: what player 1's device has done so far.  Presses and releases are counted
// rather than flagged, so the host can't miss one when an input message is lost...
static unsigned char network_input_presses[5];  // The four buttons, then the items button
static unsigned char network_input_releases[4];

// Host: per player slot
static unsigned char network_saved_device[MAX_LOCAL_PLAYER];     // The device the slot had before a client took it
static unsigned char network_have_input[MAX_LOCAL_PLAYER];       // Got an input message since the client joined
static unsigned char network_last_presses[MAX_LOCAL_PLAYER][5];
static unsigned char network_last_releases[MAX_LOCAL_PLAYER][4];
static Uint32 network_last_input_time[MAX_LOCAL_PLAYER];
static unsigned short network_camera_spin[MAX_LOCAL_PLAYER];     // Which way the client's camera looks...
static unsigned char network_camera_room[MAX_LOCAL_PLAYER];      // ...and the room it is in (mirror.c)

unsigned char* netlist = NULL;                  // NETLIST.DAT: character scripts by network number (not loaded yet)


unsigned char global_version_error = FALSE;
unsigned short required_executable_version = 65535;
unsigned short required_data_version = 65535;


// Values the EVENT_NETWORK_UPDATE script event reads with SYS_NETWORKSCRIPT
unsigned char  network_script_newly_spawned;
unsigned char  network_script_extra_data;
unsigned char  network_script_remote_index;
unsigned char  network_script_netlist_index;
unsigned short network_script_x;
unsigned short network_script_y;
unsigned char  network_script_z;
unsigned char  network_script_facing;
unsigned char  network_script_action;
unsigned char  network_script_team;
unsigned char  network_script_poison;
unsigned char  network_script_petrify;
unsigned char  network_script_alpha;
unsigned char  network_script_deflect;
unsigned char  network_script_haste;
unsigned char  network_script_other_enchant;
unsigned char  network_script_eqleft;
unsigned char  network_script_eqright;
unsigned char  network_script_eqcol01;
unsigned char  network_script_eqcol23;              // high-data only
unsigned char  network_script_eqspec1;              // high-data only
unsigned char  network_script_eqspec2;              // high-data only
unsigned char  network_script_eqhelm;               // high-data only
unsigned char  network_script_eqbody;               // high-data only
unsigned char  network_script_eqlegs;               // high-data only
unsigned char  network_script_class;                // high-data only
unsigned short network_script_mount_index;          // high-data only


//-----------------------------------------------------------------------------------------------
static void network_clear_slot(int slot)
{
    // <ZZ> Lets go of everything a player slot's device holds...
    int j;
    player_device_xy[slot][X] = 0.0f;
    player_device_xy[slot][Y] = 0.0f;
    repeat(j, 4)
    {
        player_device_button_pressed[slot][j] = FALSE;
        player_device_button_unpressed[slot][j] = FALSE;
    }
    player_device_inventory_toggle[slot] = FALSE;
    player_device_inventory_down[slot] = FALSE;
}

static unsigned char network_slot_has_character(int slot)
{
    int character = local_player_character[slot];
    return (character < MAX_CHARACTER && (main_character_on[character] || main_character_reserve_on[character]));
}

static int network_pick_slot(const char* name, const int* active)
{
    // <ZZ> Host: which player somebody who joins will be, or -1 if there's no place for them...
    int slot;
    unsigned char free_slot[MAX_LOCAL_PLAYER];

    repeat(slot, MAX_LOCAL_PLAYER)
    {
        // Players at our own computer who're in the game stay in it...  (A remote player who
        // isn't active has just left, and we'll hear about it in a moment.)
        free_slot[slot] = (slot > 0 && !active[slot] && (player_device_type[slot] == PLAYER_DEVICE_NONE ||
                           player_device_type[slot] == PLAYER_DEVICE_REMOTE || !network_slot_has_character(slot)));
    }
    // The one they had before...
    repeat(slot, MAX_LOCAL_PLAYER)
    {
        if(free_slot[slot] && strcmp(network_slot_name[slot], name) == 0) return slot;
    }
    // ...or a character from a saved game, if it doesn't say whose it is...
    repeat(slot, MAX_LOCAL_PLAYER)
    {
        if(free_slot[slot] && network_slot_name[slot][0] == 0 && network_slot_has_character(slot)) return slot;
    }
    // ...or one nobody uses...
    repeat(slot, MAX_LOCAL_PLAYER)
    {
        if(free_slot[slot] && player_device_type[slot] == PLAYER_DEVICE_NONE && !network_slot_has_character(slot)) return slot;
    }
    repeat(slot, MAX_LOCAL_PLAYER)
    {
        if(free_slot[slot] && !network_slot_has_character(slot)) return slot;
    }
    // ...or else the character of somebody who left
    repeat(slot, MAX_LOCAL_PLAYER)
    {
        if(free_slot[slot]) return slot;
    }
    return -1;
}

int network_slot_state(int player)
{
    // <ZZ> Host: tells the scripts what to do about players who join and leave (the
    //      NETWORK_SLOT_ values in DEFINE.TXT)...
    if(!net_is_host(network_game) || player <= 0 || player >= MAX_LOCAL_PLAYER) return 0;
    if(player_device_type[player] == PLAYER_DEVICE_NONE) return 3;
    if(player_device_type[player] != PLAYER_DEVICE_REMOTE || !network_have_input[player]) return 0;
    if(!network_slot_has_character(player)) return winshare_has_window(player, "WSPAWN") ? 0 : 1;
    return (!play_game_active || winshare_has_window(player, "WSTATUS")) ? 0 : 2;
}

unsigned char network_party_member(int player, int viewer)
{
    // <ZZ> Host: TRUE if a player has a character (it may be dead) and plays on another computer
    //      than the viewer.  Clients have one slot each, all others are ours, and we look as player 0...
    unsigned char player_remote, viewer_remote;
    if(!net_is_host(network_game) || !play_game_active || player < 0 || player >= MAX_LOCAL_PLAYER || viewer < 0 || viewer >= MAX_LOCAL_PLAYER) return FALSE;
    player_remote = (player_device_type[player] == PLAYER_DEVICE_REMOTE);
    viewer_remote = (player_device_type[viewer] == PLAYER_DEVICE_REMOTE);
    if(viewer != 0 && !viewer_remote) return FALSE;
    if(player == viewer || (!player_remote && !viewer_remote)) return FALSE;
    return (player_device_type[player] != PLAYER_DEVICE_NONE && network_slot_has_character(player));
}

unsigned char network_party_needed(int viewer)
{
    // <ZZ> Host: TRUE if a player should see the others' hits, but has no window for them...
    int i;
    if(viewer < 0 || viewer >= MAX_LOCAL_PLAYER) return FALSE;
    if(player_device_type[viewer] == PLAYER_DEVICE_REMOTE && !network_have_input[viewer]) return FALSE;
    if(winshare_has_window(viewer, "WPARTY")) return FALSE;
    repeat(i, MAX_LOCAL_PLAYER)
    {
        if(network_party_member(i, viewer)) return TRUE;
    }
    return FALSE;
}

void network_save_names(FILE* file)
{
    // <ZZ> Old versions of the game don't read this far, so they can still load the game...
    fwrite(NETWORK_NAMES_MAGIC, 1, 4, file);
    fwrite(network_slot_name, NET_NAME_SIZE, NET_MAX_PEERS, file);
}

void network_load_names(FILE* file)
{
    // <ZZ> Older saved games end before the names...
    char magic[4];
    int slot;

    memset(network_slot_name, 0, sizeof(network_slot_name));
    if(fread(magic, 1, 4, file) == 4 && memcmp(magic, NETWORK_NAMES_MAGIC, 4) == 0 &&
       fread(network_slot_name, NET_NAME_SIZE, NET_MAX_PEERS, file) != NET_MAX_PEERS)
    {
        memset(network_slot_name, 0, sizeof(network_slot_name));
    }
    repeat(slot, NET_MAX_PEERS)
    {
        network_slot_name[slot][NET_NAME_SIZE-1] = 0;
        // Whoever is here already keeps their number...
        if(net_peer_active(network_game, slot)) strcpy(network_slot_name[slot], net_peer_name(network_game, slot));
    }
}

static void network_set_notice(int what, int reason)
{
    // <ZZ> Tells the player, in the menus and among the messages...
    const char* title = (what == NETWORK_NOTICE_NO_HOST) ? "Couldn't host a network game" :
                        (what == NETWORK_NOTICE_NO_JOIN) ? "Couldn't join" : "Network game over";
    char text[MAX_MESSAGE_SIZE];
    network_notice = what;
    network_notice_reason = reason;
    network_notice_time = SDL_GetTicks();
    if(what == NETWORK_NOTICE_NO_HOST) snprintf(text, sizeof(text), "%s", title);
    else snprintf(text, sizeof(text), "%s: %s", title, net_reason_text(reason));
    message_add(text, "NETWORK", FALSE);
}

int network_get_notice(int which)
{
    return (which == 0) ? network_notice : network_notice_reason;
}

static void network_remote_joined(int slot)
{
    // <ZZ> Host: a client takes over the player slot with its number...
    if(slot <= 0 || slot >= MAX_LOCAL_PLAYER) return;
    if(player_device_type[slot] != PLAYER_DEVICE_REMOTE)
    {
        network_saved_device[slot] = player_device_type[slot];
    }
    player_device_type[slot] = PLAYER_DEVICE_REMOTE;
    network_have_input[slot] = FALSE;
    network_camera_room[slot] = 0;
    network_clear_slot(slot);
    mirror_host_client_joined(slot);
    winshare_client_joined(slot);
    log_message("INFO:   %s plays as player %d", net_peer_name(network_game, slot), slot+1);
}

static void network_remote_left(int slot)
{
    // <ZZ> Host: gives the slot back to whatever device it had...
    if(slot <= 0 || slot >= MAX_LOCAL_PLAYER || player_device_type[slot] != PLAYER_DEVICE_REMOTE) return;
    network_clear_slot(slot);
    player_device_type[slot] = network_saved_device[slot];
    network_have_input[slot] = FALSE;
}

static void network_release_all_slots(void)
{
    int i;
    repeat(i, MAX_LOCAL_PLAYER)
    {
        network_remote_left(i);
    }
}

//-----------------------------------------------------------------------------------------------
static void network_send_input(void)
{
    // <ZZ> Client: sends player 1's stick and buttons to the host...
    //      x, y        s8 each, the stick (-127 to 127)
    //      flags       u8, bit 0: items button held
    //      presses     5 * u8, how many times each button (left, right, special 1, special 2,
    //                  items) was pressed so far, wrapping around
    //      releases    4 * u8, the same for letting go of the first four
    //      camera      u16, camera_rotation_xy[X]: the stick is relative to our own camera
    //      room        u8, the room we see (0 if we see none)
    //      snapshot    u32, the newest one we have
    //      mouse       WINSHARE_INPUT_SIZE bytes, see winshare_write_input
    unsigned char buffer[NETWORK_INPUT_SIZE];
    int j;
    float value;

    repeat(j, 5)
    {
        if(player_device_edge_pressed[0] & (1 << j)) network_input_presses[j]++;
    }
    repeat(j, 4)
    {
        if(player_device_edge_unpressed[0] & (1 << j)) network_input_releases[j]++;
    }
    value = player_device_xy[0][X];  clip(-1.0f, value, 1.0f);  buffer[0] = (unsigned char) (signed char) (value * 127.0f);
    value = player_device_xy[0][Y];  clip(-1.0f, value, 1.0f);  buffer[1] = (unsigned char) (signed char) (value * 127.0f);
    buffer[2] = player_device_inventory_down[0] ? 1 : 0;
    memcpy(buffer+3, network_input_presses, 5);
    memcpy(buffer+8, network_input_releases, 4);
    buffer[12] = (unsigned char) camera_rotation_xy[X];
    buffer[13] = (unsigned char) (camera_rotation_xy[X] >> 8);
    buffer[14] = mirror_client_room();
    repeat(j, 4)
    {
        buffer[15+j] = (unsigned char) (mirror_client_snapshot() >> (j*8));
    }
    winshare_write_input(buffer+19);
    net_send(network_game, NET_HOST, NET_UNRELIABLE, NETWORK_MSG_INPUT, buffer, NETWORK_INPUT_SIZE);
}

static void network_input_arrived(int slot, const unsigned char* data, int length)
{
    // <ZZ> Host: turns a client's input message into that player's device state, the way
    //      input_update() does for local devices (presses stay set until a character uses
    //      them)...
    int j;
    unsigned char count;

    if(length < NETWORK_INPUT_SIZE || slot <= 0 || slot >= MAX_LOCAL_PLAYER) return;
    if(player_device_type[slot] != PLAYER_DEVICE_REMOTE) return;

    player_device_xy[slot][X] = ((signed char) data[0]) / 127.0f;
    player_device_xy[slot][Y] = ((signed char) data[1]) / 127.0f;
    player_device_inventory_down[slot] = (data[2] & 1) ? TRUE : FALSE;
    if(network_have_input[slot])
    {
        repeat(j, 4)
        {
            count = (unsigned char) (data[3+j] - network_last_presses[slot][j]);
            if(count > 0 && count < 128)
            {
                player_device_button_pressed[slot][j] = TRUE;
                player_device_button_unpressed[slot][j] = FALSE;
                // The scripts of windows look at this one.  input_update() makes it for local
                // players, but it runs before we get here, and characters use up the press
                // before it runs again (when it takes this one away)...
                player_device_button_pressed_copy[slot][j] = TRUE;
            }
            count = (unsigned char) (data[8+j] - network_last_releases[slot][j]);
            if(count > 0 && count < 128)
            {
                player_device_button_unpressed[slot][j] = TRUE;
            }
        }
        count = (unsigned char) (data[7] - network_last_presses[slot][4]);
        if(count > 0 && count < 128)
        {
            player_device_inventory_toggle[slot] = TRUE;
        }
    }
    memcpy(network_last_presses[slot], data+3, 5);
    memcpy(network_last_releases[slot], data+8, 4);
    network_camera_spin[slot] = (unsigned short) (data[12] | (data[13] << 8));
    network_camera_room[slot] = data[14];
    mirror_host_client_confirmed(slot, data[15] | (data[16] << 8) | (data[17] << 16) | ((unsigned int) data[18] << 24));
    winshare_input_arrived(slot, data+19, !network_have_input[slot]);
    network_have_input[slot] = TRUE;
    network_last_input_time[slot] = SDL_GetTicks();
}

static void network_check_stale_input(void)
{
    // <ZZ> Host: a player whose input stopped coming lets go of the stick, rather than
    //      walking on until the connection times out...
    int i;
    repeat(i, MAX_LOCAL_PLAYER)
    {
        if(player_device_type[i] == PLAYER_DEVICE_REMOTE && network_have_input[i] &&
           SDL_GetTicks() - network_last_input_time[i] > NETWORK_INPUT_STALE)
        {
            player_device_xy[i][X] = 0.0f;
            player_device_xy[i][Y] = 0.0f;
            player_device_inventory_down[i] = FALSE;
        }
    }
}

//-----------------------------------------------------------------------------------------------
// The thread that keeps the router's port open...
#define INTERNET_RETRY  60000                   // ms until it asks again if renewing didn't work
static SDL_Thread* internet_thread = NULL;
static SDL_atomic_t internet_stop;
static SDL_SpinLock internet_lock;              // For these two...
static PORTMAP internet_result;                 // What the thread knows
static unsigned char internet_news = FALSE;     // It has changed
static int internet_state = PORTMAP_OFF;        // What the menu shows
static PORTMAP internet_map;                    // The thread's own
static char internet_router[64];

static int internet_idle(void* data)
{
    return SDL_AtomicGet(&internet_stop);
}

static void internet_tell(const PORTMAP* map)
{
    SDL_AtomicLock(&internet_lock);
    internet_result = *map;
    internet_news = TRUE;
    SDL_AtomicUnlock(&internet_lock);
}

static int internet_run(void* data)
{
    // <ZZ> Opens the port, asks again before the router closes it, and closes it in the end.
    //      Must not log or touch anything of the game's...
    PORTMAP again;
    Uint32 start, wait, opened;

    portmap_open(&internet_map);
    if(internet_idle(NULL) == FALSE) internet_tell(&internet_map);
    opened = SDL_GetTicks();
    wait = (Uint32) internet_map.lifetime * 500;
    while(internet_map.state == PORTMAP_OPEN && !internet_idle(NULL))
    {
        start = SDL_GetTicks();
        while(!internet_idle(NULL) && (wait == 0 || SDL_GetTicks() - start < wait)) SDL_Delay(50);
        if(internet_idle(NULL)) break;
        again = internet_map;
        if(portmap_open(&again) == PORTMAP_OPEN)
        {
            // Our address may have changed...
            internet_map = again;
            internet_tell(&internet_map);
            opened = SDL_GetTicks();
            wait = (Uint32) internet_map.lifetime * 500;
        }
        else if(internet_idle(NULL)) break;
        else if(SDL_GetTicks() - opened >= (Uint32) internet_map.lifetime * 1000)
        {
            internet_map = again;
            internet_tell(&internet_map);
        }
        else wait = INTERNET_RETRY;
    }
    portmap_close(&internet_map);
    return 0;
}

static void internet_close(void)
{
    // <ZZ> Has the router close the port again.  Takes a second at worst...
    if(internet_thread)
    {
        SDL_AtomicSet(&internet_stop, TRUE);
        SDL_WaitThread(internet_thread, NULL);
        internet_thread = NULL;
        if(internet_state == PORTMAP_OPEN) log_message("INFO:   Closed the router's port");
    }
    internet_news = FALSE;
    internet_state = PORTMAP_OFF;
}

static void internet_open(void)
{
    // <ZZ> SOULFU_NET_ROUTER is for the tests...
    const char* router = getenv("SOULFU_NET_ROUTER");
    if(!network_game || !net_is_host(network_game)) return;
    if(internet_state == PORTMAP_ASKING || internet_state == PORTMAP_OPEN) return;
    internet_close();
    memset(&internet_map, 0, sizeof(internet_map));
    internet_map.port = net_port(network_game);
    internet_map.idle = internet_idle;
    if(router && *router)
    {
        snprintf(internet_router, sizeof(internet_router), "%s", router);
        internet_map.router = internet_router;
    }
    SDL_AtomicSet(&internet_stop, FALSE);
    log_message("INFO:   Asking the router to open UDP port %d", (int) internet_map.port);
    internet_thread = SDL_CreateThread(internet_run, "router", NULL);
    internet_state = internet_thread ? PORTMAP_ASKING : PORTMAP_NO_ROUTER;
}

static void internet_update(void)
{
    // <ZZ> Shows what the thread found out...
    PORTMAP map;
    int state = internet_state;
    if(!internet_thread) return;
    SDL_AtomicLock(&internet_lock);
    map = internet_result;
    if(internet_news) state = map.state;
    else map.state = -1;
    internet_news = FALSE;
    SDL_AtomicUnlock(&internet_lock);
    if(map.state < 0) return;

    internet_state = state;
    if(state == PORTMAP_OPEN)
    {
        // The port only matters if it isn't the one a client tries by itself...
        if(map.external_port == NET_DEFAULT_PORT) snprintf((char*) network_text[TEXT_INTERNET], NETWORK_TEXT_SIZE, "%s", map.address);
        else snprintf((char*) network_text[TEXT_INTERNET], NETWORK_TEXT_SIZE, "%s:%d", map.address, (int) map.external_port);
    }
    // (Not the address, as people send their logs around)
    log_message("INFO:   Internet play: %s", map.message);
}

int network_internet_state(void)
{
    return internet_state;
}

static int network_again_time(void)
{
    // <ZZ> How many ms to try for...
    const char* text = getenv("SOULFU_NET_RETRY");
    return ((text && *text) ? atoi(text) : NETWORK_AGAIN_TIME) * 1000;
}

static unsigned char network_lost(int reason)
{
    // <ZZ> Client: the connection is gone, or a try to get it back failed.  Returns TRUE if
    //      we (still) try...
    if(!network_again)
    {
        if(!network_welcomed || reason != NET_REASON_LOST || network_again_time() <= 0) return FALSE;
        if(!net_host_address(network_game, network_again_address, sizeof(network_again_address))) return FALSE;
        network_again = TRUE;
        network_again_start = SDL_GetTicks();
        log_message("INFO:   Trying to join again");
        message_add("Connection lost, joining again...", "NETWORK", FALSE);
        mirror_client_restart();
        winshare_client_forget();
    }
    else if(reason != NET_REASON_UNREACHABLE && reason != NET_REASON_LOST) return FALSE;    // The host doesn't want us
    else if(SDL_GetTicks() - network_again_start >= (Uint32) network_again_time())
    {
        log_message("INFO:   Gave up joining again");
        return FALSE;
    }
    net_close(network_game, 0);
    network_game = NULL;
    num_remote = 0;
    network_again_pause = SDL_GetTicks();
    return TRUE;
}

static void network_close(void)
{
    // <ZZ> Leaves the network game, or ends it if we host it...
    network_again = FALSE;
    if(network_game)
    {
        SDL_AtomicSet(&internet_stop, TRUE);
        net_close(network_game, NETWORK_GOODBYE);
        network_game = NULL;
    }
    internet_close();
    network_release_all_slots();
    num_remote = 0;
    mirror_client_forget();
    winshare_client_forget();
}

void network_leave(void)
{
    // <ZZ> A script goes back to the main menu.  If that's from the host's game, we leave it
    //      (the main menu does this every frame, so only then)...
    if(mirror_active || mirror_in_lobby)
    {
        log_message("INFO:   Leaving the host's game");
        mirror_client_leave(FALSE);
        network_close();
    }
}

int network_player_number(void)
{
    return net_self(network_game);
}

void network_player_side(int player, float* side_xy)
{
    // <ZZ> Fills in the side vector of the player's own camera if it plays on another computer
    //      (see display_look_at and display_camera_position)...
    float angle;
    if(player_device_type[player] == PLAYER_DEVICE_REMOTE && network_camera_room[player] != 0)
    {
        angle = ((unsigned short) (network_camera_spin[player] + mirror_host_turn_since(network_camera_room[player]))) * 2.0f * PI / 65536.0f;
        side_xy[X] = (float) cos(angle);
        side_xy[Y] = (float) -sin(angle);
    }
}

//-----------------------------------------------------------------------------------------------
// The menus (WNETGAME.SRC)
//-----------------------------------------------------------------------------------------------
#define NETWORK_NAME_LENGTH 15  // As much as the menu has room for

static void network_load_settings(void)
{
    // <ZZ> Reads the name and the address used last time (CONFIG.DAT has no room for them)...
    char line[256];
    char* path = get_path_from_home(NETWORK_SETTINGS_FILE);
    FILE* file = path ? fopen(path, "r") : NULL;
    if(!file) return;
    while(fgets(line, sizeof(line), file))
    {
        line[strcspn(line, "\r\n")] = 0;
        if(strncmp(line, "name=", 5) == 0) snprintf((char*) network_text[TEXT_NAME], NETWORK_NAME_LENGTH+1, "%s", line+5);
        if(strncmp(line, "address=", 8) == 0) snprintf((char*) network_text[TEXT_ADDRESS], NETWORK_TEXT_SIZE, "%s", line+8);
    }
    fclose(file);
}

static void network_save_settings(void)
{
    char* path = get_path_from_home(NETWORK_SETTINGS_FILE);
    FILE* file = path ? fopen(path, "w") : NULL;
    if(!file)
    {
        log_message("INFO:   Couldn't write %s", NETWORK_SETTINGS_FILE);
        return;
    }
    fprintf(file, "name=%s\naddress=%s\n", (char*) network_text[TEXT_NAME], (char*) network_text[TEXT_ADDRESS]);
    fclose(file);
}

static unsigned short network_port(const char* text)
{
    // <ZZ> The port to host on, the default one if there's no good one in text...
    unsigned long port = text ? strtoul(text, NULL, 10) : 0;
    return (unsigned short) ((port > 0 && port <= 65535) ? port : NET_DEFAULT_PORT);
}

static void network_start(const char* address, unsigned short port, const char* name)
{
    // <ZZ> Joins the game at address, or hosts one if that's NULL...
    static unsigned char closes_at_exit = FALSE;
    network_notice = NETWORK_NOTICE_NONE;
    network_welcomed = FALSE;
    memset(network_slot_name, 0, sizeof(network_slot_name));
    if(address)
    {
        network_game = net_join(address, name, sdf_hash);
        snprintf(network_joined_name, sizeof(network_joined_name), "%s", name);
        if(!network_game) network_set_notice(NETWORK_NOTICE_NO_JOIN, NET_REASON_UNREACHABLE);
    }
    else
    {
        network_game = net_host(port, name, sdf_hash);
        net_set_picker(network_game, network_pick_slot);
        if(network_game) net_local_address((char*) network_text[TEXT_OWN], NETWORK_TEXT_SIZE);
        else network_set_notice(NETWORK_NOTICE_NO_HOST, 0);
    }
    if(network_game && !closes_at_exit)
    {
        closes_at_exit = TRUE;
        atexit(network_close);
    }
}

void network_menu(int what)
{
    // <ZZ> A menu's button...
    if(what == NETWORK_GAME_INTERNET)
    {
        internet_open();
        return;
    }
    if(network_game || network_again)
    {
        log_message("INFO:   Leaving the network game");
        if(!net_is_host(network_game)) mirror_client_leave(FALSE);
        network_close();
    }
    network_notice = NETWORK_NOTICE_NONE;
    if(what == NETWORK_GAME_HOST || what == NETWORK_GAME_JOIN)
    {
        network_save_settings();
        network_start((what == NETWORK_GAME_JOIN) ? (char*) network_text[TEXT_ADDRESS] : NULL, network_port(getenv("SOULFU_NET_PORT")), (char*) network_text[TEXT_NAME]);
    }
}

int network_menu_state(void)
{
    if(network_again) return NETWORK_GAME_JOINING;
    if(!network_game) return NETWORK_GAME_NONE;
    if(net_is_host(network_game)) return NETWORK_GAME_HOSTING;
    return net_is_connected(network_game) ? NETWORK_GAME_JOINED : NETWORK_GAME_JOINING;
}

int network_menu_text(int number)
{
    if(number < 0 || number >= NETWORK_NUM_TEXT) return 0;
    if(number >= TEXT_PLAYER)
    {
        if(!net_peer_active(network_game, number-TEXT_PLAYER)) return 0;
        snprintf((char*) network_text[number], NETWORK_TEXT_SIZE, "%s", net_peer_name(network_game, number-TEXT_PLAYER));
    }
    return smem_addr(network_text[number]);
}

//-----------------------------------------------------------------------------------------------
void network_setup(void)
{
    // <ZZ> Hosts a game if SOULFU_NET_HOST is set (to a port, or empty for the default one),
    //      or joins the one at SOULFU_NET_JOIN ("address" or "address:port").  SOULFU_NET_NAME
    //      is the player's name...
    const char* host = getenv("SOULFU_NET_HOST");
    const char* join = getenv("SOULFU_NET_JOIN");
    const char* name = getenv("SOULFU_NET_NAME");

    network_load_settings();
    if(name && *name) snprintf((char*) network_text[TEXT_NAME], NETWORK_NAME_LENGTH+1, "%s", name);
    if(host)
    {
        network_start(NULL, network_port(host), (name && *name) ? name : "Player");
        if(getenv("SOULFU_NET_INTERNET")) internet_open();
    }
    else if(join && *join)
    {
        network_start(join, 0, (name && *name) ? name : "Player");
    }
}

//-----------------------------------------------------------------------------------------------
static void network_chat_arrived(int from, const unsigned char* data, int length)
{
    // <ZZ> Shows a chat message, and if we're the host, passes it on to the other clients...
    char speaker[NET_NAME_SIZE];
    char text[MAX_MESSAGE_SIZE];
    int at, i;

    if(length < 3) return;
    at = 1;
    i = 0;
    while(at < length && data[at] != 0 && i < NET_NAME_SIZE-1) speaker[i++] = data[at++];
    speaker[i] = 0;
    while(at < length && data[at] != 0) at++;
    at++;
    i = 0;
    while(at < length && data[at] != 0 && i < MAX_MESSAGE_SIZE-1) text[i++] = data[at++];
    text[i] = 0;
    log_message("INFO:   Chat from %s: %s", speaker, text);
    message_add(text, speaker, TRUE);

    if(net_is_host(network_game))
    {
        repeat(i, NET_MAX_PEERS)
        {
            if(i != NET_HOST && i != from && net_peer_active(network_game, i))
            {
                net_send(network_game, i, NET_RELIABLE, NETWORK_MSG_CHAT, data, length);
            }
        }
    }
}

//-----------------------------------------------------------------------------------------------
void network_update(void)
{
    // <ZZ> Handles everything that arrived since the last frame, then sends what's queued...
    NET_EVENT event;
    char text[MAX_MESSAGE_SIZE];

    if(network_notice && SDL_GetTicks() - network_notice_time > NETWORK_NOTICE_TICKS) network_notice = NETWORK_NOTICE_NONE;
    if(network_again && !network_game && SDL_GetTicks() - network_again_pause >= NETWORK_AGAIN_PAUSE)
    {
        network_game = net_join(network_again_address, network_joined_name, sdf_hash);
        if(!network_game) network_again_pause = SDL_GetTicks();
        if(!network_game && !network_lost(NET_REASON_UNREACHABLE))
        {
            network_set_notice(NETWORK_NOTICE_OVER, NET_REASON_LOST);
            mirror_client_leave(TRUE);
            network_close();
        }
    }
    if(!network_game) return;
    internet_update();
    while(net_service(network_game, &event))
    {
        switch(event.type)
        {
            case NET_EVENT_CONNECTED:
                snprintf(text, sizeof(text), "Joined %s's game", net_peer_name(network_game, NET_HOST));
                message_add(text, "NETWORK", FALSE);
                network_welcomed = TRUE;
                network_again = FALSE;
                winshare_client_connected(network_game);
                break;
            case NET_EVENT_PEER_JOINED:
                strcpy(network_slot_name[event.peer], net_peer_name(network_game, event.peer));
                if(event.peer != NET_HOST)
                {
                    snprintf(text, sizeof(text), "%s joined as player %d", net_peer_name(network_game, event.peer), event.peer+1);
                    message_add(text, "NETWORK", FALSE);
                    if(net_is_host(network_game)) network_remote_joined(event.peer);
                }
                break;
            case NET_EVENT_PEER_LEFT:
                if(net_is_host(network_game)) network_remote_left(event.peer);
                snprintf(text, sizeof(text), "%s left (%s)", network_slot_name[event.peer], net_reason_text(event.reason));
                message_add(text, "NETWORK", FALSE);
                break;
            case NET_EVENT_DISCONNECTED:
                if(network_lost(event.reason)) return;
                if(network_again && event.reason == NET_REASON_UNREACHABLE) event.reason = NET_REASON_LOST;
                network_set_notice(network_welcomed ? NETWORK_NOTICE_OVER : NETWORK_NOTICE_NO_JOIN, event.reason);
                break;
            case NET_EVENT_MESSAGE:
                if(event.message_type == NETWORK_MSG_CHAT && event.channel == NET_RELIABLE)
                {
                    network_chat_arrived(event.peer, event.data, event.length);
                }
                if(event.message_type == NETWORK_MSG_INPUT && net_is_host(network_game))
                {
                    network_input_arrived(event.peer, event.data, event.length);
                }
                if(event.message_type >= NETWORK_MSG_WINDOWS)
                {
                    if(net_is_host(network_game)) winshare_host_message(event.peer, event.message_type, event.data, event.length);
                    else winshare_client_message(event.message_type, event.data, event.length);
                }
                else if(event.message_type >= NETWORK_MSG_ROOM && !net_is_host(network_game))
                {
                    mirror_client_message(event.message_type, event.data, event.length);
                }
                break;
        }
        if(event.type == NET_EVENT_DISCONNECTED)
        {
            mirror_client_leave(TRUE);
            network_close();
            return;
        }
    }
    num_remote = (unsigned short) (net_is_connected(network_game) ? net_peer_count(network_game) - 1 : 0);
    if(net_is_host(network_game))
    {
        network_check_stale_input();
        mirror_host_update(network_game);
        winshare_host_update(network_game);
    }
    else if(net_is_connected(network_game))
    {
        network_send_input();
        winshare_client_update(network_game);
    }
    net_flush(network_game);
}

//-----------------------------------------------------------------------------------------------
unsigned char network_find_script_index(unsigned char* filename)
{
    // <ZZ> This function finds a character script filename in the NETLIST.DAT file...  So
    //      we don't have to send the whole thing over the network...  Returns 0 if it didn't
    //      find a match...
    unsigned short i, j;
    unsigned char found;
    unsigned char* checkname;
    if(netlist)
    {
        checkname = netlist+8;
        i = 1;
        while(i < 256)
        {
            found = TRUE;
            repeat(j, 8)
            {
                if(checkname[j] == filename[j])
                {
                    if(checkname[j] == 0)
                    {
                        return ((unsigned char) i);
                    }
                }
                else
                {
                    found = FALSE;
                    j = 8;
                }
            }
            if(found)
            {
                return ((unsigned char) i);
            }
            checkname+=8;
            i++;
        }
    }
    return 0;
}

//-----------------------------------------------------------------------------------------------
void network_send_chat(unsigned char speaker_class, unsigned char* speaker_name, unsigned char* message)
{
    // <ZZ> Shows a chat message here and sends it to everyone in the network game.  A leading
    //      <ALL> (from the old design, where chat went to the room) is dropped...
    unsigned char buffer[1 + NET_NAME_SIZE + MAX_MESSAGE_SIZE + 1];
    int name_length, text_length;

    if(!message || !speaker_name) return;
    if(strncmp((char*) message, "<ALL>", 5) == 0)
    {
        message += 5;
        if(message[0] == ' ') message++;
    }
    message_add((char*) message, (char*) speaker_name, TRUE);

    if(net_is_connected(network_game))
    {
        name_length = (int) strnlen((char*) speaker_name, NET_NAME_SIZE-1);
        text_length = (int) strnlen((char*) message, MAX_MESSAGE_SIZE-1);
        buffer[0] = speaker_class;
        memcpy(buffer+1, speaker_name, name_length);
        buffer[1+name_length] = 0;
        memcpy(buffer+2+name_length, message, text_length);
        buffer[2+name_length+text_length] = 0;
        net_send(network_game, NET_ALL, NET_RELIABLE, NETWORK_MSG_CHAT, buffer, 3+name_length+text_length);
    }
}
