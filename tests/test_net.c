// Test for source/net.c, the network transport: a host and clients in one process,
// talking over 127.0.0.1. Also pokes the host with raw ENet connections that break
// the handshake.
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <enet/enet.h>
#include <enet/time.h>      // ENET_TIME_* (not included by enet.h)

#include "../source/logfile.h"
#include "../source/net.h"

static int verbose = 0;
void log_message(char* format, ...)
{
    va_list args;
    if(!verbose) return;
    va_start(args, format);
    printf("        log: ");
    vprintf(format, args);
    printf("\n");
    va_end(args);
}

static int failures = 0;
#define CHECK(what, condition) do { \
    if(condition) printf("  ok    %s\n", what); \
    else { printf("  FAIL  %s\n", what); failures++; } } while(0)

#define DATA_HASH 0x12345678u

static void sleep_ms(int ms);

//-----------------------------------------------------------------------------------------------
// Each node records what net_service reports, messages with a copy of their payload
//-----------------------------------------------------------------------------------------------
#define MAX_RECORDED 4096
typedef struct
{
    NET* net;
    int count;
    NET_EVENT events[MAX_RECORDED];
    unsigned char* payload[MAX_RECORDED];
} NODE;

static NODE nodes[16];
static int node_count = 0;

static NODE* node_add(NET* net)
{
    NODE* node = &nodes[node_count++];
    memset(node, 0, sizeof(*node));
    node->net = net;
    return node;
}

static void node_close(NODE* node, int linger_ms)
{
    net_close(node->net, linger_ms);
    node->net = NULL;
}

static void node_forget(NODE* node)
{
    int i;
    for(i = 0; i < node->count; i++) free(node->payload[i]);
    node->count = 0;
}

static void pump_once(void)
{
    int i;
    NET_EVENT event;
    for(i = 0; i < node_count; i++)
    {
        NODE* node = &nodes[i];
        if(!node->net) continue;
        while(net_service(node->net, &event))
        {
            if(node->count < MAX_RECORDED)
            {
                node->events[node->count] = event;
                node->payload[node->count] = NULL;
                if(event.type == NET_EVENT_MESSAGE)
                {
                    node->payload[node->count] = malloc(event.length + 1);
                    memcpy(node->payload[node->count], event.data, event.length);
                    node->events[node->count].data = node->payload[node->count];
                }
                node->count++;
            }
        }
        net_flush(node->net);
    }
}

static int find_event(NODE* node, int type, int peer)
{
    // Index of the first recorded event of that type (and peer, unless -1), or -1
    int i;
    for(i = 0; i < node->count; i++)
    {
        if(node->events[i].type == type && (peer < 0 || node->events[i].peer == peer)) return i;
    }
    return -1;
}

static int count_events(NODE* node, int type)
{
    int i, count = 0;
    for(i = 0; i < node->count; i++) count += (node->events[i].type == type);
    return count;
}

// Services everything until node has an event of that type (and peer), or ms pass
static int wait_for(NODE* node, int type, int peer, int ms)
{
    enet_uint32 end = enet_time_get() + ms;
    while(find_event(node, type, peer) < 0 && ENET_TIME_LESS(enet_time_get(), end))
    {
        pump_once();
        sleep_ms(1);
    }
    return find_event(node, type, peer) >= 0;
}

static void pump_for(int ms)
{
    enet_uint32 end = enet_time_get() + ms;
    while(ENET_TIME_LESS(enet_time_get(), end))
    {
        pump_once();
        sleep_ms(1);
    }
}

