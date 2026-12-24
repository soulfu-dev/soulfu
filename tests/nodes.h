// Shared by the tests of the network transport (test_net.c, test_badlink.c): nodes, each a host
// or a client in this process, which record what net_service reports. Include it once.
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
