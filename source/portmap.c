// portmap.c - asks the router to let players in from the internet (see portmap.h)
//
// UPnP: a search by multicast, the routers answer with where their description is (XML
// over HTTP), that says where to send commands (SOAP, also XML over HTTP).  NAT-PMP
// (RFC 6886): two small UDP messages to the router.
//
// The answers come from the local network and aren't trusted: a description must be
// at the address that answered, sizes are limited, and what goes back into a request
// is checked.
//
// This file doesn't include soulfu.h, so the tests can build it on its own
// (tests/test_portmap.c).
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <enet/enet.h>
#ifdef _WIN32
    #include <iphlpapi.h>
#endif

#include "portmap.h"

#define METHOD_UPNP         1
#define METHOD_PMP          2

#define WAIT_STEP           20          // ms between calls of idle
#define SEARCH_TIME         3000        // ms to wait for routers
#define SEARCH_REPEAT       1000        // Search messages can get lost
#define HTTP_TIME           3000
#define CLOSE_TIME          1000        // The player is waiting for this one
#define PMP_TRIES           3           // After 250, 500 and 1000 ms
#define LIFETIME            3600        // Seconds; if the game crashes, the port closes by itself
#define PORT_TRIES          10          // Other ports to try if somebody else has ours
#define MAX_REPLY           (256*1024)
#define MAX_ROUTERS         8

#define UPNP_CONFLICT       718         // Another computer has that port
#define UPNP_ONLY_PERMANENT 725         // No lifetimes

static const char* search_target[] =
{
    "urn:schemas-upnp-org:device:InternetGatewayDevice:1",
    "urn:schemas-upnp-org:device:InternetGatewayDevice:2",
    "urn:schemas-upnp-org:service:WANIPConnection:1",
    "urn:schemas-upnp-org:service:WANPPPConnection:1",
};
static const char* wanted_service[] =
{
    "urn:schemas-upnp-org:service:WANIPConnection:2",
    "urn:schemas-upnp-org:service:WANIPConnection:1",
    "urn:schemas-upnp-org:service:WANPPPConnection:1",
};
#define COUNT_OF(list) ((int) (sizeof(list) / sizeof((list)[0])))


//-----------------------------------------------------------------------------------------------
// Little helpers
//-----------------------------------------------------------------------------------------------
int portmap_is_public(unsigned int host)
{
    // <ZZ> Private addresses, and the ones providers use when customers share one...
    unsigned int ip = ENET_NET_TO_HOST_32(host);
    if((ip >> 24) == 0 || (ip >> 24) == 10 || (ip >> 24) == 127 || (ip >> 28) >= 14) return 0;
    if((ip >> 20) == 0xAC1 || (ip >> 16) == 0xC0A8 || (ip >> 16) == 0xA9FE) return 0;
    if((ip >> 22) == (0x64400000u >> 22)) return 0;
    return 1;
}

static int cancelled(PORTMAP* map)
{
    int stop = map->idle ? map->idle(map->idle_data) : 0;
    return stop && !map->closing;
}

static int time_is_up(enet_uint32 start, int ms)
{
    return (enet_uint32) (enet_time_get() - start) >= (enet_uint32) ms;
}

static int wait_for(PORTMAP* map, ENetSocket socket, enet_uint32 what, enet_uint32 start, int ms)
{
    // <ZZ> Waits until socket can be read or written.  Returns FALSE when it's too late...
    enet_uint32 condition;
    while(!cancelled(map))
    {
        condition = what;
        if(enet_socket_wait(socket, &condition, WAIT_STEP) < 0) return 0;
        if(condition & what) return 1;
        if(time_is_up(start, ms)) return 0;
    }
    return 0;
}

static const char* find_text(const char* text, const char* end, const char* what)
{
    // <ZZ> Finds what, ignoring case...
    size_t length = strlen(what), i;
    for(; text + length <= end; text++)
    {
        for(i = 0; i < length; i++)
        {
            char a = text[i], b = what[i];
            if(a >= 'A' && a <= 'Z') a += 32;
            if(b >= 'A' && b <= 'Z') b += 32;
            if(a != b) break;
        }
        if(i == length) return text;
    }
    return NULL;
}

