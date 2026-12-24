// Test for source/net.c, the network transport, over a bad connection (badlink.c): packets
// get lost, late, doubled and out of order, the connection goes away for a while, or a
// client comes back from another address.
//
// Also two tools for the tests with whole games (test_net_*.sh):
//     test_badlink relay <port> <host port> <delay> <jitter> <loss> <seconds> <cut file>
//          A bad connection to a game on this computer, cut while the file exists
//     test_badlink garbage <host port> <datafile hash> <seconds>
//          Joins a game and sends it nonsense
#include "nodes.h"
#include "badlink.h"

static BADLINK* link_list[4];

static void pump_links_for(int ms)
{
    // pump_for with the relays
    enet_uint32 end = enet_time_get() + (enet_uint32) ms;
    int i;
    while(ENET_TIME_LESS(enet_time_get(), end))
    {
        for(i = 0; i < 4; i++) if(link_list[i]) badlink_update(link_list[i]);
        pump_once();
        sleep_ms(1);
    }
}

static int wait_link(NODE* node, int type, int peer, int ms)
{
    // wait_for with the relays; returns how long it took, or -1
    enet_uint32 start = enet_time_get();
    while(find_event(node, type, peer) < 0)
    {
        if(ENET_TIME_DIFFERENCE(enet_time_get(), start) >= (enet_uint32) ms) return -1;
        pump_links_for(2);
    }
    return (int) ENET_TIME_DIFFERENCE(enet_time_get(), start);
}

static int event_reason(NODE* node, int type)
{
    int i = find_event(node, type, -1);
    return (i < 0) ? -1 : node->events[i].reason;
}

static int numbers_in_order(NODE* node, int channel, int* highest)
{
    // How many numbered messages came on a channel, -1 if any was out of order or doubled
    int i, number, last = -1, count = 0;
    for(i = 0; i < node->count; i++)
    {
        NET_EVENT* e = &node->events[i];
        if(e->type != NET_EVENT_MESSAGE || e->channel != channel || e->length != 200) continue;
        number = (e->data[0] << 8) | e->data[1];
        if(number <= last) return -1;
        last = number;
        count++;
    }
    if(highest) *highest = last;
    return count;
}

static void send_numbers(NET* net, int peer, int first, int count)
{
    // One of each kind every 5 ms
    unsigned char data[200];
    int i;
    memset(data, 0x5A, sizeof(data));
    for(i = first; i < first + count; i++)
    {
        data[0] = (unsigned char) (i >> 8);
        data[1] = (unsigned char) i;
        net_send(net, peer, NET_RELIABLE, NET_MSG_GAME, data, sizeof(data));
        net_send(net, peer, NET_UNRELIABLE, NET_MSG_GAME+1, data, sizeof(data));
        pump_links_for(5);
    }
}

static int pick_slot(const char* name, const int* active)
{
    // Zoe is 3, and nobody else
    if(strcmp(name, "Zoe") == 0) return active[3] ? -1 : 3;
    return !active[1] ? 1 : !active[2] ? 2 : -1;
}

