// scriptmem.h - what other files use from scriptmem.c (generated when the build was split up;
// keep it up to date by hand)
#ifndef SOULFU_SCRIPTMEM_H
#define SOULFU_SCRIPTMEM_H

#include <stddef.h>

extern int smem_opcode;
unsigned int smem_add(void* base, size_t size);
void smem_remove(void* base);
unsigned char* smem_ptr(int address);
int smem_addr(const void* pointer);

#endif
