// netsnap.h - delta-compressed snapshots of a table of objects (netsnap.c). It knows nothing
// about the game: an object is a row of 32-bit words, and mirror.c decides what they mean.
//
// The host keeps a NETSNAP_SOURCE. For every snapshot it takes the next number, stores each
// object's words with netsnap_set, then writes one message per client with netsnap_write.
// A message has every word that changed after the newest snapshot that client confirmed, so
// a client can apply any message newer than its last one, however many were lost between.
// A client keeps a NETSNAP_VIEW and applies messages with netsnap_read.
//
// Word 0 belongs to this file: it is odd while the object exists, and changes whenever
// another object takes the slot (whose words then start again at 0).
#ifndef SOULFU_NETSNAP_H
#define SOULFU_NETSNAP_H

#define NETSNAP_MAX_WORD    256
#define NETSNAP_ALIVE(row)  ((row)[0] & 1)

typedef struct
{
    int num_object;
    int num_word;           // Per object, with word 0
    unsigned int* word;     // [num_object][num_word]
    unsigned int* changed;  // The snapshot each word last changed in
} NETSNAP_SOURCE;

typedef struct
{
    int num_object;
    int num_word;
    unsigned int* word;
} NETSNAP_VIEW;

int  netsnap_source_setup(NETSNAP_SOURCE* source, int num_object, int num_word);    // 0 if out of memory
void netsnap_source_free(NETSNAP_SOURCE* source);
int  netsnap_view_setup(NETSNAP_VIEW* view, int num_object, int num_word);          // 0 if out of memory
void netsnap_view_free(NETSNAP_VIEW* view);

// Stores an object as of the given snapshot (numbers start at 1 and go up). words holds
// num_word words, the first one unused; NULL if there is no such object now. respawned: the
// slot was given to another object since the last snapshot.
void netsnap_set(NETSNAP_SOURCE* source, int object, const unsigned int* words, int respawned, unsigned int snapshot);

// Writes what changed after snapshot confirmed (0: the client has nothing yet). Returns the
// number of bytes, or -1 if they don't fit.
int netsnap_write(const NETSNAP_SOURCE* source, unsigned int confirmed, unsigned char* buffer, int size);

// Applies a message. Returns the number of bytes it took, or -1 if it is garbled (the view is
// useless then).
int netsnap_read(NETSNAP_VIEW* view, const unsigned char* data, int length);

#endif