static int copy_trimmed(char* to, size_t size, const char* from, const char* end)
{
    while(from < end && (unsigned char) *from <= ' ') from++;
    while(end > from && (unsigned char) end[-1] <= ' ') end--;
    if((size_t) (end - from) >= size) return 0;
    memcpy(to, from, (size_t) (end - from));
    to[end - from] = 0;
    return 1;
}

static int xml_value(const char* text, const char* end, const char* tag, char* value, size_t size)
{
    // <ZZ> Gets what's in <tag>...</tag>, FALSE if it isn't there...
    char mark[64];
    const char *from, *to;
    value[0] = 0;
    snprintf(mark, sizeof(mark), "<%s", tag);
    from = text;
    while((from = find_text(from, end, mark)) != NULL)
    {
        from += strlen(mark);
        if(from < end && (*from == '>' || (unsigned char) *from <= ' ')) break;
    }
    if(!from) return 0;
    from = memchr(from, '>', (size_t) (end - from));
    if(!from) return 0;
    from++;
    snprintf(mark, sizeof(mark), "</%s", tag);
    to = find_text(from, end, mark);
    return to && copy_trimmed(value, size, from, to);
}

static int header_value(const char* text, const char* end, const char* name, char* value, size_t size)
{
    // <ZZ> Gets the value of an HTTP header (SSDP uses them too)...
    char mark[64];
    const char *from, *to;
    value[0] = 0;
    snprintf(mark, sizeof(mark), "\n%s:", name);
    from = find_text(text, end, mark);
    if(!from) return 0;
    from += strlen(mark);
    to = memchr(from, '\n', (size_t) (end - from));
    return copy_trimmed(value, size, from, to ? to : end);
}

static int parse_url(const char* url, ENetAddress* address, char* path, size_t size)
{
    // <ZZ> Splits "http://1.2.3.4:5/path".  Names aren't looked up...
    char host[64];
    const char* slash;
    char* colon;
    unsigned long port = 80;
    if(find_text(url, url + strlen(url), "http://") != url) return 0;
    url += 7;
    slash = strchr(url, '/');
    if(!slash) slash = url + strlen(url);
    if(!copy_trimmed(host, sizeof(host), url, slash)) return 0;
    colon = strchr(host, ':');
    if(colon)
    {
        *colon = 0;
        port = strtoul(colon+1, NULL, 10);
    }
    if(port == 0 || port > 65535 || enet_address_set_host_ip(address, host) != 0) return 0;
    address->port = (enet_uint16) port;
    return snprintf(path, size, "%s", *slash ? slash : "/") < (int) size;
}

static int safe_path(const char* path)
{
    // <ZZ> Whether it can go into a request line...
    if(*path != '/') return 0;
    for(; *path; path++) if((unsigned char) *path <= ' ' || (unsigned char) *path >= 127) return 0;
    return 1;
}


//-----------------------------------------------------------------------------------------------
// HTTP
//-----------------------------------------------------------------------------------------------
static int join_chunks(char* body, int length)
{
    // <ZZ> Undoes "Transfer-Encoding: chunked" in place, returns the new length...
    char *from = body, *end = body + length, *to = body, *line;
    unsigned long size;
    while(from < end)
    {
        size = strtoul(from, NULL, 16);
        line = memchr(from, '\n', (size_t) (end - from));
        if(!line || size == 0) break;
        from = line + 1;
        if(size > (unsigned long) (end - from)) size = (unsigned long) (end - from);
        memmove(to, from, size);
        to += size;
        from += size;
        while(from < end && (*from == '\r' || *from == '\n')) from++;
    }
    *to = 0;
    return (int) (to - body);
}

