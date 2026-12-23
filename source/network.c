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
//
//      One player's game hosts, the others join it (see net.h). For now a game is only
//      hosted or joined from the environment (SOULFU_NET_HOST, SOULFU_NET_JOIN), and only
//      chat goes over it; the menus and playing together come later.
//
//      This replaced an unfinished peer-to-peer design from 2007 (each computer owned its
//      own characters and broadcast them to the room); it's in git history before this
//      file was rewritten.  The NETLIST.DAT lookup and the network_script_ values the
//      scripts can read (EVENT_NETWORK_UPDATE in STANDARD.SRC) are kept from it.

#include "soulfu.h"
#include "net.h"

#define NETWORK_MSG_CHAT    (NET_MSG_GAME + 0)  // u8 speaker class, speaker name, text


unsigned char network_on = FALSE;               // TRUE when networking can be used at all (menus check it)
unsigned short num_remote = 0;                  // Players in the network game besides us
static NET* network_game = NULL;                // The game we host or joined, if any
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
static void network_close(void)
{
    // <ZZ> Leaves the network game, or ends it if we host it...
    if(network_game)
    {
        net_close(network_game, 300);
        network_game = NULL;
    }
    num_remote = 0;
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
    unsigned long port = NET_DEFAULT_PORT;

    if(!name || !*name) name = "Player";
    if(host)
    {
        if(*host)
        {
            port = strtoul(host, NULL, 10);
            if(port > 65535) port = NET_DEFAULT_PORT;
        }
        network_game = net_host((unsigned short) port, name, sdf_hash);
    }
    else if(join && *join)
    {
        network_game = net_join(join, name, sdf_hash);
    }
    else
    {
        return;
    }
    if(network_game)
    {
        atexit(network_close);
    }
    else
    {
        message_add("Couldn't start the network game (see LOGFILE.TXT)", "NETWORK", FALSE);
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

    if(!network_game) return;
    while(net_service(network_game, &event))
    {
        switch(event.type)
        {
            case NET_EVENT_CONNECTED:
                snprintf(text, sizeof(text), "Joined %s's game", net_peer_name(network_game, NET_HOST));
                message_add(text, "NETWORK", FALSE);
                break;
            case NET_EVENT_PEER_JOINED:
                if(event.peer != NET_HOST)
                {
                    snprintf(text, sizeof(text), "%s joined", net_peer_name(network_game, event.peer));
                    message_add(text, "NETWORK", FALSE);
                }
                break;
            case NET_EVENT_PEER_LEFT:
                snprintf(text, sizeof(text), "Player %d left (%s)", event.peer+1, net_reason_text(event.reason));
                message_add(text, "NETWORK", FALSE);
                break;
            case NET_EVENT_DISCONNECTED:
                snprintf(text, sizeof(text), "Network game over: %s", net_reason_text(event.reason));
                message_add(text, "NETWORK", FALSE);
                break;
            case NET_EVENT_MESSAGE:
                if(event.message_type == NETWORK_MSG_CHAT && event.channel == NET_RELIABLE)
                {
                    network_chat_arrived(event.peer, event.data, event.length);
                }
                break;
        }
        if(event.type == NET_EVENT_DISCONNECTED)
        {
            network_close();
            return;
        }
    }
    num_remote = (unsigned short) (net_is_connected(network_game) ? net_peer_count(network_game) - 1 : 0);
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