static void run_tests(void)
{
    static unsigned char big[65536];
    NODE *host, *a, *b, *c;
    NET* silent;
    BADLINK* link;
    char address[64], line[200];
    int i, j, up, down, last, joined, slowest, took;

    host = node_add(net_host(0, "Hosty", DATA_HASH));
    if(!host->net) { failures++; return; }
    net_set_picker(host->net, pick_slot);
    link = link_list[0] = badlink_open(0, net_port(host->net), 1);
    CHECK("the relay starts", link != NULL);
    if(!link) return;
    snprintf(address, sizeof(address), "127.0.0.1:%u", badlink_port(link));

    printf("200 ms ping, 80 ms jitter, 10%% lost and 5%% doubled each way\n");
    badlink_quality(link, 100, 40, 10, 5);
    a = node_add(net_join(address, "Alice", DATA_HASH));
    CHECK("a client joins", wait_link(a, NET_EVENT_CONNECTED, -1, 8000) >= 0);
    for(i = 0; i < 400; i += 20)
    {
        send_numbers(a->net, NET_HOST, i, 20);
        send_numbers(host->net, 1, i, 20);
    }
    for(i = 0; i < 100 && (numbers_in_order(host, NET_RELIABLE, NULL) != 400 || numbers_in_order(a, NET_RELIABLE, NULL) != 400); i++)
    {
        pump_links_for(100);
    }
    CHECK("reliable messages all arrive once and in order, both ways",
        numbers_in_order(host, NET_RELIABLE, NULL) == 400 && numbers_in_order(a, NET_RELIABLE, NULL) == 400);
    up = numbers_in_order(host, NET_UNRELIABLE, &last);
    down = numbers_in_order(a, NET_UNRELIABLE, &i);
    snprintf(line, sizeof(line), "unreliable ones never out of order or doubled (%d and %d of 400 arrived)", up, down);
    // Those that others overtook are dropped too
    CHECK(line, up > 40 && down > 40 && up < 400 && down < 400 && last > 370 && i > 370);

    for(i = 0; i < 65536; i++) big[i] = (unsigned char) (i * 7 + (i >> 8));
    node_forget(a);
    net_send(host->net, 1, NET_RELIABLE, 200, big, sizeof(big));
    took = wait_link(a, NET_EVENT_MESSAGE, -1, 20000);
    i = find_event(a, NET_EVENT_MESSAGE, -1);
    snprintf(line, sizeof(line), "a 64 KB message arrives whole (after %d ms)", took);
    CHECK(line, i >= 0 && a->events[i].length == 65536 && memcmp(a->events[i].data, big, 65536) == 0);
    CHECK("the client is still there", net_is_connected(a->net) && net_peer_active(host->net, 1));
    node_close(a, 0);
    badlink_quality(link, 30, 5, 0, 0);
    wait_link(host, NET_EVENT_PEER_LEFT, 1, 12000);

    printf("Joining with 20%% lost each way\n");
    badlink_quality(link, 50, 20, 20, 0);
    joined = slowest = 0;
    for(i = 0; i < 10; i++)
    {
        node_forget(host);
        a = node_add(net_join(address, "Alice", DATA_HASH));
        took = wait_link(a, NET_EVENT_CONNECTED, -1, 9000);
        if(took >= 0) joined++;
        if(took > slowest) slowest = took;
        // Say goodbye without losing that
        badlink_quality(link, 1, 0, 0, 0);
        pump_links_for(150);
        net_close(a->net, 0);
        a->net = NULL;
        if(took >= 0) wait_link(host, NET_EVENT_PEER_LEFT, 1, 12000);
        node_forget(a);
        node_count--;
        badlink_quality(link, 50, 20, 20, 0);
    }
    snprintf(line, sizeof(line), "%d of 10 join, the slowest after %d ms", joined, slowest);
    CHECK(line, joined >= 9);

    printf("The connection goes away for a while\n");
    badlink_quality(link, 30, 5, 0, 0);
    a = node_add(net_join(address, "Alice", DATA_HASH));
    wait_link(a, NET_EVENT_CONNECTED, -1, 8000);
    pump_links_for(500);
    node_forget(host);
    node_forget(a);
    badlink_cut(link, 1);
    send_numbers(a->net, NET_HOST, 0, 100);
    send_numbers(host->net, 1, 0, 100);
    pump_links_for(800);
    badlink_cut(link, 0);
    pump_links_for(2500);
    CHECK("2 seconds: nobody is thrown out", find_event(host, NET_EVENT_PEER_LEFT, -1) < 0 && find_event(a, NET_EVENT_DISCONNECTED, -1) < 0);
    CHECK("what was said meanwhile arrives", numbers_in_order(host, NET_RELIABLE, NULL) == 100 && numbers_in_order(a, NET_RELIABLE, NULL) == 100);
    badlink_cut(link, 1);
    pump_links_for(6000);
    badlink_cut(link, 0);
    pump_links_for(2000);
    CHECK("6 seconds: nobody is thrown out", find_event(host, NET_EVENT_PEER_LEFT, -1) < 0 && find_event(a, NET_EVENT_DISCONNECTED, -1) < 0);

    // One message is out of luck again and again, though everything else gets through...
    node_forget(a);
    badlink_lose_long(link, 600);
    net_send(host->net, 1, NET_RELIABLE, 200, big, 1000);
    for(i = 0; i < 60; i++)
    {
        net_send(host->net, 1, NET_RELIABLE, 201, big, 10);
        pump_links_for(200);
    }
    CHECK("one message lost for 12 seconds doesn't end the game", find_event(a, NET_EVENT_DISCONNECTED, -1) < 0 &&
        find_event(host, NET_EVENT_PEER_LEFT, -1) < 0 && find_event(a, NET_EVENT_MESSAGE, -1) < 0);
    badlink_lose_long(link, 0);
    took = wait_link(a, NET_EVENT_MESSAGE, -1, 10000);
    snprintf(line, sizeof(line), "and it's there soon after it can be (%d ms)", took);
    CHECK(line, took >= 0 && took < 2000);
    badlink_cut(link, 1);
    i = wait_link(a, NET_EVENT_DISCONNECTED, -1, 15000);
    j = wait_link(host, NET_EVENT_PEER_LEFT, 1, 15000);
    snprintf(line, sizeof(line), "for good: both notice (the client after %d ms)", i);
    CHECK(line, i >= 7000 && i <= 12000 && j >= 0 &&
        event_reason(a, NET_EVENT_DISCONNECTED) == NET_REASON_LOST && event_reason(host, NET_EVENT_PEER_LEFT) == NET_REASON_LOST);
    node_close(a, 0);
    a = node_add(net_join(address, "Alice", DATA_HASH));
    i = wait_link(a, NET_EVENT_DISCONNECTED, -1, 12000);
    CHECK("joining gives up after 8 seconds", i >= 7500 && i < 9500 && event_reason(a, NET_EVENT_DISCONNECTED) == NET_REASON_UNREACHABLE);
    node_close(a, 0);
    badlink_cut(link, 0);

    printf("Coming back from another address\n");
    b = node_add(net_join(address, "Zoe", DATA_HASH));
    CHECK("a client joins", wait_link(b, NET_EVENT_CONNECTED, -1, 3000) >= 0 && net_self(b->net) == 3);
    badlink_move(link);
    c = node_add(net_join(address, "Bob", DATA_HASH));
    CHECK("somebody else joins from the new address", wait_link(c, NET_EVENT_CONNECTED, -1, 3000) >= 0);
    silent = b->net;            // Its game doesn't know yet that its connection is no use any more
    b->net = NULL;
    pump_links_for(2300);
    CHECK("the host hasn't noticed that the first one is gone", net_peer_active(host->net, 3));
    node_forget(host);
    b = node_add(net_join(address, "Zoe", DATA_HASH));
    CHECK("it gets its number back", wait_link(b, NET_EVENT_CONNECTED, -1, 2000) >= 0 && net_self(b->net) == 3);
    CHECK("the host saw it leave, then join", find_event(host, NET_EVENT_PEER_LEFT, 3) >= 0 &&
        find_event(host, NET_EVENT_PEER_JOINED, 3) > find_event(host, NET_EVENT_PEER_LEFT, 3));
    net_close(silent, 0);
    pump_links_for(200);
    CHECK("the others are still there", net_is_connected(c->net) && net_peer_active(host->net, net_self(c->net)));
    node_close(b, 0);
    node_close(c, 0);
    node_close(host, 0);

    printf("Pushing somebody out\n");
    host = node_add(net_host(0, "Hosty", DATA_HASH));
    net_set_picker(host->net, pick_slot);
    for(i = 0; i < 2; i++)
    {
        badlink_close(link_list[i]);
        link_list[i] = badlink_open(0, net_port(host->net), 3);
    }
    badlink_move(link_list[1]);
    snprintf(address, sizeof(address), "127.0.0.1:%u", badlink_port(link_list[0]));
    a = node_add(net_join(address, "Zoe", DATA_HASH));
    wait_link(a, NET_EVENT_CONNECTED, -1, 3000);
    pump_links_for(2500);
    snprintf(address, sizeof(address), "127.0.0.1:%u", badlink_port(link_list[1]));
    b = node_add(net_join(address, "Zoe", DATA_HASH));
    CHECK("a name alone doesn't push out somebody who's playing", wait_link(b, NET_EVENT_DISCONNECTED, -1, 3000) >= 0 &&
        event_reason(b, NET_EVENT_DISCONNECTED) == NET_REASON_FULL && net_is_connected(a->net) && net_peer_active(host->net, 3));
    node_close(b, 0);
    node_close(a, 0);
    node_close(host, 0);
    for(i = 0; i < 4; i++) badlink_close(link_list[i]);
    for(i = 0; i < node_count; i++) node_forget(&nodes[i]);
}

