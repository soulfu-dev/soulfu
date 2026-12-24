// net.c - the network transport (see net.h): a host and up to three clients over
// ENet, with a join handshake that checks the protocol version and datafile.sdf.
//
// This file doesn't include soulfu.h, only logfile.h, so the tests can build it on
// its own (tests/test_net.c).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <enet/enet.h>
#include <enet/time.h>      // ENET_TIME_* (not included by enet.h)

#include "logfile.h"
#include "net.h"

#define NET_CHANNELS            2
#define NET_CONNECT_MAGIC       0x53464E54u    // "SFNT", in ENet's connect data
#define NET_HELLO_TIMEOUT       5000           // ms a new connection gets to say HELLO
#define NET_JOIN_TIMEOUT        8000           // ms a client waits to be welcomed
#define NET_SPARE_PEERS         2              // Host: extra ENet slots, so a full game can still say why it refuses
#define NET_TIMEOUT_LIMIT       512            // ENet peer timeouts: give up after 8 s of silence if a
#define NET_TIMEOUT_MINIMUM     8000           // packet got lost 10 times, 10 s at most.  (With 15% loss,
#define NET_TIMEOUT_MAXIMUM     10000          // 6 times happened to one game in ten every minute)
#define NET_QUEUE_SIZE          16

// The transport's own messages (types below NET_MSG_GAME)
#define NET_MSG_HELLO           1   // client -> host: "SFNT", u16 protocol, u32 data hash, name
#define NET_MSG_WELCOME         2   // host -> client: u8 your peer number, u8 count, count * (u8 peer, name)
#define NET_MSG_PEER_JOINED     3   // host -> clients: u8 peer, name
#define NET_MSG_PEER_LEFT       4   // host -> clients: u8 peer, u8 reason

struct NET
{
    ENetHost* host;
    int is_host;
    int self;                               // Our peer number, -1 until a client is welcomed
    int connected;                          // Client: welcomed
    int lost;                               // Client: DISCONNECTED was reported
    enet_uint32 join_deadline;              // Client: when to give up waiting for WELCOME
    unsigned int data_hash;
    char name[NET_NAME_SIZE];               // Ours
    int active[NET_MAX_PEERS];
    char names[NET_MAX_PEERS][NET_NAME_SIZE];
    ENetAddress host_address;               // Client: where the host is
    ENetPeer* peers[NET_MAX_PEERS];         // Host: each client's; client: [NET_HOST] is the host
    enet_uint32* hello_deadline;            // Host: per ENet peer, when it must have said HELLO (0: not waiting)
    ENetPacket* held;                       // The packet the last MESSAGE event points into
    NET_EVENT queue[NET_QUEUE_SIZE];        // Events waiting to be reported
    int queue_first, queue_count;
    int (*pick)(const char*, const int*);   // Host: see net_set_picker
};


//-----------------------------------------------------------------------------------------------
// Little helpers
//-----------------------------------------------------------------------------------------------
static void net_copy_name(char* to, const char* from, int fallback_number)
{
    // <ZZ> Copies a player name, cut to fit, with anything but printable ASCII dropped...
    int i = 0;
    if(from)
    {
        while(*from && i < NET_NAME_SIZE-1)
        {
            if(*from >= 32 && *from < 127) to[i++] = *from;
            from++;
        }
    }
    to[i] = 0;
    if(i == 0) snprintf(to, NET_NAME_SIZE, "Player %d", fallback_number+1);
}

static void net_queue(NET* net, int type, int peer, int reason)
{
    NET_EVENT* event;
    if(net->queue_count >= NET_QUEUE_SIZE)
    {
        log_message("ERROR:  Network event queue is full, dropping event %d", type);
        return;
    }
    event = &net->queue[(net->queue_first + net->queue_count) % NET_QUEUE_SIZE];
    memset(event, 0, sizeof(*event));
    event->type = type;
    event->peer = peer;
    event->reason = reason;
    net->queue_count++;
}

static void net_peer_setup(ENetPeer* peer)
{
    // <ZZ> Timeouts, and no packet throttle: ENet would otherwise drop unreliable messages
    //      on purpose whenever the round trip time jumps (after a big reliable message, say),
    //      most of them under Wine.  Four players need little bandwidth, and the game
    //      decides how often it sends snapshots...
    enet_peer_timeout(peer, NET_TIMEOUT_LIMIT, NET_TIMEOUT_MINIMUM, NET_TIMEOUT_MAXIMUM);
    enet_peer_throttle_configure(peer, ENET_PEER_PACKET_THROTTLE_INTERVAL, ENET_PEER_PACKET_THROTTLE_SCALE, 0);
}

