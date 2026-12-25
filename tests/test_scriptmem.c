// Unit test for source/scriptmem.c, the 32-bit addresses scripts see memory at.
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../source/logfile.h"
#include "../source/scriptmem.h"

// scriptmem.c logs bad addresses; count them instead
static int logged = 0;
void log_message(char* format, ...)
{
    (void) format;
    logged++;
}

static int failures = 0;
#define CHECK(what, condition) do { \
    if(condition) printf("  ok    %s\n", what); \
    else { printf("  FAIL  %s\n", what); failures++; } } while(0)

int main(void)
{
    static unsigned char statics[1000];
    unsigned char* big = malloc(200000);
    unsigned char* small = malloc(10);
    unsigned char* other = malloc(70000);
    int a, b, c, d;

    printf("Script memory\n");
    a = (int) smem_add(statics, sizeof(statics));
    b = (int) smem_add(big, 200000);
    c = (int) smem_add(small, 10);
    CHECK("addresses are positive and start at 64 KB or later", a >= 65536 && b >= 65536 && c >= 65536);
    CHECK("addresses are 64 KB aligned", (a & 0xFFFF) == 0 && (b & 0xFFFF) == 0 && (c & 0xFFFF) == 0);
    CHECK("an address gives back its pointer", smem_ptr(a) == statics && smem_ptr(b) == big && smem_ptr(c) == small);
    CHECK("offsets work both ways", smem_ptr(b + 150000) == big + 150000 && smem_addr(big + 150000) == b + 150000);
    CHECK("a pointer gives its address", smem_addr(statics + 5) == a + 5 && smem_addr(small) == c);
    CHECK("the end of a block counts as part of it", smem_addr(statics + sizeof(statics)) == a + (int) sizeof(statics));
    CHECK("NULL and 0 map to each other", smem_addr(NULL) == 0 && smem_ptr(0) == NULL);

    logged = 0;
    CHECK("a small number is not memory", smem_ptr(1) == NULL && smem_ptr(65535) == NULL);
    CHECK("a negative number is not memory", smem_ptr(-5) == NULL);
    CHECK("memory scripts can't see has no address", smem_addr(&a) == 0);
    CHECK("each mistake is logged", logged == 4);

    smem_remove(big);
    logged = 0;
    CHECK("a removed block is gone", smem_ptr(b) == NULL && smem_addr(big) == 0 && logged == 2);
    CHECK("other blocks stay", smem_ptr(a) == statics && smem_addr(small + 3) == c + 3);
    d = (int) smem_add(other, 70000);
    CHECK("a new block gets new addresses", d != b && smem_ptr(d + 69999) == other + 69999);
    CHECK("adding a block again moves it", (int) smem_add(small, 20) != c && smem_addr(small) != c && smem_ptr(c) == NULL);

    free(big);
    free(small);
    free(other);
    if(failures)
    {
        printf("%d check(s) failed.\n", failures);
        return 1;
    }
    return 0;
}