//-----------------------------------------------------------------------------------------------
static int relay(char** arg)
{
    BADLINK* link = badlink_open((unsigned short) atoi(arg[0]), (unsigned short) atoi(arg[1]), 1);
    enet_uint32 end = enet_time_get() + (enet_uint32) atoi(arg[5])*1000;
    enet_uint32 next_look = enet_time_get();
    int cut = 0, now;
    FILE* file;
    if(!link) { printf("can't relay from port %s\n", arg[0]); return 1; }
    badlink_quality(link, atoi(arg[2]), atoi(arg[3]), atoi(arg[4]), 0);
    printf("ready\n");
    fflush(stdout);
    while(ENET_TIME_LESS(enet_time_get(), end))
    {
        badlink_update(link);
        if(ENET_TIME_GREATER_EQUAL(enet_time_get(), next_look))
        {
            next_look = enet_time_get() + 20;
            file = fopen(arg[6], "rb");
            now = (file != NULL);
            if(file) fclose(file);
            if(now != cut)
            {
                cut = now;
                badlink_cut(link, cut);
                printf(cut ? "cut\n" : "mended\n");
                fflush(stdout);
            }
        }
        sleep_ms(1);
    }
    badlink_close(link);
    return 0;
}

static unsigned int garbage_seed = 4711;
static int dice(int sides)
{
    garbage_seed = garbage_seed * 1103515245u + 12345u;
    return (int) ((garbage_seed >> 8) % (unsigned int) sides);
}