static int net_peer_slot(ENetPeer* peer)
{
    // <ZZ> Host: the peer number of a client, or -1 if it hasn't joined...
    return peer->data ? ((int) (size_t) peer->data) - 1 : -1;
}

static void net_send_raw(ENetPeer* peer, const unsigned char* data, int length)
{
    // <ZZ> Sends one of the transport's own messages (always reliable)...
    ENetPacket* packet = enet_packet_create(data, length, ENET_PACKET_FLAG_RELIABLE);
    if(packet && enet_peer_send(peer, NET_RELIABLE, packet) < 0) enet_packet_destroy(packet);
}

static int net_put_name(unsigned char* buffer, int at, const char* name)
{
    int length = (int) strlen(name) + 1;
    memcpy(buffer + at, name, length);
    return at + length;
}

static int net_get_name(const unsigned char* data, int length, int at, char* name)
{
    // <ZZ> Reads a 0-terminated name at data+at, returns where it ends or -1 if it doesn't...
    int start = at;
    while(at < length && data[at] != 0) at++;
    if(at >= length) return -1;
    {
        char raw[256];
        int size = at - start;
        if(size > 255) size = 255;
        memcpy(raw, data + start, size);
        raw[size] = 0;
        net_copy_name(name, raw, 0);
    }
    return at + 1;
}

const char* net_reason_text(int reason)
{
    switch(reason)
    {
        case NET_REASON_LOST:        return "connection lost";
        case NET_REASON_LEFT:        return "left";
        case NET_REASON_HOST_QUIT:   return "the host closed the game";
        case NET_REASON_PROTOCOL:    return "different game version";
        case NET_REASON_DATA:        return "different datafile.sdf";
        case NET_REASON_FULL:        return "the game is full";
        case NET_REASON_BAD_HELLO:   return "not a SoulFu client";
        case NET_REASON_UNREACHABLE: return "host not found";
        case NET_REASON_KICKED:      return "kicked";
    }
    return "unknown reason";
}


int net_local_address(char* text, int size)
{
    // <ZZ> Asks the system which of our addresses it would use to reach the internet.  Connecting
    //      a UDP socket sends nothing, so it doesn't matter that nobody's at 192.0.2.1 (an
    //      address reserved for documentation)...
    ENetAddress address;
    ENetSocket socket;
    int found = 0;
    text[0] = 0;
    if(enet_initialize() != 0) return 0;
    socket = enet_socket_create(ENET_SOCKET_TYPE_DATAGRAM);
    if(socket != ENET_SOCKET_NULL)
    {
        if(enet_address_set_host_ip(&address, "192.0.2.1") == 0)
        {
            address.port = NET_DEFAULT_PORT;
            found = (enet_socket_connect(socket, &address) == 0 && enet_socket_get_address(socket, &address) == 0 &&
                     address.host != ENET_HOST_ANY && enet_address_get_host_ip(&address, text, (size_t) size) == 0);
        }
        enet_socket_destroy(socket);
    }
    enet_deinitialize();
    if(!found) text[0] = 0;
    return found;
}


//-----------------------------------------------------------------------------------------------
// Starting and stopping
//-----------------------------------------------------------------------------------------------
static NET* net_new(const char* name, unsigned int data_hash)
{
    NET* net;
    if(enet_initialize() != 0)
    {
        log_message("ERROR:  Couldn't start ENet");
        return NULL;
    }
    net = calloc(1, sizeof(NET));
    if(!net)
    {
        enet_deinitialize();
        return NULL;
    }
    net->self = -1;
    net->data_hash = data_hash;
    net_copy_name(net->name, name, 0);
    return net;
}