static int http_request(PORTMAP* map, const ENetAddress* address, const char* request, char** body, int* body_length, int time)
{
    // <ZZ> Sends request and gives the reply's body (to be freed).  Returns the HTTP status, 0 if there's no reply...
    enet_uint32 start = enet_time_get();
    ENetSocket socket;
    ENetAddress local;
    ENetBuffer buffer;
    char value[32];
    char* reply;
    char* content;
    int sent = 0, length = 0, wanted = -1, status = 0, got, request_length = (int) strlen(request);

    *body = NULL;
    *body_length = 0;
    socket = enet_socket_create(ENET_SOCKET_TYPE_STREAM);
    if(socket == ENET_SOCKET_NULL) return 0;
    reply = malloc(MAX_REPLY + 1);
    enet_socket_set_option(socket, ENET_SOCKOPT_NONBLOCK, 1);
    if(!reply || enet_socket_connect(socket, address) != 0 || !wait_for(map, socket, ENET_SOCKET_WAIT_SEND, start, time)) goto done;
    if(enet_socket_get_address(socket, &local) == 0) map->local_host = local.host;
    while(sent < request_length)
    {
        buffer.data = (void*) (request + sent);
        buffer.dataLength = (size_t) (request_length - sent);
        got = enet_socket_send(socket, NULL, &buffer, 1);
        if(got < 0) goto done;
        sent += got;
        if(got == 0 && !wait_for(map, socket, ENET_SOCKET_WAIT_SEND, start, time)) goto done;
    }

    content = NULL;
    while(length < MAX_REPLY && (wanted < 0 || length < wanted) && wait_for(map, socket, ENET_SOCKET_WAIT_RECEIVE, start, time))
    {
        buffer.data = reply + length;
        buffer.dataLength = (size_t) (MAX_REPLY - length);
        got = enet_socket_receive(socket, NULL, &buffer, 1);
        if(got <= 0) break;             // It was readable, so 0 is the end
        length += got;
        reply[length] = 0;
        if(!content)
        {
            content = strstr(reply, "\r\n\r\n");
            if(!content) continue;
            content += 4;
            if(header_value(reply, content, "Content-Length", value, sizeof(value)))
            {
                got = atoi(value);
                if(got >= 0 && got < MAX_REPLY) wanted = (int) (content - reply) + got;
            }
        }
    }
    if(content && sscanf(reply, "HTTP/%*d.%*d %d", &status) == 1)
    {
        length -= (int) (content - reply);
        if(header_value(reply, content, "Transfer-Encoding", value, sizeof(value)) && find_text(value, value + strlen(value), "chunked"))
        {
            length = join_chunks(content, length);
        }
        memmove(reply, content, (size_t) length);
        reply[length] = 0;
        *body = reply;
        *body_length = length;
        reply = NULL;
    }
done:
    free(reply);
    enet_socket_destroy(socket);
    return status;
}


//-----------------------------------------------------------------------------------------------
// UPnP
//-----------------------------------------------------------------------------------------------
static int upnp_command(PORTMAP* map, const char* command, const char* arguments, const char* tag, char* value, size_t size)
{
    // <ZZ> Sends a command.  Returns 0 if it worked, the router's error code, or -1 if it didn't
    //      answer properly.  value gets the tag of the answer, if one's asked for...
    char content[1536];
    char request[2560];
    char ip[16];
    char code[16];
    char* body;
    int length, status, error;
    ENetAddress address;

    address.host = map->control_host;
    address.port = map->control_port;
    if(enet_address_get_host_ip(&address, ip, sizeof(ip)) != 0) return -1;
    snprintf(content, sizeof(content),
        "<?xml version=\"1.0\"?>\r\n"
        "<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\">"
        "<s:Body><u:%s xmlns:u=\"%s\">%s</u:%s></s:Body></s:Envelope>\r\n", command, map->service, arguments, command);
    snprintf(request, sizeof(request),
        "POST %s HTTP/1.1\r\nHost: %s:%u\r\nUser-Agent: SoulFu UPnP/1.1\r\nContent-Type: text/xml; charset=\"utf-8\"\r\n"
        "SOAPAction: \"%s#%s\"\r\nContent-Length: %u\r\nConnection: close\r\n\r\n%s",
        map->control_path, ip, (unsigned) map->control_port, map->service, command, (unsigned) strlen(content), content);

    status = http_request(map, &address, request, &body, &length, map->closing ? CLOSE_TIME : HTTP_TIME);
    error = -1;
    if(status == 200)
    {
        error = 0;
        if(tag && !xml_value(body, body + length, tag, value, size)) error = -1;
    }
    else if(status && xml_value(body, body + length, "errorCode", code, sizeof(code)) && atoi(code) > 0)
    {
        error = atoi(code);
    }
    free(body);
    return error;
}

