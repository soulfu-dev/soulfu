// portmap.h - asks the router to let players in from the internet
//
// A game hosted at home sits behind a router, which drops what comes from the internet
// unless one of its ports is forwarded to us.  Most routers do that on request, with
// UPnP (Internet Gateway Device) or NAT-PMP.  No server of ours is involved.
//
// Everything here blocks for up to some seconds, so the game does it in a thread
// (network.c).  Nothing is logged for the same reason, see message.
#ifndef SOULFU_PORTMAP_H
#define SOULFU_PORTMAP_H

// The states, also for the scripts (DEFINE.TXT)
#define PORTMAP_OFF         0
#define PORTMAP_ASKING      1
#define PORTMAP_OPEN        2   // Others can join at address and external_port
#define PORTMAP_NO_ROUTER   3   // No router answered (or it has UPnP and NAT-PMP turned off)
#define PORTMAP_REFUSED     4   // It answered, but didn't open the port
#define PORTMAP_SHARED      5   // It has no public address itself: it's behind another router, or the provider's

typedef struct
{
    // Set these, and everything else to 0...
    unsigned short port;            // Our UDP port
    const char* router;             // "address:port" to ask instead of looking for a router (tests), or NULL
    int (*idle)(void* data);        // Called every few ms while waiting; portmap_open gives up if it returns TRUE.  May be NULL
    void* idle_data;

    // Results
    int state;
    char address[16];               // The router's address on the internet
    unsigned short external_port;   // Usually the same as port.  If set before opening, it's tried first
    int lifetime;                   // Seconds until the router closes the port again, 0 for never
    char message[200];              // For the log

    // How to close it again
    int method;
    unsigned int control_host;
    unsigned short control_port;
    char control_path[256];
    const char* service;
    unsigned int local_host;
    int closing;
} PORTMAP;

int portmap_open(PORTMAP* map);     // Fills in the results, returns the state.  Call it again before lifetime is over
void portmap_close(PORTMAP* map);   // Has the router close the port, if it's open
int portmap_is_public(unsigned int host);   // Whether an address (network order) can be reached from the internet

#endif