NET* net_host(unsigned short port, const char* name, unsigned int data_hash)
{
    // <ZZ> Starts hosting a game...
    ENetAddress address;
    NET* net = net_new(name, data_hash);
    if(!net) return NULL;

    address.host = ENET_HOST_ANY;
    address.port = port;
    net->host = enet_host_create(&address, (NET_MAX_PEERS-1) + NET_SPARE_PEERS, NET_CHANNELS, 0, 0);
    if(!net->host)
    {
        log_message("ERROR:  Couldn't listen on UDP port %d (is another game using it?)", port);
        net_close(net, 0);
        return NULL;
    }
    net->hello_deadline = calloc(net->host->peerCount, sizeof(enet_uint32));
    if(!net->hello_deadline)
    {
        net_close(net, 0);
        return NULL;
    }
    net->is_host = 1;
    net->self = NET_HOST;
    net->connected = 1;
    net->active[NET_HOST] = 1;
    strcpy(net->names[NET_HOST], net->name);
    log_message("INFO:   Hosting a network game on UDP port %d as %s", net->host->address.port, net->name);
    return net;
}

NET* net_join(const char* address_text, const char* name, unsigned int data_hash)
{
    // <ZZ> Starts joining a game at "host" or "host:port"...
    ENetAddress address;
    char host_name[256];
    const char* colon;
    unsigned long port = NET_DEFAULT_PORT;
    NET* net;

    if(!address_text || !*address_text) return NULL;
    snprintf(host_name, sizeof(host_name), "%s", address_text);
    colon = strrchr(address_text, ':');
    if(colon)
    {
        char* end;
        port = strtoul(colon+1, &end, 10);
        if(*end != 0 || port == 0 || port > 65535)
        {
            log_message("ERROR:  Bad port in %s", address_text);
            return NULL;
        }
        host_name[colon - address_text] = 0;
    }

    net = net_new(name, data_hash);
    if(!net) return NULL;
    log_message("INFO:   Joining a network game at %s port %lu as %s", host_name, port, net->name);
    if(enet_address_set_host(&address, host_name) != 0)
    {
        log_message("ERROR:  Couldn't find %s", host_name);
        net_close(net, 0);
        return NULL;
    }
    address.port = (enet_uint16) port;
    net->host_address = address;
    net->host = enet_host_create(NULL, 1, NET_CHANNELS, 0, 0);
    if(net->host)
    {
        net->peers[NET_HOST] = enet_host_connect(net->host, &address, NET_CHANNELS, NET_CONNECT_MAGIC);
    }
    if(!net->host || !net->peers[NET_HOST])
    {
        log_message("ERROR:  Couldn't start a connection to %s", address_text);
        net_close(net, 0);
        return NULL;
    }
    enet_peer_timeout(net->peers[NET_HOST], NET_TIMEOUT_LIMIT, NET_TIMEOUT_MINIMUM, NET_TIMEOUT_MAXIMUM);
    net->join_deadline = enet_time_get() + NET_JOIN_TIMEOUT;
    return net;
}

void net_set_picker(NET* net, int (*pick)(const char* name, const int* active))
{
    if(net) net->pick = pick;
}

void net_close(NET* net, int linger_ms)
{
    // <ZZ> Says goodbye to everyone, waits a little for it to arrive, and frees it all...
    ENetEvent event;
    size_t i;
    int waiting = 0;

    if(!net) return;
    if(net->held) enet_packet_destroy(net->held);
    if(net->host)
    {
        for(i = 0; i < net->host->peerCount; i++)
        {
            ENetPeer* peer = &net->host->peers[i];
            if(peer->state == ENET_PEER_STATE_DISCONNECTED) continue;
            if(peer->state == ENET_PEER_STATE_CONNECTED)
            {
                enet_peer_disconnect(peer, net->is_host ? NET_REASON_HOST_QUIT : NET_REASON_LEFT);
                waiting++;
            }
            else
            {
                enet_peer_reset(peer);
            }
        }
        if(waiting && linger_ms > 0)
        {
            enet_uint32 end = enet_time_get() + (enet_uint32) linger_ms;
            while(waiting > 0 && ENET_TIME_LESS(enet_time_get(), end) &&
                  enet_host_service(net->host, &event, ENET_TIME_DIFFERENCE(end, enet_time_get())) > 0)
            {
                if(event.type == ENET_EVENT_TYPE_RECEIVE) enet_packet_destroy(event.packet);
                if(event.type == ENET_EVENT_TYPE_DISCONNECT) waiting--;
            }
        }
        enet_host_flush(net->host);
        enet_host_destroy(net->host);
    }
    free(net->hello_deadline);
    free(net);
    enet_deinitialize();
}


