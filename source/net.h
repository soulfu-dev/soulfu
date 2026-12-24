// net.h - the network transport: a host and up to three clients over UDP (ENet).
//
// This layer moves messages; it knows nothing about the game. One player's game is
// the host (the authority), the others join it as clients. Clients only talk to the
// host, never to each other. Peer 0 is always the host; clients are peers 1 to 3,
// the number the host gave them when they joined.
//
// A join goes: ENet connect -> the client sends HELLO (protocol version, data file
// hash, name) -> the host answers WELCOME (the client's peer number and who else is
// there) or drops the client with a reason. Only then does either side report the
// join, so the game never sees a peer that didn't pass the checks.
//
// Every message is a type byte (NET_MSG_GAME or above; lower ones are the
// transport's) followed by any payload. Two channels:
//   NET_RELIABLE    arrives once, in order (commands, events, chat)
//   NET_UNRELIABLE  may be lost; a late one is dropped, never delivered out of order
//                   (input, snapshots: only the newest matters)
//
// Nothing blocks except net_join, which looks the host name up. Call net_service
// until it returns 0 once per frame, and net_flush after the frame's sends.
#ifndef SOULFU_NET_H
#define SOULFU_NET_H

#define NET_DEFAULT_PORT    17859   // The old SoulFu UDP port
#define NET_MAX_PEERS       4       // The host and three clients: MAX_LOCAL_PLAYER players
#define NET_HOST            0       // The host's peer number
#define NET_SILENT          2000    // ms: somebody silent for this long may be replaced by a new client with the same name
#define NET_ALL             255     // net_send: every peer that has joined (host: all clients)
#define NET_NAME_SIZE       32      // A player name, with its terminating 0
#define NET_PROTOCOL_VERSION 4      // Bump when messages change (the game's too); peers must match

#define NET_RELIABLE        0
#define NET_UNRELIABLE      1

#define NET_MSG_GAME        32      // The first message type the game may use

// What net_service reports
#define NET_EVENT_NONE          0
#define NET_EVENT_CONNECTED     1   // Client: the host welcomed us; net_self() is our number
#define NET_EVENT_DISCONNECTED  2   // We are no longer connected (reason says why); net_close next
#define NET_EVENT_PEER_JOINED   3   // Peer joined (host: a client; client: another client)
#define NET_EVENT_PEER_LEFT     4   // Peer left (reason says why)
#define NET_EVENT_MESSAGE       5   // A message from peer

// Why someone left or was refused
#define NET_REASON_LOST         0   // Stopped answering (timeout) or never answered
#define NET_REASON_LEFT         1   // Left on purpose
#define NET_REASON_HOST_QUIT    2   // The host closed the game
#define NET_REASON_PROTOCOL     3   // Different protocol version
#define NET_REASON_DATA         4   // Different datafile.sdf
#define NET_REASON_FULL         5   // The game has no free player slot
#define NET_REASON_BAD_HELLO    6   // Not a SoulFu client, or it took too long to say hello
#define NET_REASON_UNREACHABLE  7   // Client: the host's name couldn't be looked up or it never answered
#define NET_REASON_KICKED       8   // The host dropped this peer

typedef struct NET NET;

typedef struct
{
    int type;                   // NET_EVENT_*
    int peer;                   // Which peer it is about (MESSAGE: who sent it)
    int reason;                 // NET_REASON_* for DISCONNECTED and PEER_LEFT
    int channel;                // MESSAGE: NET_RELIABLE or NET_UNRELIABLE
    int message_type;           // MESSAGE: its type byte
    const unsigned char* data;  // MESSAGE: payload after the type byte; valid until the next net_service or net_close
    int length;                 // MESSAGE: payload length
} NET_EVENT;

// Starts hosting on port (0: any free port, see net_port). name is the host player's.
// data_hash identifies datafile.sdf; clients with another one are refused. NULL on error.
NET* net_host(unsigned short port, const char* name, unsigned int data_hash);
// Starts joining the host at address ("name", "1.2.3.4", either with ":port"; the
// default port otherwise). Watch for NET_EVENT_CONNECTED or DISCONNECTED. NULL on error.
NET* net_join(const char* address, const char* name, unsigned int data_hash);
// Host: pick chooses the peer number for somebody who joins, one that isn't active, or -1
// to refuse them (the game is full).  Without it they get the first free one.
void net_set_picker(NET* net, int (*pick)(const char* name, const int* active));
// Leaves (a client) or ends the game for everyone (the host), waiting up to
// linger_ms for the others to hear it, then frees everything. NULL is fine.
void net_close(NET* net, int linger_ms);

int net_service(NET* net, NET_EVENT* event);    // 1 and fills event, or 0 when nothing is left
void net_flush(NET* net);                       // Send what's queued now

// Sends type + data (length bytes) to peer (NET_HOST, a client, or NET_ALL).
// Returns how many peers it was queued for.
int net_send(NET* net, int peer, int channel, int type, const void* data, int length);
// Host: drops a client.
void net_kick(NET* net, int peer);

int net_is_host(NET* net);
int net_is_connected(NET* net);                 // Host: always; client: once welcomed
int net_self(NET* net);                         // Our peer number (host: 0; client: -1 until welcomed)
unsigned short net_port(NET* net);              // Host: the port it listens on
int net_peer_active(NET* net, int peer);        // Whether peer has joined
const char* net_peer_name(NET* net, int peer);  // "" for an empty slot
int net_peer_ping(NET* net, int peer);          // Round trip in ms (to the host: from a client; to a client: from the host), -1 if unknown
int net_peer_count(NET* net);                   // Joined peers, ourselves included
const char* net_reason_text(int reason);
int net_host_address(NET* net, char* text, int size);   // Client: the host's address as numbers ("1.2.3.4:17859"), to join again without looking it up; 0 if there's none
int net_local_address(char* text, int size);    // This computer's address on its network ("192.168.1.5"); 0 and "" if it has none

#endif
