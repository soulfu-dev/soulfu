// Test for source/portmap.c: a fake router, UPnP over TCP and UDP and NAT-PMP, in the
// same process on 127.0.0.1.  No real router is ever asked.
//
//     test_portmap                         runs the tests
//     test_portmap serve <port> <seconds> [<external address>]
//         is a router for tests/test_net_menu.sh, until its port is closed again
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <enet/enet.h>

#include "../source/portmap.h"

static int failures = 0;
#define CHECK(what, condition) do { \
    if(condition) printf("  ok    %s\n", what); \
    else { printf("  FAIL  %s\n", what); failures++; } } while(0)

//-----------------------------------------------------------------------------------------------
// The router
//-----------------------------------------------------------------------------------------------
static struct
{
    // How it behaves
    int upnp, pmp;                  // What it understands
    const char* external;           // Its internet address
    int taken;                      // Ports from the asked one on that somebody else has
    int only_permanent;             // Knows no lifetimes
    int refuse;                     // An error code for everything
    int chunked;                    // Sends its answers in chunks
    int silent;                     // Accepts connections, but never answers
    const char* location;           // Another description to point to, NULL for its own
    const char* control;            // The control URL
    // What happened
    int open_port, internal_port, lifetime, adds, deletes, gets;
    char client[32];
} router;

static ENetSocket router_udp = ENET_SOCKET_NULL, router_tcp = ENET_SOCKET_NULL, router_client = ENET_SOCKET_NULL;
static int router_port;
static char request[8192];
static int request_length;

static int router_start(int port)
{
    ENetAddress address;
    enet_address_set_host_ip(&address, "127.0.0.1");
    address.port = (enet_uint16) port;
    router_tcp = enet_socket_create(ENET_SOCKET_TYPE_STREAM);
    router_udp = enet_socket_create(ENET_SOCKET_TYPE_DATAGRAM);
    enet_socket_set_option(router_tcp, ENET_SOCKOPT_REUSEADDR, 1);
    enet_socket_set_option(router_tcp, ENET_SOCKOPT_NONBLOCK, 1);
    enet_socket_set_option(router_udp, ENET_SOCKOPT_NONBLOCK, 1);
    if(enet_socket_bind(router_tcp, &address) != 0 || enet_socket_listen(router_tcp, 4) != 0) return 0;
    if(enet_socket_get_address(router_tcp, &address) != 0) return 0;
    router_port = address.port;
    enet_address_set_host_ip(&address, "127.0.0.1");
    address.port = (enet_uint16) router_port;
    return enet_socket_bind(router_udp, &address) == 0;
}

static void router_reset(void)
{
    memset(&router, 0, sizeof(router));
    router.upnp = 1;
    router.external = "203.0.113.7";
    router.control = "/control?a=1";
    if(router_client != ENET_SOCKET_NULL) enet_socket_destroy(router_client);
    router_client = ENET_SOCKET_NULL;
    request_length = 0;
}

static int number_in(const char* tag)
{
    const char* at = strstr(request, tag);
    return at ? atoi(at + strlen(tag)) : -1;
}

static void send_text(ENetSocket socket, const ENetAddress* to, const void* data, size_t length)
{
    ENetBuffer buffer;
    buffer.data = (void*) data;
    buffer.dataLength = length;
    enet_socket_send(socket, to, &buffer, 1);
}

static void reply_http(int status, const char* body)
{
    static char text[8192];
    size_t half = strlen(body) / 2;
    if(router.chunked)
        snprintf(text, sizeof(text), "HTTP/1.1 %d X\r\nTransfer-Encoding: chunked\r\n\r\n%x\r\n%.*s\r\n%x\r\n%s\r\n0\r\n\r\n",
                 status, (unsigned) half, (int) half, body, (unsigned) strlen(body + half), body + half);
    else
        snprintf(text, sizeof(text), "HTTP/1.1 %d X\r\ncontent-length: %u\r\n\r\n%s", status, (unsigned) strlen(body), body);
    send_text(router_client, NULL, text, strlen(text));
}

