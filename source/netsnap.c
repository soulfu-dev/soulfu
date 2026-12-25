//    SoulFu - 3D Rogue-like dungeon crawler
//    Copyright (C) 2007 Aaron Bishop
//
//    This program is free software: you can redistribute it and/or modify
//    it under the terms of the GNU General Public License as published by
//    the Free Software Foundation, either version 3 of the License, or
//    (at your option) any later version.
//
//    This program is distributed in the hope that it will be useful,
//    but WITHOUT ANY WARRANTY; without even the implied warranty of
//    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//    GNU General Public License for more details.
//
//    You should have received a copy of the GNU General Public License
//    along with this program.  If not, see <http://www.gnu.org/licenses/>.
//
//    web:   http://www.aaronbishopgames.com
//    email: aaron@aaronbishopgames.com

// <ZZ> This file packs snapshots of the game's objects for the network, see netsnap.h...
//
//      A message is a number of objects (u16; the top bit is set if the message is for a client
//      that has confirmed nothing: it starts over from an empty table), then for each:
//          u8      How many slots to skip since the last object (255: skip 255, and another
//                  of these follows)
//          mask    Which words follow, one bit each.  Up to 16 words: 2 bytes.  Otherwise a
//                  mask of the mask's bytes that aren't 0, then those bytes
//          u32...  The words

#include <stdlib.h>
#include <string.h>

#include "netsnap.h"

#define MASK_BYTES(num_word)    (((num_word) + 7) >> 3)
#define SUMMARY_BYTES(num_word) ((MASK_BYTES(num_word) + 7) >> 3)
#define FROM_SCRATCH            0x8000
#define PLAIN_MASK(num_word)    ((num_word) <= 16)

//-----------------------------------------------------------------------------------------------
int netsnap_source_setup(NETSNAP_SOURCE* source, int num_object, int num_word)
{
    source->num_object = num_object;
    source->num_word = num_word;
    source->word = calloc((size_t) num_object * num_word, sizeof(unsigned int));
    source->changed = calloc((size_t) num_object * num_word, sizeof(unsigned int));
    if(source->word && source->changed && num_word <= NETSNAP_MAX_WORD && num_object < FROM_SCRATCH) return 1;
    netsnap_source_free(source);
    return 0;
}

void netsnap_source_free(NETSNAP_SOURCE* source)
{
    free(source->word);
    free(source->changed);
    memset(source, 0, sizeof(*source));
}

int netsnap_view_setup(NETSNAP_VIEW* view, int num_object, int num_word)
{
    view->num_object = num_object;
    view->num_word = num_word;
    view->word = calloc((size_t) num_object * num_word, sizeof(unsigned int));
    if(view->word && num_word <= NETSNAP_MAX_WORD) return 1;
    netsnap_view_free(view);
    return 0;
}

void netsnap_view_free(NETSNAP_VIEW* view)
{
    free(view->word);
    memset(view, 0, sizeof(*view));
}

//-----------------------------------------------------------------------------------------------
void netsnap_set(NETSNAP_SOURCE* source, int object, const unsigned int* words, int respawned, unsigned int snapshot)
{
    // <ZZ> Stores an object's words, remembering which ones changed...
    unsigned int* word = source->word + (size_t) object * source->num_word;
    unsigned int* changed = source->changed + (size_t) object * source->num_word;
    int i;

    if(words == NULL)
    {
        // Gone.  The other words don't matter until something else is here...
        if(NETSNAP_ALIVE(word))
        {
            word[0] &= ~1u;
            changed[0] = snapshot;
        }
        return;
    }
    if(!NETSNAP_ALIVE(word) || respawned)
    {
        // Something new.  Clients clear the slot when they see a new word 0, so words that
        // are 0 needn't be sent...
        word[0] = ((word[0] | 1) + 2);
        if(word[0] == 1) word[0] = 3;   // Wrapped around: 1 looks like a client's first ever object
        changed[0] = snapshot;
        for(i = 1; i < source->num_word; i++)
        {
            word[i] = 0;
            changed[i] = 0;
        }
    }
    for(i = 1; i < source->num_word; i++)
    {
        if(word[i] != words[i])
        {
            word[i] = words[i];
            changed[i] = snapshot;
        }
    }
}

//-----------------------------------------------------------------------------------------------
static unsigned char* netsnap_put(unsigned char* write, unsigned int value, int bytes)
{
    while(bytes > 0)
    {
        *write++ = (unsigned char) value;
        value >>= 8;
        bytes--;
    }
    return write;
}