static int upnp_add(PORTMAP* map, unsigned short external_port, int lifetime)
{
    char arguments[768];
    char ip[16];
    ENetAddress local;
    local.host = map->local_host;
    local.port = 0;
    if(enet_address_get_host_ip(&local, ip, sizeof(ip)) != 0) return -1;
    snprintf(arguments, sizeof(arguments),
        "<NewRemoteHost></NewRemoteHost><NewExternalPort>%u</NewExternalPort><NewProtocol>UDP</NewProtocol>"
        "<NewInternalPort>%u</NewInternalPort><NewInternalClient>%s</NewInternalClient><NewEnabled>1</NewEnabled>"
        "<NewPortMappingDescription>SoulFu</NewPortMappingDescription><NewLeaseDuration>%d</NewLeaseDuration>",
        (unsigned) external_port, (unsigned) map->port, ip, lifetime);
    return upnp_command(map, "AddPortMapping", arguments, NULL, NULL, 0);
}

static int upnp_open(PORTMAP* map)
{
    // <ZZ> Asks the service we found...
    char value[64];
    ENetAddress external;
    unsigned int port;
    int i, error, lifetime = LIFETIME;

    if(upnp_command(map, "GetExternalIPAddress", "", "NewExternalIPAddress", value, sizeof(value)) != 0 ||
       enet_address_set_host_ip(&external, value) != 0 || external.host == 0)
    {
        snprintf(map->message, sizeof(map->message), "the router (UPnP) has no internet address");
        return PORTMAP_REFUSED;
    }
    snprintf(map->address, sizeof(map->address), "%.15s", value);
    if(!portmap_is_public(external.host))
    {
        snprintf(map->message, sizeof(map->message), "the router's own address, %s, isn't a public one", map->address);
        return PORTMAP_SHARED;
    }

    port = map->external_port ? map->external_port : map->port;
    error = -1;
    for(i = 0; i < PORT_TRIES && port <= 65535; i++, port++)
    {
        error = upnp_add(map, (unsigned short) port, lifetime);
        if(error == UPNP_ONLY_PERMANENT && lifetime)
        {
            lifetime = 0;
            error = upnp_add(map, (unsigned short) port, lifetime);
        }
        if(error != UPNP_CONFLICT) break;
    }
    if(error != 0)
    {
        snprintf(map->message, sizeof(map->message), "the router (UPnP) didn't open port %u, error %d", (unsigned) map->port, error);
        return PORTMAP_REFUSED;
    }
    map->external_port = (unsigned short) port;
    map->lifetime = lifetime;
    map->method = METHOD_UPNP;
    snprintf(map->message, sizeof(map->message), "the router (UPnP) opened UDP port %u", port);
    return PORTMAP_OPEN;
}