static int garbage(char** arg)
{
    static unsigned char data[70000];
    static const int good_length[4] = {34, 33, 30, 3};  // Input, config, keys, the shortest chat
    unsigned short port = (unsigned short) atoi(arg[0]);
    unsigned int hash = (unsigned int) strtoul(arg[1], NULL, 16);
    enet_uint32 end;
    ENetSocket socket = enet_socket_create(ENET_SOCKET_TYPE_DATAGRAM);
    ENetAddress address;
    ENetBuffer buffer;
    char text[64];
    NODE* node;
    int i, type, length, sent = 0, joined;

    snprintf(text, sizeof(text), "127.0.0.1:%u", port);
    node = node_add(net_join(text, "Garbo", hash));
    joined = wait_for(node, NET_EVENT_CONNECTED, -1, 8000);
    printf(joined ? "joined\n" : "couldn't join\n");
    fflush(stdout);
    enet_address_set_host_ip(&address, "127.0.0.1");
    address.port = port;
    end = enet_time_get() + (enet_uint32) atoi(arg[2])*1000;
    while(joined && ENET_TIME_LESS(enet_time_get(), end) && net_is_connected(node->net))
    {
        // Something that isn't even ENet...
        length = dice(100);
        for(i = 0; i < length; i++) data[i] = (unsigned char) dice(256);
        buffer.data = data;
        buffer.dataLength = (size_t) length;
        enet_socket_send(socket, &address, &buffer, 1);

        // ...and a message, half the time one of the kinds clients send
        type = dice(2) ? NET_MSG_GAME + dice(14) : NET_MSG_GAME + ((i = dice(4)) == 0 ? 0 : i == 1 ? 1 : i == 2 ? 10 : 11);
        i = dice(10);
        length = (i < 6) ? good_length[dice(4)] : (i < 9) ? dice(100) : (dice(20) == 0) ? 60000 : dice(2000);
        for(i = 0; i < length; i++) data[i] = (unsigned char) (dice(4) ? dice(256) : dice(2) ? 0 : 255);
        if(type == NET_MSG_GAME && dice(4)) for(i = 1; i < length; i++) data[i] = (unsigned char) (32 + dice(95));
        net_send(node->net, NET_HOST, dice(2) ? NET_RELIABLE : NET_UNRELIABLE, type, data, length);
        sent++;
        pump_once();
        node_forget(node);
        sleep_ms(5);
    }
    printf("sent %d messages\n%s\n", sent, net_is_connected(node->net) ? "still there" : "not there any more");
    node_close(node, 300);
    enet_socket_destroy(socket);
    return 0;
}

int main(int argc, char** argv)
{
    int result = 0;
    verbose = (argc > 1 && strcmp(argv[1], "-v") == 0);
    if(enet_initialize() != 0)
    {
        printf("ENet didn't start\n");
        return 1;
    }
    if(argc == 9 && strcmp(argv[1], "relay") == 0) result = relay(argv+2);
    else if(argc == 5 && strcmp(argv[1], "garbage") == 0) result = garbage(argv+2);
    else
    {
        run_tests();
        printf(failures ? "%d FAILED\n" : "All passed\n", failures);
        result = failures ? 1 : 0;
    }
    enet_deinitialize();
    return result;
}