//-----------------------------------------------------------------------------------------------
// The host's side of the handshake
//-----------------------------------------------------------------------------------------------
static void net_host_refuse(NET* net, ENetPeer* peer, int reason)
{
    log_message("INFO:   Refusing a client: %s", net_reason_text(reason));
    net->hello_deadline[peer - net->host->peers] = 0;
    enet_peer_disconnect(peer, reason);
}

static void net_host_peer_gone(NET* net, ENetPeer* peer, int reason);

static void net_host_replace(NET* net, const char* name)
{
    // <ZZ> Somebody whose game crashed, or who lost the connection, may be back before we
    //      noticed, maybe from another address (a phone that left the Wi-Fi).  Lets go of the
    //      old connection if it has the same name and is silent: one that works never is for
    //      that long, so nobody who's playing can be pushed out...
    ENetPeer* old;
    int i;
    for(i = 1; i < NET_MAX_PEERS; i++)
    {
        old = net->peers[i];
        if(net->active[i] && old && strcmp(net->names[i], name) == 0 &&
           ENET_TIME_DIFFERENCE(net->host->serviceTime, old->lastReceiveTime) >= NET_SILENT)
        {
            log_message("INFO:   %s is back before the old connection timed out", name);
            net_host_peer_gone(net, old, NET_REASON_LOST);
            enet_peer_reset(old);
            return;
        }
    }
}

static void net_host_hello(NET* net, ENetPeer* peer, const unsigned char* data, int length)
{
    // <ZZ> Checks a new client's HELLO and lets it in or refuses it...
    unsigned char buffer[2 + NET_MAX_PEERS*(1+NET_NAME_SIZE) + 1];
    unsigned int protocol, hash;
    char name[NET_NAME_SIZE];
    int slot, at, i, count;

    if(length < 11 || data[0] != NET_MSG_HELLO || memcmp(data+1, "SFNT", 4) != 0)
    {
        net_host_refuse(net, peer, NET_REASON_BAD_HELLO);
        return;
    }
    protocol = (data[5] << 8) | data[6];
    hash = ((unsigned int) data[7] << 24) | (data[8] << 16) | (data[9] << 8) | data[10];
    if(net_get_name(data, length, 11, name) < 0)
    {
        net_host_refuse(net, peer, NET_REASON_BAD_HELLO);
        return;
    }
    if(protocol != NET_PROTOCOL_VERSION)
    {
        net_host_refuse(net, peer, NET_REASON_PROTOCOL);
        return;
    }
    if(hash != net->data_hash)
    {
        net_host_refuse(net, peer, NET_REASON_DATA);
        return;
    }
    net_host_replace(net, name);
    slot = -1;
    if(net->pick)
    {
        slot = net->pick(name, net->active);
    }
    else
    {
        for(i = 1; i < NET_MAX_PEERS && slot < 0; i++)
        {
            if(!net->active[i]) slot = i;
        }
    }
    if(slot < 1 || slot >= NET_MAX_PEERS || net->active[slot])
    {
        net_host_refuse(net, peer, NET_REASON_FULL);
        return;
    }

    // Welcome aboard
    net->hello_deadline[peer - net->host->peers] = 0;
    net_copy_name(net->names[slot], name, slot);
    net->active[slot] = 1;
    net->peers[slot] = peer;
    peer->data = (void*) (size_t) (slot+1);
    log_message("INFO:   %s joined as player %d (%u.%u.%u.%u)", net->names[slot], slot+1,
        peer->address.host & 255, (peer->address.host >> 8) & 255, (peer->address.host >> 16) & 255, peer->address.host >> 24);

    // Tell it its number and who's here...
    buffer[0] = NET_MSG_WELCOME;
    buffer[1] = (unsigned char) slot;
    at = 3;
    count = 0;
    for(i = 0; i < NET_MAX_PEERS; i++)
    {
        if(net->active[i] && i != slot)
        {
            buffer[at++] = (unsigned char) i;
            at = net_put_name(buffer, at, net->names[i]);
            count++;
        }
    }
    buffer[2] = (unsigned char) count;
    net_send_raw(peer, buffer, at);

    // ...and tell the others about it
    buffer[0] = NET_MSG_PEER_JOINED;
    buffer[1] = (unsigned char) slot;
    at = net_put_name(buffer, 2, net->names[slot]);
    for(i = 1; i < NET_MAX_PEERS; i++)
    {
        if(net->active[i] && i != slot) net_send_raw(net->peers[i], buffer, at);
    }
    net_queue(net, NET_EVENT_PEER_JOINED, slot, 0);
}