//-----------------------------------------------------------------------------------------------
// A raw ENet client, to break the handshake on purpose
//-----------------------------------------------------------------------------------------------
static int raw_client(unsigned short port, enet_uint32 connect_data, const unsigned char* hello, int length)
{
    // Returns the reason the host disconnected it with, or -1 if it didn't
    ENetHost* host = enet_host_create(NULL, 1, 2, 0, 0);
    ENetAddress address;
    ENetEvent event;
    ENetPeer* peer;
    enet_uint32 end;
    int reason = -1;

    enet_address_set_host_ip(&address, "127.0.0.1");
    address.port = port;
    peer = enet_host_connect(host, &address, 2, connect_data);
    end = enet_time_get() + 8000;
    while(reason < 0 && ENET_TIME_LESS(enet_time_get(), end))
    {
        pump_once();
        if(enet_host_service(host, &event, 1) > 0)
        {
            if(event.type == ENET_EVENT_TYPE_CONNECT && hello)
            {
                enet_peer_send(peer, 0, enet_packet_create(hello, length, ENET_PACKET_FLAG_RELIABLE));
            }
            if(event.type == ENET_EVENT_TYPE_RECEIVE) enet_packet_destroy(event.packet);
            if(event.type == ENET_EVENT_TYPE_DISCONNECT) reason = (int) event.data;
        }
    }
    enet_host_destroy(host);
    return reason;
}

static int make_hello(unsigned char* buffer, int protocol, unsigned int hash, const char* name)
{
    buffer[0] = 1;  // NET_MSG_HELLO
    memcpy(buffer+1, "SFNT", 4);
    buffer[5] = (unsigned char) (protocol >> 8);
    buffer[6] = (unsigned char) protocol;
    buffer[7] = (unsigned char) (hash >> 24);
    buffer[8] = (unsigned char) (hash >> 16);
    buffer[9] = (unsigned char) (hash >> 8);
    buffer[10] = (unsigned char) hash;
    strcpy((char*) buffer+11, name);
    return 11 + (int) strlen(name) + 1;
}

#ifdef _WIN32
#include <windows.h>
static void sleep_ms(int ms) { Sleep(ms); }
#else
#include <time.h>
static void sleep_ms(int ms)
{
    struct timespec t;
    t.tv_sec = ms / 1000;
    t.tv_nsec = (ms % 1000) * 1000000L;
    nanosleep(&t, NULL);
}
#endif

//-----------------------------------------------------------------------------------------------
// The host's own idea of who gets which number: Zoe is 3, nobody else gets that
static int pick_slot(const char* name, const int* active)
{
    if(strcmp(name, "Zoe") == 0) return active[3] ? -1 : 3;
    return !active[1] ? 1 : !active[2] ? 2 : -1;
}