static void reply_error(int code)
{
    char text[256];
    snprintf(text, sizeof(text), "<s:Fault><detail><UPnPError><errorCode>%d</errorCode></UPnPError></detail></s:Fault>", code);
    reply_http(500, text);
}

static void answer_http(void)
{
    char text[2048];
    const char* at;
    int port, lifetime;
    if(strncmp(request, "GET /desc.xml ", 14) == 0)
    {
        router.gets++;
        // The first service isn't one we can use...
        snprintf(text, sizeof(text),
            "<?xml version=\"1.0\"?><root><device><serviceList><service><serviceType>urn:schemas-upnp-org:service:Layer3Forwarding:1</serviceType>"
            "<controlURL>/wrong</controlURL></service><service>\n<serviceType> urn:schemas-upnp-org:service:WANIPConnection:1 </serviceType>\n"
            "<controlURL>%s</controlURL></service></serviceList></device></root>", router.control);
        reply_http(200, text);
        return;
    }
    if(strncmp(request, "POST /control?a=1 ", 18) != 0)
    {
        reply_http(404, "");
        return;
    }
    if(strstr(request, "SOAPAction: \"urn:schemas-upnp-org:service:WANIPConnection:1#GetExternalIPAddress\""))
    {
        snprintf(text, sizeof(text), "<s:Envelope><s:Body><u:GetExternalIPAddressResponse><NewExternalIPAddress>%s</NewExternalIPAddress></u:GetExternalIPAddressResponse></s:Body></s:Envelope>", router.external);
        reply_http(200, text);
    }
    else if(strstr(request, "WANIPConnection:1#AddPortMapping\"") && strstr(request, "<NewProtocol>UDP<"))
    {
        port = number_in("<NewExternalPort>");
        lifetime = number_in("<NewLeaseDuration>");
        router.adds++;
        if(router.refuse) reply_error(router.refuse);
        else if(router.adds <= router.taken) reply_error(718);
        else if(router.only_permanent && lifetime != 0) reply_error(725);
        else
        {
            router.open_port = port;
            router.internal_port = number_in("<NewInternalPort>");
            router.lifetime = lifetime;
            at = strstr(request, "<NewInternalClient>");
            if(at) sscanf(at, "<NewInternalClient>%31[^<]", router.client);
            reply_http(200, "<s:Envelope></s:Envelope>");
        }
    }
    else if(strstr(request, "WANIPConnection:1#DeletePortMapping\"") && number_in("<NewExternalPort>") == router.open_port)
    {
        router.deletes++;
        router.open_port = 0;
        reply_http(200, "<s:Envelope></s:Envelope>");
    }
    else reply_error(401);
}

static void answer_udp(const ENetAddress* from, unsigned char* data, int length)
{
    char text[512];
    unsigned char reply[16] = {0};
    ENetAddress external;
    if(length > 8 && memcmp(data, "M-SEARCH", 8) == 0)
    {
        if(!router.upnp || !strstr((char*) data, "\"ssdp:discover\"")) return;
        if(router.location) snprintf(text, sizeof(text), "HTTP/1.1 200 OK\r\nLOCATION: %s\r\n\r\n", router.location);
        else snprintf(text, sizeof(text), "HTTP/1.1 200 OK\r\nST: x\r\nLOCATION: http://127.0.0.1:%d/desc.xml\r\n\r\n", router_port);
        send_text(router_udp, from, text, strlen(text));
        return;
    }
    if(!router.pmp || data[0] != 0) return;
    reply[1] = (unsigned char) (128 + data[1]);
    if(length == 2 && data[1] == 0)
    {
        enet_address_set_host_ip(&external, router.external);
        memcpy(reply + 8, &external.host, 4);
        send_text(router_udp, from, reply, 12);
    }
    if(length == 12 && data[1] == 1)
    {
        memcpy(reply + 8, data + 4, 4);
        memcpy(reply + 12, data + 8, 4);
        if(router.refuse) reply[3] = 2;
        else if(data[8] | data[9] | data[10] | data[11])
        {
            router.adds++;
            router.internal_port = data[4] * 256 + data[5];
            router.open_port = data[6] * 256 + data[7] + router.taken;
            router.lifetime = data[10] * 256 + data[11];
            reply[10] = (unsigned char) (router.open_port >> 8);
            reply[11] = (unsigned char) router.open_port;
        }
        else
        {
            router.deletes++;
            router.open_port = 0;
        }
        send_text(router_udp, from, reply, 16);
    }
}