static void net_host_peer_gone(NET* net, ENetPeer* peer, int reason)
{
    // <ZZ> A client disconnected or timed out...
    unsigned char buffer[3];
    int slot = net_peer_slot(peer);
    int i;

    net->hello_deadline[peer - net->host->peers] = 0;
    peer->data = NULL;
    if(slot < 0) return;    // Never joined, nobody needs to know

    log_message("INFO:   %s (player %d) left: %s", net->names[slot], slot+1, net_reason_text(reason));
    net->active[slot] = 0;
    net->peers[slot] = NULL;
    buffer[0] = NET_MSG_PEER_LEFT;
    buffer[1] = (unsigned char) slot;
    buffer[2] = (unsigned char) reason;
    for(i = 1; i < NET_MAX_PEERS; i++)
    {
        if(net->active[i]) net_send_raw(net->peers[i], buffer, 3);
    }
    net_queue(net, NET_EVENT_PEER_LEFT, slot, reason);
}

static void net_host_check_hellos(NET* net)
{
    // <ZZ> Drops connections that never said HELLO...
    size_t i;
    enet_uint32 now = enet_time_get();
    for(i = 0; i < net->host->peerCount; i++)
    {
        if(net->hello_deadline[i] && ENET_TIME_GREATER_EQUAL(now, net->hello_deadline[i]))
        {
            net_host_refuse(net, &net->host->peers[i], NET_REASON_BAD_HELLO);
        }
    }
}


//-----------------------------------------------------------------------------------------------
// The client's side of the handshake
//-----------------------------------------------------------------------------------------------
static void net_client_hello(NET* net)
{
    unsigned char buffer[11 + NET_NAME_SIZE];
    int at;
    buffer[0] = NET_MSG_HELLO;
    memcpy(buffer+1, "SFNT", 4);
    buffer[5] = (unsigned char) (NET_PROTOCOL_VERSION >> 8);
    buffer[6] = (unsigned char) NET_PROTOCOL_VERSION;
    buffer[7] = (unsigned char) (net->data_hash >> 24);
    buffer[8] = (unsigned char) (net->data_hash >> 16);
    buffer[9] = (unsigned char) (net->data_hash >> 8);
    buffer[10] = (unsigned char) net->data_hash;
    at = net_put_name(buffer, 11, net->name);
    net_send_raw(net->peers[NET_HOST], buffer, at);
}

static void net_client_control(NET* net, const unsigned char* data, int length)
{
    // <ZZ> Handles WELCOME, PEER_JOINED and PEER_LEFT from the host...
    int at, i, count, peer;
    char name[NET_NAME_SIZE];

    if(length < 2) return;
    if(data[0] == NET_MSG_WELCOME && !net->connected && length >= 3)
    {
        peer = data[1];
        if(peer < 1 || peer >= NET_MAX_PEERS) return;
        net->self = peer;
        net->connected = 1;
        net->active[peer] = 1;
        strcpy(net->names[peer], net->name);
        net_queue(net, NET_EVENT_CONNECTED, peer, 0);
        count = data[2];
        at = 3;
        for(i = 0; i < count && at < length; i++)
        {
            peer = data[at++];
            at = net_get_name(data, length, at, name);
            if(at < 0) break;
            if(peer >= NET_MAX_PEERS || peer == net->self) continue;
            net->active[peer] = 1;
            strcpy(net->names[peer], name);
            net_queue(net, NET_EVENT_PEER_JOINED, peer, 0);
        }
        log_message("INFO:   Joined the network game as player %d", net->self+1);
    }
    else if(data[0] == NET_MSG_PEER_JOINED && net->connected)
    {
        peer = data[1];
        if(peer >= NET_MAX_PEERS || peer == net->self || net_get_name(data, length, 2, name) < 0) return;
        net->active[peer] = 1;
        strcpy(net->names[peer], name);
        log_message("INFO:   %s joined as player %d", name, peer+1);
        net_queue(net, NET_EVENT_PEER_JOINED, peer, 0);
    }
    else if(data[0] == NET_MSG_PEER_LEFT && net->connected && length >= 3)
    {
        peer = data[1];
        if(peer >= NET_MAX_PEERS || peer == net->self || !net->active[peer]) return;
        net->active[peer] = 0;
        log_message("INFO:   %s (player %d) left: %s", net->names[peer], peer+1, net_reason_text(data[2]));
        net_queue(net, NET_EVENT_PEER_LEFT, peer, data[2]);
    }
}