static int upnp_try_router(PORTMAP* map, const char* location, unsigned int host)
{
    // <ZZ> Reads a router's description, and asks each service in it that can open ports...
    ENetAddress address, control;
    char path[256], base[300], type[128], url[300], request[512], ip[16];
    char* body;
    const char *end, *service, *service_end;
    int length, i, result, best = PORTMAP_NO_ROUTER;

    if(!parse_url(location, &address, path, sizeof(path)) || address.host != host || !safe_path(path)) return best;
    if(enet_address_get_host_ip(&address, ip, sizeof(ip)) != 0) return best;
    snprintf(request, sizeof(request), "GET %s HTTP/1.1\r\nHost: %s:%u\r\nUser-Agent: SoulFu UPnP/1.1\r\nConnection: close\r\n\r\n", path, ip, (unsigned) address.port);
    if(http_request(map, &address, request, &body, &length, HTTP_TIME) != 200)
    {
        free(body);
        return best;
    }
    end = body + length;
    control = address;
    if(xml_value(body, end, "URLBase", base, sizeof(base)) && parse_url(base, &control, path, sizeof(path)) && control.host != host) control = address;

    for(i = 0; i < COUNT_OF(wanted_service) && best != PORTMAP_OPEN; i++)
    {
        service = body;
        while(best != PORTMAP_OPEN && (service = find_text(service, end, "<service>")) != NULL)
        {
            service_end = find_text(service, end, "</service>");
            if(!service_end) break;
            if(xml_value(service, service_end, "serviceType", type, sizeof(type)) && strcmp(type, wanted_service[i]) == 0 &&
               xml_value(service, service_end, "controlURL", url, sizeof(url)))
            {
                // The path alone, or a whole URL...
                address = control;
                if(!parse_url(url, &address, path, sizeof(path)))
                {
                    address = control;
                    if(snprintf(path, sizeof(path), "%s%s", (url[0] == '/') ? "" : "/", url) >= (int) sizeof(path)) path[0] = 0;
                }
                if(address.host == host && safe_path(path))
                {
                    map->control_host = address.host;
                    map->control_port = address.port;
                    snprintf(map->control_path, sizeof(map->control_path), "%s", path);
                    map->service = wanted_service[i];
                    result = upnp_open(map);
                    if(result == PORTMAP_OPEN || result > best) best = result;
                }
            }
            service = service_end;
        }
    }
    free(body);
    return best;
}

static int upnp_find_and_open(PORTMAP* map)
{
    ENetAddress target, from;
    ENetSocket socket;
    ENetBuffer buffer;
    char text[2048];
    char location[300];
    char seen[MAX_ROUTERS][300];
    enet_uint32 start, sent = 0;
    int i, length, result, num_seen = 0, searches = 0, best = PORTMAP_NO_ROUTER;

    enet_address_set_host_ip(&target, "239.255.255.250");
    target.port = 1900;
    if(map->router)
    {
        snprintf(text, sizeof(text), "http://%s/", map->router);
        if(!parse_url(text, &target, location, sizeof(location))) return best;
    }
    socket = enet_socket_create(ENET_SOCKET_TYPE_DATAGRAM);
    if(socket == ENET_SOCKET_NULL) return best;
    enet_socket_set_option(socket, ENET_SOCKOPT_NONBLOCK, 1);

    start = enet_time_get();
    while(best != PORTMAP_OPEN && num_seen < MAX_ROUTERS && !time_is_up(start, SEARCH_TIME) && !cancelled(map))
    {
        if(searches == 0 || (searches < 3 && time_is_up(sent, SEARCH_REPEAT)))
        {
            searches++;
            sent = enet_time_get();
            for(i = 0; i < COUNT_OF(search_target); i++)
            {
                snprintf(text, sizeof(text), "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: %s\r\n\r\n", search_target[i]);
                buffer.data = text;
                buffer.dataLength = strlen(text);
                enet_socket_send(socket, &target, &buffer, 1);
            }
        }
        if(!wait_for(map, socket, ENET_SOCKET_WAIT_RECEIVE, enet_time_get(), WAIT_STEP)) continue;
        buffer.data = text;
        buffer.dataLength = sizeof(text) - 1;
        length = enet_socket_receive(socket, &from, &buffer, 1);
        if(length <= 0) continue;
        text[length] = 0;
        if(strncmp(text, "HTTP/", 5) != 0 || !header_value(text, text + length, "Location", location, sizeof(location))) continue;
        for(i = 0; i < num_seen && strcmp(seen[i], location) != 0; i++);
        if(i < num_seen) continue;
        strcpy(seen[num_seen++], location);
        result = upnp_try_router(map, location, from.host);
        if(result == PORTMAP_OPEN || result > best) best = result;
    }
    enet_socket_destroy(socket);
    return best;
}