static int stop_after = 0;          // Cancel at this call, 0 for never
static int idle_calls = 0;
static int router_pump(void* unused)
{
    // <ZZ> Does the router's work; portmap.c calls it while it waits...
    static unsigned char data[2048];
    ENetAddress from;
    ENetBuffer buffer;
    char* body;
    int length;
    (void) unused;
    buffer.data = data;
    buffer.dataLength = sizeof(data) - 1;
    while((length = enet_socket_receive(router_udp, &from, &buffer, 1)) > 0)
    {
        data[length] = 0;
        answer_udp(&from, data, length);
    }
    if(router_client == ENET_SOCKET_NULL)
    {
        router_client = enet_socket_accept(router_tcp, NULL);
        request_length = 0;
        if(router_client != ENET_SOCKET_NULL) enet_socket_set_option(router_client, ENET_SOCKOPT_NONBLOCK, 1);
    }
    if(router_client != ENET_SOCKET_NULL && !router.silent)
    {
        buffer.data = request + request_length;
        buffer.dataLength = sizeof(request) - 1 - (size_t) request_length;
        length = enet_socket_receive(router_client, NULL, &buffer, 1);
        if(length > 0) request_length += length;
        request[request_length] = 0;
        body = strstr(request, "\r\n\r\n");
        if(body && (int) strlen(body + 4) >= (number_in("Content-Length: ") > 0 ? number_in("Content-Length: ") : 0))
        {
            answer_http();
            enet_socket_shutdown(router_client, ENET_SOCKET_SHUTDOWN_WRITE);
            enet_socket_destroy(router_client);
            router_client = ENET_SOCKET_NULL;
        }
    }
    idle_calls++;
    return stop_after && idle_calls >= stop_after;
}

//-----------------------------------------------------------------------------------------------
static PORTMAP map;
static int open_port(void)
{
    static char address[32];
    snprintf(address, sizeof(address), "127.0.0.1:%d", router_port);
    memset(&map, 0, sizeof(map));
    map.port = 17859;
    map.router = address;
    map.idle = router_pump;
    idle_calls = 0;
    return portmap_open(&map);
}

static int is_public(const char* text)
{
    ENetAddress address;
    enet_address_set_host_ip(&address, text);
    return portmap_is_public(address.host);
}

static int serve(int port, int seconds, const char* external)
{
    enet_uint32 start = enet_time_get(), condition;
    int port_was = 0;
    router_reset();
    if(external) router.external = external;
    if(!router_start(port)) return 1;
    printf("ready\n");
    fflush(stdout);
    while(enet_time_get() - start < (enet_uint32) seconds * 1000)
    {
        router_pump(NULL);
        if(router.open_port != port_was)
        {
            if(router.open_port) printf("opened %d for %s:%d\n", router.open_port, router.client, router.internal_port);
            else printf("closed %d\n", port_was);
            fflush(stdout);
            if(!router.open_port) return 0;
            port_was = router.open_port;
        }
        condition = ENET_SOCKET_WAIT_RECEIVE;
        enet_socket_wait(router_udp, &condition, 10);
    }
    return 0;
}

