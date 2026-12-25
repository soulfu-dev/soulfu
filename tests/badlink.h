// badlink.h - a bad internet connection for tests: a UDP relay between clients and a host
// that delays, reorders, loses and doubles packets (badlink.c). Clients join the relay's port
// instead of the host's.
//
// The host sees each client at an address of its own; badlink_move gives them new ones, as
// when a phone goes from Wi-Fi to mobile data.
#ifndef SOULFU_BADLINK_H
#define SOULFU_BADLINK_H

typedef struct BADLINK BADLINK;

// Relays from a loopback port (0: a free one) to the host's. NULL if it can't.
BADLINK* badlink_open(unsigned short port, unsigned short host_port, unsigned int seed);
void badlink_close(BADLINK* link);
unsigned short badlink_port(BADLINK* link);

// Each way: delay +- jitter in ms, and how many percent are lost or arrive twice
void badlink_quality(BADLINK* link, int delay, int jitter, int loss, int twice);
void badlink_cut(BADLINK* link, int cut);   // Nothing gets through while it's cut
void badlink_lose_long(BADLINK* link, int length);  // Packets of this many bytes or more get lost (0: none)
void badlink_move(BADLINK* link);           // Clients get another address (127.0.0.2, then 3...)

void badlink_update(BADLINK* link);         // Call it often

#endif