int main(int argc, char** argv)
{
    NODE *host, *a, *b, *c, *d;
    NET* crashed;
    unsigned short port;
    char address[64];
    unsigned char buffer[70000];
    unsigned char hello[64];
    int i, j, ok, length, last;

    verbose = (argc > 1 && strcmp(argv[1], "-v") == 0);
    if(enet_initialize() != 0)
    {
        printf("ENet didn't start\n");
        return 1;
    }

    printf("Joining\n");
    host = node_add(net_host(0, "Hosty", DATA_HASH));
    CHECK("the host starts on a free port", host->net && net_port(host->net) != 0);
    if(!host->net) return 1;
    port = net_port(host->net);
    snprintf(address, sizeof(address), "127.0.0.1:%u", port);
    CHECK("the host is peer 0 and connected", net_self(host->net) == NET_HOST && net_is_host(host->net) && net_is_connected(host->net));

    a = node_add(net_join(address, "Alice", DATA_HASH));
    CHECK("a client starts joining", a->net != NULL && !net_is_connected(a->net) && net_self(a->net) == -1);
    CHECK("the client is welcomed", wait_for(a, NET_EVENT_CONNECTED, -1, 3000));
    CHECK("the client is peer 1", net_self(a->net) == 1 && net_is_connected(a->net));
    CHECK("the host sees it join", wait_for(host, NET_EVENT_PEER_JOINED, 1, 3000));
    CHECK("the host knows its name", strcmp(net_peer_name(host->net, 1), "Alice") == 0);
    CHECK("the client knows the host's name", strcmp(net_peer_name(a->net, NET_HOST), "Hosty") == 0);
    CHECK("the client hears that the host is there", find_event(a, NET_EVENT_PEER_JOINED, NET_HOST) > find_event(a, NET_EVENT_CONNECTED, -1));

    b = node_add(net_join(address, "B\tob with a much too long name that goes on", DATA_HASH));
    CHECK("a second client is welcomed as peer 2", wait_for(b, NET_EVENT_CONNECTED, -1, 3000) && net_self(b->net) == 2);
    CHECK("it hears about the host and the first client", wait_for(b, NET_EVENT_PEER_JOINED, 1, 1000) && find_event(b, NET_EVENT_PEER_JOINED, NET_HOST) >= 0);
    CHECK("the first client hears about it", wait_for(a, NET_EVENT_PEER_JOINED, 2, 3000));
    CHECK("names are cleaned and cut", strcmp(net_peer_name(a->net, 2), "Bob with a much too long name t") == 0);
    CHECK("everyone counts three players", net_peer_count(host->net) == 3 && net_peer_count(a->net) == 3 && net_peer_count(b->net) == 3);

    printf("Reliable messages\n");
    for(i = 0; i < 500; i++)
    {
        buffer[0] = (unsigned char) (i >> 8);
        buffer[1] = (unsigned char) i;
        net_send(a->net, NET_HOST, NET_RELIABLE, NET_MSG_GAME + 1, buffer, 2);
    }
    pump_for(300);
    ok = (count_events(host, NET_EVENT_MESSAGE) == 500);
    j = 0;
    for(i = 0; i < host->count && ok; i++)
    {
        NET_EVENT* e = &host->events[i];
        if(e->type != NET_EVENT_MESSAGE) continue;
        ok = (e->peer == 1 && e->channel == NET_RELIABLE && e->message_type == NET_MSG_GAME + 1 &&
              e->length == 2 && ((e->data[0] << 8) | e->data[1]) == j);
        j++;
    }
    CHECK("500 messages from a client reach the host, in order", ok);

    for(i = 0; i < 65536; i++) buffer[i] = (unsigned char) (i * 7 + (i >> 8));
    node_forget(a);
    node_forget(b);
    CHECK("a 64 KB message is queued for both clients", net_send(host->net, NET_ALL, NET_RELIABLE, 200, buffer, 65536) == 2);
    wait_for(a, NET_EVENT_MESSAGE, -1, 3000);
    wait_for(b, NET_EVENT_MESSAGE, -1, 3000);
    i = find_event(a, NET_EVENT_MESSAGE, -1);
    j = find_event(b, NET_EVENT_MESSAGE, -1);
    CHECK("both get it whole", i >= 0 && j >= 0 &&
        a->events[i].length == 65536 && memcmp(a->events[i].data, buffer, 65536) == 0 && a->events[i].message_type == 200 &&
        b->events[j].length == 65536 && memcmp(b->events[j].data, buffer, 65536) == 0);
    CHECK("an empty message is fine", net_send(host->net, 1, NET_RELIABLE, NET_MSG_GAME, NULL, 0) == 1);

    printf("Unreliable messages\n");
    node_forget(a);
    for(i = 0; i < 100; i++)
    {
        buffer[0] = (unsigned char) i;
        net_send(host->net, 1, NET_UNRELIABLE, NET_MSG_GAME + 2, buffer, 1);
        if(i % 10 == 9) pump_once();
    }
    memset(buffer, 0xAB, 4000);
    net_send(host->net, 1, NET_UNRELIABLE, NET_MSG_GAME + 3, buffer, 4000);
    pump_for(300);
    length = 0;
    last = -1;
    ok = 1;
    for(i = 0; i < a->count; i++)
    {
        NET_EVENT* e = &a->events[i];
        if(e->type != NET_EVENT_MESSAGE) continue;
        if(e->message_type == NET_MSG_GAME + 2)
        {
            if(e->channel != NET_UNRELIABLE || e->data[0] <= last) ok = 0;
            last = e->data[0];
            length++;
        }
    }
    if(verbose || length < 90) printf("        (%d of 100 arrived, order %s)\n", length, ok ? "kept" : "broken");
    CHECK("almost all arrive over loopback, never out of order", ok && length >= 90);
    i = find_event(a, NET_EVENT_MESSAGE, -1);
    for(j = a->count-1; j >= 0 && a->events[j].message_type != NET_MSG_GAME + 3; j--);
    CHECK("a message bigger than a UDP packet arrives too", j >= 0 && a->events[j].length == 4000 && a->events[j].data[3999] == 0xAB);

    printf("What can't be sent\n");
    CHECK("clients can't send to each other", net_send(a->net, 2, NET_RELIABLE, NET_MSG_GAME, "x", 1) == 0);
    CHECK("nobody sends the transport's own types", net_send(host->net, NET_ALL, NET_RELIABLE, 3, "x", 1) == 0);
    CHECK("nor to an empty slot", net_send(host->net, 3, NET_RELIABLE, NET_MSG_GAME, "x", 1) == 0);

    printf("A full game\n");
    c = node_add(net_join(address, "Carol", DATA_HASH));
    CHECK("a third client is peer 3", wait_for(c, NET_EVENT_CONNECTED, -1, 3000) && net_self(c->net) == 3);
    d = node_add(net_join(address, "Dave", DATA_HASH));
    CHECK("a fourth is refused: the game is full", wait_for(d, NET_EVENT_DISCONNECTED, -1, 3000) &&
        d->events[find_event(d, NET_EVENT_DISCONNECTED, -1)].reason == NET_REASON_FULL && find_event(d, NET_EVENT_CONNECTED, -1) < 0);
    node_close(d, 0);

    printf("Leaving and coming back\n");
    node_forget(host);
    node_forget(b);
    node_close(a, 500);
    CHECK("the host sees the first client leave", wait_for(host, NET_EVENT_PEER_LEFT, 1, 3000) &&
        host->events[find_event(host, NET_EVENT_PEER_LEFT, 1)].reason == NET_REASON_LEFT);
    CHECK("so do the other clients", wait_for(b, NET_EVENT_PEER_LEFT, 1, 3000) &&
        b->events[find_event(b, NET_EVENT_PEER_LEFT, 1)].reason == NET_REASON_LEFT && !net_peer_active(b->net, 1));
    a = node_add(net_join(address, "Alice again", DATA_HASH));
    CHECK("a new client gets the free slot", wait_for(a, NET_EVENT_CONNECTED, -1, 3000) && net_self(a->net) == 1);

    node_forget(c);
    net_kick(host->net, 3);
    CHECK("a kicked client is told so", wait_for(c, NET_EVENT_DISCONNECTED, -1, 3000) &&
        c->events[find_event(c, NET_EVENT_DISCONNECTED, -1)].reason == NET_REASON_KICKED && !net_is_connected(c->net));
    CHECK("and can't send any more", net_send(c->net, NET_HOST, NET_RELIABLE, NET_MSG_GAME, "x", 1) == 0);
    node_close(c, 0);

    printf("Refused joins\n");
    d = node_add(net_join(address, "Wrong data", DATA_HASH + 1));
    CHECK("a client with another datafile.sdf is refused", wait_for(d, NET_EVENT_DISCONNECTED, -1, 3000) &&
        d->events[find_event(d, NET_EVENT_DISCONNECTED, -1)].reason == NET_REASON_DATA);
    node_close(d, 0);
    length = make_hello(hello, NET_PROTOCOL_VERSION + 1, DATA_HASH, "Future");
    CHECK("a client with another protocol is refused", raw_client(port, 0x53464E54u, hello, length) == NET_REASON_PROTOCOL);
    CHECK("a connection without SoulFu's magic is refused", raw_client(port, 42, NULL, 0) == NET_REASON_BAD_HELLO);
    length = make_hello(hello, NET_PROTOCOL_VERSION, DATA_HASH, "Liar");
    hello[1] = 'X';
    CHECK("a garbled hello is refused", raw_client(port, 0x53464E54u, hello, length) == NET_REASON_BAD_HELLO);
    CHECK("a connection that never says hello is dropped", raw_client(port, 0x53464E54u, NULL, 0) == NET_REASON_BAD_HELLO);
    CHECK("none of them showed up on the host", count_events(host, NET_EVENT_PEER_JOINED) == 1 && net_peer_count(host->net) == 3);

    printf("Bad addresses\n");
    CHECK("a bad port is refused at once", net_join("127.0.0.1:0", "x", DATA_HASH) == NULL &&
        net_join("127.0.0.1:99999", "x", DATA_HASH) == NULL && net_join("127.0.0.1:12ab", "x", DATA_HASH) == NULL);
    CHECK("so is no address", net_join("", "x", DATA_HASH) == NULL && net_join(NULL, "x", DATA_HASH) == NULL);
    CHECK("a second host can't take the same port", net_host(port, "Copycat", DATA_HASH) == NULL);

    printf("The host quits\n");
    node_forget(a);
    node_forget(b);
    node_close(host, 500);
    CHECK("clients are told the host closed the game",
        wait_for(a, NET_EVENT_DISCONNECTED, -1, 3000) && a->events[find_event(a, NET_EVENT_DISCONNECTED, -1)].reason == NET_REASON_HOST_QUIT &&
        wait_for(b, NET_EVENT_DISCONNECTED, -1, 3000) && b->events[find_event(b, NET_EVENT_DISCONNECTED, -1)].reason == NET_REASON_HOST_QUIT);
    node_close(a, 0);
    node_close(b, 0);

    printf("Coming back after a crash, and choosing who gets which number\n");
    host = node_add(net_host(0, "Hosty", DATA_HASH));
    net_set_picker(host->net, pick_slot);
    snprintf(address, sizeof(address), "127.0.0.1:%u", net_port(host->net));
    a = node_add(net_join(address, "Zoe", DATA_HASH));
    CHECK("the host gives a client the number it wants", wait_for(a, NET_EVENT_CONNECTED, -1, 3000) && net_self(a->net) == 3);
    b = node_add(net_join(address, "Zoe", DATA_HASH));
    CHECK("somebody with the same name can't push it out", wait_for(b, NET_EVENT_DISCONNECTED, -1, 3000) &&
        b->events[find_event(b, NET_EVENT_DISCONNECTED, -1)].reason == NET_REASON_FULL && net_peer_active(host->net, 3));
    node_close(b, 0);
    crashed = a->net;
    a->net = NULL;          // Not serviced any more, so it's silent
    pump_for(2300);
    CHECK("the host hasn't given up on a client that crashed 2 seconds ago", net_peer_active(host->net, 3));
    node_forget(host);
    b = node_add(net_join(address, "Zoe", DATA_HASH));
    CHECK("but it gets its number back at once", wait_for(b, NET_EVENT_CONNECTED, -1, 1500) && net_self(b->net) == 3);
    CHECK("and the host saw it leave, then join", find_event(host, NET_EVENT_PEER_LEFT, 3) >= 0 &&
        find_event(host, NET_EVENT_PEER_JOINED, 3) > find_event(host, NET_EVENT_PEER_LEFT, 3) &&
        host->events[find_event(host, NET_EVENT_PEER_LEFT, 3)].reason == NET_REASON_LOST);
    net_close(crashed, 0);
    pump_for(200);
    CHECK("the old connection's end doesn't disturb it", net_peer_active(host->net, 3) && net_is_connected(b->net));
    node_close(b, 0);
    node_close(host, 0);

    printf("Nobody there\n");
    a = node_add(net_join(address, "Lonely", DATA_HASH));
    i = (int) enet_time_get();
    CHECK("joining a port nobody listens on gives up", wait_for(a, NET_EVENT_DISCONNECTED, -1, 12000) &&
        a->events[find_event(a, NET_EVENT_DISCONNECTED, -1)].reason == NET_REASON_UNREACHABLE);
    i = (int) (enet_time_get() - (enet_uint32) i);
    CHECK("after about 8 seconds", i >= 7500 && i < 9500);
    CHECK("and stays quiet afterwards", (pump_for(100), count_events(a, NET_EVENT_DISCONNECTED) == 1));
    node_close(a, 0);

    for(i = 0; i < node_count; i++) node_forget(&nodes[i]);
    enet_deinitialize();
    printf(failures ? "%d FAILED\n" : "All passed\n", failures);
    return failures ? 1 : 0;
}
