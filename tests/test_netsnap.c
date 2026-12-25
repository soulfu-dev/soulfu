// Unit test for source/netsnap.c: a host's table of objects changes at random, its snapshots
// reach clients through a link that loses, and each one that arrives must leave the client
// with exactly what the host had when it wrote it.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "../source/netsnap.h"

static int failures = 0;
#define CHECK(what, condition) do { \
    if(condition) printf("  ok    %s\n", what); \
    else { printf("  FAIL  %s\n", what); failures++; } } while(0)

static unsigned int seed = 12345;
static int dice(int sides)
{
    seed = seed * 1103515245u + 12345u;
    return (int) ((seed >> 8) % (unsigned int) sides);
}

#define MAX_OBJECT 600
#define MAX_WORD   129
#define MAX_CLIENT 3

static unsigned int truth[MAX_OBJECT][MAX_WORD];    // Word 0: does it exist
static unsigned char respawned[MAX_OBJECT];
static unsigned char buffer[1 << 20];

static int same(const NETSNAP_VIEW* view)
{
    int object;
    for(object = 0; object < view->num_object; object++)
    {
        const unsigned int* word = view->word + object * view->num_word;
        if(NETSNAP_ALIVE(word) != truth[object][0]) return 0;
        if(truth[object][0] && memcmp(word + 1, truth[object] + 1, (view->num_word - 1) * sizeof(unsigned int)) != 0) return 0;
    }
    return 1;
}

static void run(const char* what, int num_object, int num_word, int loss, int ack_loss)
{
    NETSNAP_SOURCE source;
    NETSNAP_VIEW view[MAX_CLIENT];
    unsigned int confirmed[MAX_CLIENT];             // What the host knows
    unsigned int snapshot;
    int client, i, object, length, wrong = 0, arrived = 0, garbled = 0;
    char line[200];

    memset(truth, 0, sizeof(truth));
    if(!netsnap_source_setup(&source, num_object, num_word)) exit(1);
    for(client = 0; client < MAX_CLIENT; client++)
    {
        if(!netsnap_view_setup(&view[client], num_object, num_word)) exit(1);
        confirmed[client] = 0;
    }
    for(snapshot = 1; snapshot <= 3000; snapshot++)
    {
        memset(respawned, 0, sizeof(respawned));
        for(i = dice(12); i > 0; i--)
        {
            object = dice(num_object);
            if(!truth[object][0] || dice(20) == 0)
            {
                // Something appears, maybe in place of something else
                int w;
                respawned[object] = (unsigned char) (truth[object][0] != 0);
                truth[object][0] = 1;
                for(w = 1; w < num_word; w++) truth[object][w] = dice(3) ? 0 : (unsigned int) dice(1 << 20);
            }
            else if(dice(10) == 0)
            {
                truth[object][0] = 0;
            }
            else
            {
                truth[object][1 + dice(num_word - 1)] = dice(4) ? (unsigned int) dice(1 << 20) : 0;
            }
        }
        for(object = 0; object < num_object; object++)
        {
            netsnap_set(&source, object, truth[object][0] ? truth[object] : NULL, respawned[object], snapshot);
        }
        for(client = 0; client < MAX_CLIENT; client++)
        {
            if(client == 2 && snapshot == 1500)
            {
                // Leaves, and another client takes its place
                netsnap_view_free(&view[client]);
                if(!netsnap_view_setup(&view[client], num_object, num_word)) exit(1);
                confirmed[client] = 0;
            }
            if(client == 2 && snapshot < 700) continue;     // Joins late
            length = netsnap_write(&source, confirmed[client], buffer, sizeof(buffer));
            if(length < 0) { garbled++; continue; }
            if(dice(100) < loss) continue;
            if(netsnap_read(&view[client], buffer, length) != length) garbled++;
            if(!same(&view[client])) wrong++;
            arrived++;
            if(dice(100) >= ack_loss) confirmed[client] = snapshot;
        }
    }
    sprintf(line, "%s: %d snapshots arrived, %d wrong, %d garbled", what, arrived, wrong, garbled);
    CHECK(line, wrong == 0 && garbled == 0 && arrived > 1000);
    netsnap_source_free(&source);
    for(client = 0; client < MAX_CLIENT; client++) netsnap_view_free(&view[client]);
}

static void sizes_and_garbage(void)
{
    NETSNAP_SOURCE source;
    NETSNAP_VIEW view;
    static unsigned int words[MAX_WORD];
    int i, first, again, moved, gone, bad, length;

    netsnap_source_setup(&source, MAX_OBJECT, MAX_WORD);
    netsnap_view_setup(&view, MAX_OBJECT, MAX_WORD);
    for(i = 1; i < MAX_WORD; i++) words[i] = (unsigned int) i;
    netsnap_set(&source, 599, words, 0, 1);
    first = netsnap_write(&source, 0, buffer, sizeof(buffer));
    CHECK("a new object takes all of its words", first > (MAX_WORD - 1) * 4);
    again = netsnap_write(&source, 1, buffer, sizeof(buffer));
    CHECK("nothing changed takes 2 bytes", again == 2);
    words[5] = 77;
    netsnap_set(&source, 599, words, 0, 2);
    moved = netsnap_write(&source, 1, buffer, sizeof(buffer));
    CHECK("one changed word takes little more", moved > 4 && moved < 16);
    netsnap_set(&source, 599, NULL, 0, 3);
    gone = netsnap_write(&source, 0, buffer, sizeof(buffer));
    CHECK("a new client isn't told about what's gone", gone == 2);
    netsnap_set(&source, 599, words, 0, 4);
    CHECK("a buffer that's too small is refused", netsnap_write(&source, 0, buffer, first / 2) == -1);

    // Cut short at every length, and with random bytes: must not write outside the view
    // (the sanitizer build checks that)...
    length = netsnap_write(&source, 0, buffer, sizeof(buffer));
    bad = 0;
    for(i = 0; i < length; i++)
    {
        unsigned char* cut = malloc(i + 1);
        memcpy(cut, buffer, i);
        if(netsnap_read(&view, cut, i) != -1) bad++;
        free(cut);
    }
    CHECK("a message cut short is refused", bad == 0);
    for(i = 0; i < 20000; i++)
    {
        int j;
        length = 2 + dice(300);
        for(j = 0; j < length; j++) buffer[j] = (unsigned char) dice(256);
        netsnap_read(&view, buffer, length);
    }
    CHECK("random bytes do no harm", 1);
    netsnap_source_free(&source);
    netsnap_view_free(&view);
}

int main(void)
{
    printf("Snapshots\n");
    sizes_and_garbage();
    run("small objects, no loss", 600, 12, 0, 0);
    run("small objects, 30% loss", 600, 12, 30, 30);
    run("big objects, 30% loss", 128, 129, 30, 30);
    run("big objects, 90% loss", 128, 129, 60, 90);
    if(failures) { printf("%d failed\n", failures); return 1; }
    printf("All passed\n");
    return 0;
}