int netsnap_write(const NETSNAP_SOURCE* source, unsigned int confirmed, unsigned char* buffer, int size)
{
    // <ZZ> Writes the words a client that has snapshot confirmed doesn't have...
    const int mask_bytes = MASK_BYTES(source->num_word);
    const int summary_bytes = SUMMARY_BYTES(source->num_word);
    unsigned char mask[MASK_BYTES(NETSNAP_MAX_WORD)];
    unsigned char summary[SUMMARY_BYTES(NETSNAP_MAX_WORD)];
    const unsigned int* word;
    const unsigned int* changed;
    unsigned char* write = buffer;
    int object, i, any, skip, count = 0, last = -1;

    if(size < 2) return -1;
    write += 2;
    for(object = 0; object < source->num_object; object++)
    {
        word = source->word + (size_t) object * source->num_word;
        changed = source->changed + (size_t) object * source->num_word;
        if(word[0] == 0) continue;                              // Never used
        any = 0;
        memset(mask, 0, sizeof(mask));
        if(NETSNAP_ALIVE(word))
        {
            for(i = 0; i < source->num_word; i++)
            {
                if(changed[i] > confirmed)
                {
                    mask[i >> 3] |= (unsigned char) (1 << (i & 7));
                    any++;
                }
            }
        }
        else if(changed[0] > confirmed && confirmed > 0)
        {
            mask[0] = 1;                                        // Just that it's gone
            any = 1;
        }
        if(!any) continue;

        // The most this object can take...
        if((buffer + size) - write < (object / 255) + 1 + summary_bytes + mask_bytes + any*4) return -1;
        skip = object - last - 1;
        last = object;
        while(skip >= 255)
        {
            *write++ = 255;
            skip -= 255;
        }
        *write++ = (unsigned char) skip;
        if(PLAIN_MASK(source->num_word))
        {
            *write++ = mask[0];
            *write++ = mask[1];
        }
        else
        {
            memset(summary, 0, sizeof(summary));
            for(i = 0; i < mask_bytes; i++)
            {
                if(mask[i]) summary[i >> 3] |= (unsigned char) (1 << (i & 7));
            }
            memcpy(write, summary, summary_bytes);
            write += summary_bytes;
            for(i = 0; i < mask_bytes; i++)
            {
                if(mask[i]) *write++ = mask[i];
            }
        }
        for(i = 0; i < source->num_word; i++)
        {
            if(mask[i >> 3] & (1 << (i & 7))) write = netsnap_put(write, word[i], 4);
        }
        count++;
    }
    netsnap_put(buffer, (unsigned int) count | (confirmed == 0 ? FROM_SCRATCH : 0), 2);
    return (int) (write - buffer);
}

//-----------------------------------------------------------------------------------------------
int netsnap_read(NETSNAP_VIEW* view, const unsigned char* data, int length)
{
    // <ZZ> Applies a message to a client's copy...
    const int mask_bytes = MASK_BYTES(view->num_word);
    const int summary_bytes = SUMMARY_BYTES(view->num_word);
    unsigned char mask[MASK_BYTES(NETSNAP_MAX_WORD)];
    const unsigned char* read = data;
    const unsigned char* end = data + length;
    const unsigned char* summary;
    unsigned int* word;
    unsigned int value;
    int object = -1, count, i;

    if(length < 2) return -1;
    count = read[0] | (read[1] << 8);
    read += 2;
    if(count & FROM_SCRATCH)
    {
        // The client may have got snapshots the host doesn't know about, and this one leaves
        // out what has gone since then...
        count &= ~FROM_SCRATCH;
        memset(view->word, 0, (size_t) view->num_object * view->num_word * sizeof(unsigned int));
    }
    while(count > 0)
    {
        count--;
        while(read < end && *read == 255)
        {
            object += 255;
            read++;
        }
        if(read >= end) return -1;
        object += *read++ + 1;
        if(object >= view->num_object) return -1;
        word = view->word + (size_t) object * view->num_word;

        memset(mask, 0, sizeof(mask));
        if(PLAIN_MASK(view->num_word))
        {
            if(end - read < 2) return -1;
            mask[0] = *read++;
            mask[1] = *read++;
        }
        else
        {
            if(end - read < summary_bytes) return -1;
            summary = read;
            read += summary_bytes;
            for(i = 0; i < mask_bytes; i++)
            {
                if(summary[i >> 3] & (1 << (i & 7)))
                {
                    if(read >= end) return -1;
                    mask[i] = *read++;
                }
            }
        }
        for(i = 0; i < view->num_word; i++)
        {
            if(mask[i >> 3] & (1 << (i & 7)))
            {
                if(end - read < 4) return -1;
                value = read[0] | (read[1] << 8) | (read[2] << 16) | ((unsigned int) read[3] << 24);
                read += 4;
                if(i == 0 && (value | 1) != (word[0] | 1))
                {
                    // Another object...
                    memset(word, 0, view->num_word * sizeof(unsigned int));
                }
                word[i] = value;
            }
        }
    }
    return (int) (read - data);
}

//-----------------------------------------------------------------------------------------------