//-----------------------------------------------------------------------------------------------
// NAT-PMP
//-----------------------------------------------------------------------------------------------
static int find_gateway(PORTMAP* map, ENetAddress* gateway)
{
    // <ZZ> The router our internet traffic goes through.  Not on Android, which doesn't tell...
    char text[300];
    char path[300];
    gateway->port = 5351;
    if(map->router)
    {
        snprintf(text, sizeof(text), "http://%s/", map->router);
        return parse_url(text, gateway, path, sizeof(path));
    }
#if defined(_WIN32)
    {
        MIB_IPFORWARDROW row;
        ENetAddress somewhere;
        if(enet_address_set_host_ip(&somewhere, "192.0.2.1") != 0 || GetBestRoute(somewhere.host, 0, &row) != NO_ERROR) return 0;
        gateway->host = row.dwForwardNextHop;
        return gateway->host != 0;
    }
#elif defined(__linux__)
    {
        FILE* file = fopen("/proc/net/route", "r");
        unsigned int destination, host, flags, mask;
        int found = 0;
        if(!file) return 0;
        while(!found && fgets(text, sizeof(text), file))
        {
            // The numbers are the bytes in network order, read as one of ours...
            if(sscanf(text, "%*s %x %x %x %*d %*d %*d %x", &destination, &host, &flags, &mask) == 4 && destination == 0 && mask == 0 && host != 0)
            {
                gateway->host = host;
                found = 1;
            }
        }
        fclose(file);
        return found;
    }
#else
    return 0;
#endif
}

static int pmp_request(PORTMAP* map, const unsigned char* request, int length, unsigned char* reply, int reply_length)
{
    // <ZZ> Returns the router's result code (0 is good), or -1 for no answer...
    ENetSocket socket;
    ENetAddress address, from;
    ENetBuffer buffer;
    unsigned char data[64];
    enet_uint32 start;
    int i, got, result = -1;

    address.host = map->control_host;
    address.port = map->control_port;
    socket = enet_socket_create(ENET_SOCKET_TYPE_DATAGRAM);
    if(socket == ENET_SOCKET_NULL) return -1;
    enet_socket_set_option(socket, ENET_SOCKOPT_NONBLOCK, 1);
    for(i = 0; i < PMP_TRIES && result < 0 && !cancelled(map); i++)
    {
        buffer.data = (void*) request;
        buffer.dataLength = (size_t) length;
        enet_socket_send(socket, &address, &buffer, 1);
        start = enet_time_get();
        while(result < 0 && wait_for(map, socket, ENET_SOCKET_WAIT_RECEIVE, start, 250 << i))
        {
            buffer.data = data;
            buffer.dataLength = sizeof(data);
            got = enet_socket_receive(socket, &from, &buffer, 1);
            if(got < 0) break;
            if(got < 4 || from.host != address.host || data[0] != 0 || data[1] != 128 + request[1]) continue;
            result = data[2] * 256 + data[3];
            if(result == 0 && got < reply_length) result = -1;
            else memcpy(reply, data, (size_t) ((got < reply_length) ? got : reply_length));
        }
    }
    enet_socket_destroy(socket);
    return result;
}