//-----------------------------------------------------------------------------------------------
// Every frame
//-----------------------------------------------------------------------------------------------
int net_service(NET* net, NET_EVENT* event)
{
    // <ZZ> Reports the next thing that happened, or returns 0 when there's nothing left...
    ENetEvent enet_event;
    int slot, reason;

    memset(event, 0, sizeof(*event));
    if(!net) return 0;
    if(net->held)
    {
        enet_packet_destroy(net->held);
        net->held = NULL;
    }
    if(net->is_host) net_host_check_hellos(net);
    if(!net->is_host && !net->connected && !net->lost && ENET_TIME_GREATER_EQUAL(enet_time_get(), net->join_deadline))
    {
        // ENet alone would keep trying for about 15 s
        log_message("INFO:   The host didn't answer in %d seconds", NET_JOIN_TIMEOUT/1000);
        enet_peer_reset(net->peers[NET_HOST]);
        net->peers[NET_HOST] = NULL;
        net->lost = 1;
        net_queue(net, NET_EVENT_DISCONNECTED, NET_HOST, NET_REASON_UNREACHABLE);
    }

    while(1)
    {
        if(net->queue_count > 0)
        {
            *event = net->queue[net->queue_first];
            net->queue_first = (net->queue_first + 1) % NET_QUEUE_SIZE;
            net->queue_count--;
            return 1;
        }
        if(net->lost || enet_host_service(net->host, &enet_event, 0) <= 0) return 0;

        switch(enet_event.type)
        {
            case ENET_EVENT_TYPE_CONNECT:
                if(net->is_host)
                {
                    net_peer_setup(enet_event.peer);
                    enet_event.peer->data = NULL;
                    if(enet_event.data != NET_CONNECT_MAGIC)
                    {
                        net_host_refuse(net, enet_event.peer, NET_REASON_BAD_HELLO);
                    }
                    else
                    {
                        enet_uint32 deadline = enet_time_get() + NET_HELLO_TIMEOUT;
                        net->hello_deadline[enet_event.peer - net->host->peers] = deadline ? deadline : 1;
                    }
                }
                else
                {
                    net_peer_setup(enet_event.peer);
                    net_client_hello(net);
                }
                break;

            case ENET_EVENT_TYPE_DISCONNECT:
                reason = (int) enet_event.data;
                if(net->is_host)
                {
                    net_host_peer_gone(net, enet_event.peer, reason);
                }
                else
                {
                    if(!net->connected && reason == NET_REASON_LOST) reason = NET_REASON_UNREACHABLE;
                    log_message("INFO:   Disconnected from the network game: %s", net_reason_text(reason));
                    net->connected = 0;
                    net->lost = 1;
                    net->peers[NET_HOST] = NULL;
                    net_queue(net, NET_EVENT_DISCONNECTED, NET_HOST, reason);
                }
                break;

            case ENET_EVENT_TYPE_RECEIVE:
                if(enet_event.packet->dataLength < 1)
                {
                    enet_packet_destroy(enet_event.packet);
                    break;
                }
                if(net->is_host)
                {
                    slot = net_peer_slot(enet_event.peer);
                    if(slot < 0)
                    {
                        if(enet_event.peer->state == ENET_PEER_STATE_CONNECTED &&
                           net->hello_deadline[enet_event.peer - net->host->peers])
                        {
                            net_host_hello(net, enet_event.peer, enet_event.packet->data, (int) enet_event.packet->dataLength);
                        }
                        enet_packet_destroy(enet_event.packet);
                        break;
                    }
                }
                else
                {
                    slot = NET_HOST;
                    if(enet_event.packet->data[0] < NET_MSG_GAME)
                    {
                        net_client_control(net, enet_event.packet->data, (int) enet_event.packet->dataLength);
                        enet_packet_destroy(enet_event.packet);
                        break;
                    }
                    if(!net->connected)
                    {
                        enet_packet_destroy(enet_event.packet);
                        break;
                    }
                }
                if(enet_event.packet->data[0] < NET_MSG_GAME)
                {
                    // Clients don't send the transport's messages after HELLO
                    enet_packet_destroy(enet_event.packet);
                    break;
                }
                net->held = enet_event.packet;
                event->type = NET_EVENT_MESSAGE;
                event->peer = slot;
                event->channel = enet_event.channelID;
                event->message_type = enet_event.packet->data[0];
                event->data = enet_event.packet->data + 1;
                event->length = (int) enet_event.packet->dataLength - 1;
                return 1;

            default:
                break;
        }
    }
}

