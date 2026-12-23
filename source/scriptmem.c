// <ZZ> Copyright Aaron Bishop, 2007
// scriptmem.c - The memory scripts can see, at 32-bit addresses.
//
// Script values are 32-bit integers, and some of them are addresses: of a
// file's data, an object's properties, a string buffer...  On a 64-bit machine
// a pointer doesn't fit, so every block of memory a script may use is a region
// here, given a 64 KB aligned place in a 31-bit address space.  A script address
// turns into a pointer with one look in the page table, and a pointer into a
// script address with a binary search of the regions.  Address 0 is NULL, and
// no region starts below 64 KB, so small numbers are never mistaken for memory.
//
//  **  smem_add      - Makes a block of memory visible to scripts
//  **  smem_remove   - Takes a block away again (before it is freed)
//  **  smem_ptr      - The pointer for a script address
//  **  smem_addr     - The script address of a pointer

// Only what it needs, so the unit test (tests/test_scriptmem.c) builds it alone.
#include <string.h>
#include "logfile.h"
#include "scriptmem.h"

#define SMEM_PAGE_SHIFT  16
#define SMEM_PAGE_COUNT  (1 << (31 - SMEM_PAGE_SHIFT))   // 2 GB of addresses
#define SMEM_MAX_REGION  8192

struct smem_region
{
    unsigned char* base;    // NULL if the slot is free
    size_t size;
    unsigned int address;   // The script address of base
    unsigned int pages;
};

static struct smem_region smem_region[SMEM_MAX_REGION];    // Slot 0 is never used
static unsigned short smem_page[SMEM_PAGE_COUNT];          // Region of each page, 0 if none
static unsigned short smem_sorted[SMEM_MAX_REGION];        // Used regions by base
static int smem_num_sorted = 0;
static int smem_next_page = 1;                             // Where to look for free pages
static int smem_last = 0;                                  // The region smem_addr found last
static int smem_errors = 0;
int smem_opcode = -1;                                      // The opcode run_script is running, for errors

void smem_remove(void* base);

// Finds where a base goes in smem_sorted
static int smem_sorted_position(const unsigned char* base)
{
    int low = 0, high = smem_num_sorted;
    while(low < high)
    {
        int middle = (low + high) / 2;
        if(smem_region[smem_sorted[middle]].base < base)
            low = middle + 1;
        else
            high = middle;
    }
    return low;
}

//-----------------------------------------------------------------------------------------------
unsigned int smem_add(void* base, size_t size)
{
    // <ZZ> This function makes size bytes at base visible to scripts and returns their script
    //      address.  A block that is already there is moved to its new size.
    int slot, position, pages, start, run, tries;

    if(base == NULL)
    {
        return 0;
    }
    smem_remove(base);
    if(size == 0)
    {
        size = 1;
    }
    pages = (int) ((size + ((1 << SMEM_PAGE_SHIFT) - 1)) >> SMEM_PAGE_SHIFT);


    // Find a free slot and a run of free pages (looking on from the last run, so that
    // freed addresses aren't given out again right away)
    for(slot = 1; slot < SMEM_MAX_REGION && smem_region[slot].base; slot++);
    start = smem_next_page;
    run = 0;
    for(tries = 0; tries < 2 * SMEM_PAGE_COUNT && run < pages; tries++)
    {
        if(start + run >= SMEM_PAGE_COUNT)
        {
            start = 1;
            run = 0;
        }
        else if(smem_page[start + run])
        {
            start = start + run + 1;
            run = 0;
        }
        else
        {
            run++;
        }
    }
    if(slot == SMEM_MAX_REGION || run < pages)
    {
        log_message("ERROR:  No script address space left for %d bytes", (int) size);
        return 0;
    }


    smem_region[slot].base = (unsigned char*) base;
    smem_region[slot].size = size;
    smem_region[slot].address = ((unsigned int) start) << SMEM_PAGE_SHIFT;
    smem_region[slot].pages = (unsigned int) pages;
    for(run = 0; run < pages; run++)
    {
        smem_page[start + run] = (unsigned short) slot;
    }
    smem_next_page = start + pages;
    position = smem_sorted_position((unsigned char*) base);
    memmove(smem_sorted + position + 1, smem_sorted + position, (smem_num_sorted - position) * sizeof(smem_sorted[0]));
    smem_sorted[position] = (unsigned short) slot;
    smem_num_sorted++;
    return smem_region[slot].address;
}

//-----------------------------------------------------------------------------------------------
void smem_remove(void* base)
{
    // <ZZ> This function takes the block at base away from scripts.
    int position, slot;
    unsigned int page;

    if(base == NULL)
    {
        return;
    }
    position = smem_sorted_position((unsigned char*) base);
    if(position >= smem_num_sorted || smem_region[smem_sorted[position]].base != base)
    {
        return;
    }
    slot = smem_sorted[position];
    for(page = 0; page < smem_region[slot].pages; page++)
    {
        smem_page[(smem_region[slot].address >> SMEM_PAGE_SHIFT) + page] = 0;
    }
    smem_region[slot].base = NULL;
    smem_num_sorted--;
    memmove(smem_sorted + position, smem_sorted + position + 1, (smem_num_sorted - position) * sizeof(smem_sorted[0]));
    if(smem_last == slot)
    {
        smem_last = 0;
    }
}

//-----------------------------------------------------------------------------------------------
unsigned char* smem_ptr(int address)
{
    // <ZZ> This function returns the pointer for a script address, NULL for 0 or for an address
    //      outside every region.
    unsigned int slot;

    if(address <= 0)
    {
        if(address < 0 && smem_errors < 32)
        {
            smem_errors++;
            log_message("ERROR:  Script used %d as an address (opcode %d)", address, smem_opcode);
        }
        return NULL;
    }
    slot = smem_page[((unsigned int) address) >> SMEM_PAGE_SHIFT];
    if(slot == 0)
    {
        if(smem_errors < 32)
        {
            smem_errors++;
            log_message("ERROR:  Script used %d as an address, but no memory is there (opcode %d)", address, smem_opcode);
        }
        return NULL;
    }
    return smem_region[slot].base + (((unsigned int) address) - smem_region[slot].address);
}

//-----------------------------------------------------------------------------------------------
int smem_addr(const void* pointer)
{
    // <ZZ> This function returns the script address of a pointer (0 for NULL, or for memory
    //      that isn't visible to scripts).  The end of a block counts as part of it.
    const unsigned char* p = (const unsigned char*) pointer;
    int position;

    if(p == NULL)
    {
        return 0;
    }
    if(smem_last && p >= smem_region[smem_last].base && p < smem_region[smem_last].base + smem_region[smem_last].size)
    {
        return (int) (smem_region[smem_last].address + (unsigned int) (p - smem_region[smem_last].base));
    }
    position = smem_sorted_position(p + 1) - 1;    // The last region starting at or before p
    if(position >= 0)
    {
        struct smem_region* region = &smem_region[smem_sorted[position]];
        if(p <= region->base + region->size)
        {
            smem_last = smem_sorted[position];
            return (int) (region->address + (unsigned int) (p - region->base));
        }
    }
    if(smem_errors < 32)
    {
        smem_errors++;
        log_message("ERROR:  A script was given memory it can't see (opcode %d)", smem_opcode);
    }
    return 0;
}

//-----------------------------------------------------------------------------------------------