static int pmp_map(PORTMAP* map, unsigned short external_port, unsigned int lifetime, unsigned char* reply)
{
    unsigned char request[12] = {0, 1, 0, 0};
    request[4] = (unsigned char) (map->port >> 8);
    request[5] = (unsigned char) map->port;
    request[6] = (unsigned char) (external_port >> 8);
    request[7] = (unsigned char) external_port;
    request[8] = (unsigned char) (lifetime >> 24);
    request[9] = (unsigned char) (lifetime >> 16);
    request[10] = (unsigned char) (lifetime >> 8);
    request[11] = (unsigned char) lifetime;
    return pmp_request(map, request, sizeof(request), reply, 16);
}

static int pmp_open(PORTMAP* map)
{
    static const unsigned char ask_address[2] = {0, 0};
    unsigned char reply[16];
    ENetAddress gateway, external;
    int error;

    if(!find_gateway(map, &gateway)) return PORTMAP_NO_ROUTER;
    map->control_host = gateway.host;
    map->control_port = gateway.port;
    error = pmp_request(map, ask_address, sizeof(ask_address), reply, 12);
    if(error < 0) return PORTMAP_NO_ROUTER;
    memcpy(&external.host, reply + 8, 4);
    if(error > 0 || external.host == 0 || enet_address_get_host_ip(&external, map->address, sizeof(map->address)) != 0)
    {
        snprintf(map->message, sizeof(map->message), "the router (NAT-PMP) has no internet address, error %d", error);
        return PORTMAP_REFUSED;
    }
    if(!portmap_is_public(external.host))
    {
        snprintf(map->message, sizeof(map->message), "the router's own address, %s, isn't a public one", map->address);
        return PORTMAP_SHARED;
    }
    error = pmp_map(map, map->external_port ? map->external_port : map->port, LIFETIME, reply);
    if(error != 0)
    {
        snprintf(map->message, sizeof(map->message), "the router (NAT-PMP) didn't open port %u, error %d", (unsigned) map->port, error);
        return PORTMAP_REFUSED;
    }
    map->external_port = (unsigned short) (reply[10] * 256 + reply[11]);
    map->lifetime = (int) (((unsigned int) reply[12] << 24 | reply[13] << 16 | reply[14] << 8 | reply[15]) & 0x7FFFFFFF);
    if(map->lifetime == 0) map->lifetime = LIFETIME;
    map->method = METHOD_PMP;
    snprintf(map->message, sizeof(map->message), "the router (NAT-PMP) opened UDP port %u", (unsigned) map->external_port);
    return PORTMAP_OPEN;
}


//-----------------------------------------------------------------------------------------------
int portmap_open(PORTMAP* map)
{
    int result;
    char message[sizeof(map->message)];

    map->method = 0;
    map->closing = 0;
    map->address[0] = 0;
    snprintf(map->message, sizeof(map->message), "no router answered (is UPnP or NAT-PMP turned on in it?)");
    if(enet_initialize() != 0) return map->state = PORTMAP_NO_ROUTER;
    map->state = upnp_find_and_open(map);
    if(map->state != PORTMAP_OPEN && map->state != PORTMAP_SHARED && !cancelled(map))
    {
        // A failure of UPnP says more than no answer to NAT-PMP...
        memcpy(message, map->message, sizeof(message));
        result = pmp_open(map);
        if(result == PORTMAP_NO_ROUTER) memcpy(map->message, message, sizeof(message));
        else map->state = result;
    }
    enet_deinitialize();
    return map->state;
}

void portmap_close(PORTMAP* map)
{
    char arguments[256];
    unsigned char reply[16];
    if(map->state == PORTMAP_OPEN && enet_initialize() == 0)
    {
        map->closing = 1;
        if(map->method == METHOD_UPNP)
        {
            snprintf(arguments, sizeof(arguments),
                "<NewRemoteHost></NewRemoteHost><NewExternalPort>%u</NewExternalPort><NewProtocol>UDP</NewProtocol>", (unsigned) map->external_port);
            upnp_command(map, "DeletePortMapping", arguments, NULL, NULL, 0);
        }
        if(map->method == METHOD_PMP) pmp_map(map, 0, 0, reply);
        enet_deinitialize();
    }
    map->state = PORTMAP_OFF;
}
