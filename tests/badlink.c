// badlink.c - see badlink.h
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <enet/enet.h>
#include <enet/time.h>

#include "badlink.h"

#define MAX_CLIENT  32
#define MAX_PACKET  4096        // ENet's are smaller
#define MAX_WAITING 2048

typedef struct
{
    int used;
    ENetAddress address;        // Where the client is
    ENetSocket socket;          // Ours for it, which the host sees
} CLIENT;

typedef struct
{
    int used;
    enet_uint32 due;
    int client;
    int to_host;
    int length;
    unsigned char* data;
} PACKET;

struct BADLINK
{
    ENetSocket socket;          // Where clients send to
    ENetAddress host;
    unsigned int seed;
    int delay, jitter, loss, twice, cut, lose_long;
    int last_ip;                // 127.0.0.x
    CLIENT client[MAX_CLIENT];
    PACKET waiting[MAX_WAITING];
};

static int dice(BADLINK* link, int sides)
{
    link->seed = link->seed * 1103515245u + 12345u;
    return (int) ((link->seed >> 8) % (unsigned int) sides);
}

static ENetSocket open_socket(int last_ip, unsigned short port)
{
    ENetAddress address;
    char ip[32];
    ENetSocket socket = enet_socket_create(ENET_SOCKET_TYPE_DATAGRAM);
    if(socket == ENET_SOCKET_NULL) return socket;
    snprintf(ip, sizeof(ip), "127.0.0.%d", last_ip);
    enet_address_set_host_ip(&address, ip);
    address.port = port;
    enet_socket_set_option(socket, ENET_SOCKOPT_NONBLOCK, 1);
    enet_socket_set_option(socket, ENET_SOCKOPT_RCVBUF, 1 << 20);
    enet_socket_set_option(socket, ENET_SOCKOPT_SNDBUF, 1 << 20);
    if(enet_socket_bind(socket, &address) < 0)
    {
        enet_socket_destroy(socket);
        return ENET_SOCKET_NULL;
    }
    return socket;
}

BADLINK* badlink_open(unsigned short port, unsigned short host_port, unsigned int seed)
{
    BADLINK* link = calloc(1, sizeof(BADLINK));
    if(!link) return NULL;
    link->socket = open_socket(1, port);
    if(link->socket == ENET_SOCKET_NULL)
    {
        free(link);
        return NULL;
    }
    enet_address_set_host_ip(&link->host, "127.0.0.1");
    link->host.port = host_port;
    link->seed = seed;
    link->last_ip = 1;
    return link;
}

void badlink_close(BADLINK* link)
{
    int i;
    if(!link) return;
    for(i = 0; i < MAX_WAITING; i++) free(link->waiting[i].data);
    for(i = 0; i < MAX_CLIENT; i++) if(link->client[i].used) enet_socket_destroy(link->client[i].socket);
    enet_socket_destroy(link->socket);
    free(link);
}

unsigned short badlink_port(BADLINK* link)
{
    ENetAddress address;
    return (enet_socket_get_address(link->socket, &address) == 0) ? address.port : 0;
}

void badlink_quality(BADLINK* link, int delay, int jitter, int loss, int twice)
{
    link->delay = delay;
    link->jitter = jitter;
    link->loss = loss;
    link->twice = twice;
}

void badlink_cut(BADLINK* link, int cut) { link->cut = cut; }
void badlink_lose_long(BADLINK* link, int length) { link->lose_long = length; }

void badlink_move(BADLINK* link)
{
    // (The host keeps sending to the old addresses, where nobody is any more)
    int i;
    link->last_ip++;
    for(i = 0; i < MAX_CLIENT; i++)
    {
        if(!link->client[i].used) continue;
        enet_socket_destroy(link->client[i].socket);
        link->client[i].socket = open_socket(link->last_ip, 0);
        if(link->client[i].socket == ENET_SOCKET_NULL) link->client[i].used = 0;
    }
}

static int find_client(BADLINK* link, const ENetAddress* address)
{
    int i;
    for(i = 0; i < MAX_CLIENT; i++)
    {
        if(link->client[i].used && link->client[i].address.host == address->host && link->client[i].address.port == address->port) return i;
    }
    for(i = 0; i < MAX_CLIENT && link->client[i].used; i++);
    if(i == MAX_CLIENT) return -1;
    link->client[i].socket = open_socket(link->last_ip, 0);
    if(link->client[i].socket == ENET_SOCKET_NULL) return -1;
    link->client[i].address = *address;
    link->client[i].used = 1;
    return i;
}

static void arrived(BADLINK* link, int client, int to_host, const unsigned char* data, int length)
{
    int i, copies;
    if(link->cut || dice(link, 100) < link->loss) return;
    if(link->lose_long && length >= link->lose_long) return;
    copies = (dice(link, 100) < link->twice) ? 2 : 1;
    for(i = 0; i < MAX_WAITING && copies > 0; i++)
    {
        PACKET* packet = &link->waiting[i];
        int delay = link->delay;
        if(packet->used) continue;
        if(link->jitter > 0) delay += dice(link, 2*link->jitter + 1) - link->jitter;
        packet->data = malloc(length + 1);
        if(!packet->data) return;
        memcpy(packet->data, data, length);
        packet->length = length;
        packet->client = client;
        packet->to_host = to_host;
        packet->due = enet_time_get() + (enet_uint32) (delay > 0 ? delay : 0);
        packet->used = 1;
        copies--;
    }
}

void badlink_update(BADLINK* link)
{
    static unsigned char data[MAX_PACKET];
    ENetAddress from;
    ENetBuffer buffer;
    PACKET* packet;
    int i, tries, length, next;

    buffer.data = data;
    buffer.dataLength = sizeof(data);
    // (An error may just say that an earlier packet found nobody)
    for(tries = 0; tries < 1000; tries++)
    {
        length = enet_socket_receive(link->socket, &from, &buffer, 1);
        if(length == 0) break;
        if(length < 0) continue;
        i = find_client(link, &from);
        if(i >= 0) arrived(link, i, 1, data, length);
    }
    for(i = 0; i < MAX_CLIENT; i++)
    {
        if(!link->client[i].used) continue;
        for(tries = 0; tries < 1000; tries++)
        {
            length = enet_socket_receive(link->client[i].socket, &from, &buffer, 1);
            if(length == 0) break;
            if(length > 0) arrived(link, i, 0, data, length);
        }
    }

    // Send what's due, the earliest first...
    while(1)
    {
        next = -1;
        for(i = 0; i < MAX_WAITING; i++)
        {
            packet = &link->waiting[i];
            if(packet->used && ENET_TIME_GREATER_EQUAL(enet_time_get(), packet->due) &&
               (next < 0 || ENET_TIME_LESS(packet->due, link->waiting[next].due))) next = i;
        }
        if(next < 0) break;
        packet = &link->waiting[next];
        if(!link->cut && link->client[packet->client].used)
        {
            buffer.data = packet->data;
            buffer.dataLength = (size_t) packet->length;
            if(packet->to_host) enet_socket_send(link->client[packet->client].socket, &link->host, &buffer, 1);
            else enet_socket_send(link->socket, &link->client[packet->client].address, &buffer, 1);
        }
        free(packet->data);
        packet->data = NULL;
        packet->used = 0;
    }
}