void net_flush(NET* net)
{
    if(net && net->host && !net->lost) enet_host_flush(net->host);
}

int net_send(NET* net, int peer, int channel, int type, const void* data, int length)
{
    // <ZZ> Queues a message for one peer or all of them...
    ENetPacket* packet;
    int i, sent = 0;

    if(!net || !net->connected || type < NET_MSG_GAME || type > 255 || length < 0) return 0;
    if(peer != NET_ALL && (peer < 0 || peer >= NET_MAX_PEERS || peer == net->self || !net->active[peer])) return 0;
    if(!net->is_host && peer != NET_ALL && peer != NET_HOST) return 0;  // Clients only talk to the host
    packet = enet_packet_create(NULL, (size_t) length + 1,
        channel == NET_RELIABLE ? ENET_PACKET_FLAG_RELIABLE : ENET_PACKET_FLAG_UNRELIABLE_FRAGMENT);
    if(!packet) return 0;
    packet->data[0] = (enet_uint8) type;
    if(length > 0) memcpy(packet->data + 1, data, length);
    channel = (channel == NET_RELIABLE) ? NET_RELIABLE : NET_UNRELIABLE;

    if(!net->is_host)
    {
        if(net->peers[NET_HOST] && enet_peer_send(net->peers[NET_HOST], (enet_uint8) channel, packet) == 0) sent = 1;
    }
    else
    {
        for(i = 1; i < NET_MAX_PEERS; i++)
        {
            if(net->active[i] && (peer == NET_ALL || peer == i))
            {
                if(enet_peer_send(net->peers[i], (enet_uint8) channel, packet) == 0) sent++;
            }
        }
    }
    if(sent == 0) enet_packet_destroy(packet);  // Nobody took it (ENet frees it once everyone has)
    return sent;
}

void net_kick(NET* net, int peer)
{
    if(net && net->is_host && peer > 0 && peer < NET_MAX_PEERS && net->active[peer])
    {
        enet_peer_disconnect(net->peers[peer], NET_REASON_KICKED);
    }
}


//-----------------------------------------------------------------------------------------------
// Questions
//-----------------------------------------------------------------------------------------------
int net_is_host(NET* net)       { return net && net->is_host; }
int net_is_connected(NET* net)  { return net && net->connected; }
int net_self(NET* net)          { return net ? net->self : -1; }
unsigned short net_port(NET* net) { return (net && net->host) ? net->host->address.port : 0; }

int net_peer_active(NET* net, int peer)
{
    return net && peer >= 0 && peer < NET_MAX_PEERS && net->active[peer];
}

const char* net_peer_name(NET* net, int peer)
{
    return net_peer_active(net, peer) ? net->names[peer] : "";
}

int net_peer_ping(NET* net, int peer)
{
    if(!net_peer_active(net, peer) || peer == net->self) return -1;
    if(net->is_host) return (int) net->peers[peer]->roundTripTime;
    return net->peers[NET_HOST] ? (int) net->peers[NET_HOST]->roundTripTime : -1;
}

int net_host_address(NET* net, char* text, int size)
{
    char ip[64];
    if(!net || net->is_host || enet_address_get_host_ip(&net->host_address, ip, sizeof(ip)) != 0) return 0;
    snprintf(text, (size_t) size, "%s:%u", ip, net->host_address.port);
    return 1;
}

int net_peer_count(NET* net)
{
    int i, count = 0;
    if(!net) return 0;
    for(i = 0; i < NET_MAX_PEERS; i++) count += net->active[i];
    return count;
}