int main(int argc, char** argv)
{
    char text[64];
    if(enet_initialize() != 0) return 2;
    if(argc >= 4 && strcmp(argv[1], "serve") == 0) return serve(atoi(argv[2]), atoi(argv[3]), argv[4]);
    if(!router_start(0))
    {
        printf("Couldn't start the fake router\n");
        return 2;
    }

    printf("Addresses\n");
    CHECK("public ones", is_public("8.8.8.8") && is_public("100.63.1.1") && is_public("100.128.0.1") && is_public("172.32.0.1"));
    CHECK("private ones", !is_public("10.1.2.3") && !is_public("192.168.1.1") && !is_public("172.16.0.1") && !is_public("172.31.0.1") && !is_public("127.0.0.1") && !is_public("0.0.0.0"));
    CHECK("shared by a provider", !is_public("100.64.0.1") && !is_public("100.127.255.1"));

    printf("UPnP\n");
    router_reset();
    CHECK("opens the port", open_port() == PORTMAP_OPEN && router.open_port == 17859 && router.internal_port == 17859);
    CHECK("for this computer", strcmp(router.client, "127.0.0.1") == 0);
    CHECK("for an hour", router.lifetime == 3600 && map.lifetime == 3600);
    CHECK("reports the internet address", strcmp(map.address, "203.0.113.7") == 0 && map.external_port == 17859);
    CHECK("reads the description once", router.gets == 1);
    CHECK("renews", portmap_open(&map) == PORTMAP_OPEN && router.adds == 2 && router.open_port == 17859);
    portmap_close(&map);
    CHECK("closes it", router.deletes == 1 && router.open_port == 0 && map.state == PORTMAP_OFF);
    portmap_close(&map);
    CHECK("only once", router.deletes == 1);

    router_reset();
    router.chunked = 1;
    router.taken = 2;
    router.only_permanent = 1;
    CHECK("answers in chunks, two ports taken, no lifetimes", open_port() == PORTMAP_OPEN && map.external_port == 17861 && router.open_port == 17861 && map.lifetime == 0);
    CHECK("internal port stays", router.internal_port == 17859);
    portmap_close(&map);

    router_reset();
    snprintf(text, sizeof(text), "http://127.0.0.1:%d/control?a=1", router_port);
    router.control = text;
    CHECK("whole control URL", open_port() == PORTMAP_OPEN);
    router_reset();
    router.control = "http://127.0.0.2:80/control?a=1";
    CHECK("control URL somewhere else is ignored", open_port() == PORTMAP_NO_ROUTER && router.adds == 0);
    router_reset();
    router.location = "http://127.0.0.2:80/desc.xml";
    CHECK("description somewhere else is ignored", open_port() == PORTMAP_NO_ROUTER && router.gets == 0);
    router_reset();
    router.control = "/control?a=1 HTTP/1.1\r\nX: y";
    CHECK("line breaks in the control URL are ignored", open_port() == PORTMAP_NO_ROUTER && router.adds == 0);

    router_reset();
    router.external = "100.64.3.4";
    CHECK("no public address", open_port() == PORTMAP_SHARED && router.adds == 0);
    router_reset();
    router.refuse = 606;
    CHECK("refused", open_port() == PORTMAP_REFUSED && strstr(map.message, "606"));
    router_reset();
    router.taken = 1000;
    CHECK("gives up when all ports are taken", open_port() == PORTMAP_REFUSED && router.adds == 10);

    printf("NAT-PMP\n");
    router_reset();
    router.upnp = 0;
    router.pmp = 1;
    router.taken = 5;
    CHECK("opens the port the router picks", open_port() == PORTMAP_OPEN && map.external_port == 17864 && router.internal_port == 17859);
    CHECK("reports the internet address", strcmp(map.address, "203.0.113.7") == 0 && map.lifetime == 3600);
    portmap_close(&map);
    CHECK("closes it", router.deletes == 1);
    router_reset();
    router.upnp = 0;
    router.pmp = 1;
    router.refuse = 2;
    CHECK("refused", open_port() == PORTMAP_REFUSED);

    printf("Nobody\n");
    router_reset();
    router.upnp = 0;
    CHECK("no router", open_port() == PORTMAP_NO_ROUTER);
    router_reset();
    router.silent = 1;
    CHECK("a router that never answers", open_port() == PORTMAP_NO_ROUTER);
    router_reset();
    router.upnp = 0;
    stop_after = 5;
    CHECK("cancelled", open_port() == PORTMAP_NO_ROUTER && idle_calls < 20);
    stop_after = 0;

    if(failures) printf("%d check(s) failed.\n", failures);
    else printf("All checks passed.\n");
    return failures ? 1 : 0;
}
